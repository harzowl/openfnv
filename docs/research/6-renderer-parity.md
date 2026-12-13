# Renderer parity boundary (ticket 6)

Scope: Fallout: New Vegas 1.4.0.525, its D3D9/Gamebryo 2.2 rendering path, wgpu 31.0.1 and Bevy 0.20.0. This is a gap inventory, not a renderer design.

Evidence status: the reference reading below is a hypothesis until the retail oracle confirms it. Public D3D9, wgpu and Bevy documentation confirms what an API can express; it does not confirm that the original used a feature in a particular way. Every reference claim names the original unit or function, not a local path.

## Decision this unblocks

Ticket 7 needs to know where the parity renderer ends and Bevy begins. The boundary is now explicit.

A custom Bevy render phase and render graph can own the frame structure: view targets, pass order, queues, sorting, draw submission, stencil, occlusion queries, compute work and the image-space chain [S24][S25]. FNV's material, lighting, shadow, water, sky, terrain and particle shader families cannot be expressed as `StandardMaterial` variants; they need a custom pipeline cache, a compact state key and a shader permutation set. Bevy's built-in PBR is a clustered forward renderer with its own light and shadow model [S17], so using it as the parity path would bake in mismatches before the first frame.

The highest-impact gaps are multi-pass lighting, per-light shadow maps, water reflection/refraction/stencil, the painted sky and weather, terrain splatting, and alpha/decal ordering. Ticket 7 should schedule those first. Bevy's built-in decals, atmosphere, distance fog and post-process scaffolding are useful references and, in limited cases, reusable primitives [S19][S20][S21], but they do not replace the original behaviour.

## Findings

### Original frame

The original renderer is a Gamebryo 2.2 D3D9 renderer with a multi-accumulator design. A frame is not one scene pass. The game builds visible sets, renders one or more shadow views, accumulates the main scene, accumulates auxiliary views such as first person, screen splatter and water, then runs image-space effects and presents.

| Phase | Original owner | What happens | Output |
| --- | --- | --- | --- |
| Visibility and lighting update | `ShadowSceneNode::PreOnVisible`, `ShadowSceneNode::OnVisible` | Updates dynamic lights, fog packets, portal visibility and culling; adds visible geometry and lights to the current accumulator. | Accumulator input lists |
| Shadow maps | `ShadowSceneLight::UpdateShadow`, `ShadowSceneLight::MTRenderFrustumDepthMap` | Builds a light-space orthographic frustum, borrows a shadow texture, sets the shadow accumulator to pass 7, renders the depth view, then filters it through image-space effect 17. | Per-light shadow texture |
| Main accumulation, pre-resolve | `BSShaderAccumulator::FinishAccumulating_Standard_PreResolveDepth` | Renders pass group 1 through 567, optionally splits at 568 through 603, renders blended decals, then renders 604 through 647 and sorts alpha passes. | Opaque and alpha scene colour |
| Main accumulation, post-resolve | `BSShaderAccumulator::FinishAccumulating_Standard_PostResolveDepth` | Renders water stencil 648 through 649, water 650 through 683, water 684 through 718, then precipitation, sky post and self-illumination 719 through 727. | Scene colour with water and sky |
| Auxiliary accumulation | `RenderAccumulationPasses`, `BSShaderAccumulator::FinishAccumulating_Interface`, `BSShaderAccumulator::FinishAccumulating_WaterDepth` | Renders a second accumulator pass group, interface tiles, screen splatter, water depth 728 through 751 and other views. | Overlay and auxiliary targets |
| Image-space | `ImageSpaceManager` effects | HDR, bloom, blur, depth of field, radial and motion blur, get-hit, sunbeams, refraction, water displacement, VATS scan, TV, noise, menu background and volumetric fog. | Final image |
| Present | D3D9 device begin/end scene and present | Submits the back buffer. | Displayed frame |

Citations: reference units `ShadowSceneNode`, `ShadowSceneLight`, `BSShaderAccumulator`, `BSShaderManager`, `ImageSpaceManager`; `MainView::TESMain_DrawWorld_DrawScene` for the game-side order of pre-resolve, post-resolve, screen splatter and interface. D3D9 begin/end scene and present are part of the device API [S31].

The pass namespace is dense. `BSShaderManager::GetPassName` maps pass IDs up to 757. The useful groups are:

| Pass IDs | Family |
| --- | --- |
| 1–9 | Z-only, Z-only alpha-test, const-alpha and ambient occlusion |
| 10–21 | 3x Z-only variants and self-illumination alpha block |
| 22–87 | Grass, leaves, fronds, particle prepass, no-lighting and particle-system variants |
| 88–146 | Ambient, ambient plus diffuse, and ambient/diffuse texture variants |
| 147–299 | AD, ADT and ADTS landscape lighting variants |
| 300–375 | Diffuse, specular and texture passes for the 1x families |
| 376–445 | 3x lighting, envmap, shadow, depth and normals variants |
| 445–470 | 3x envmap, simple shadow, depth, const-alpha and normal variants |
| 471–494 | 3x depth, local map, velocity and render-normal variants |
| 495–565 | Landscape LOD and simple-shadow landscape variants |
| 566–576 | Distant tree base and water LOD |
| 577–598 | Particle, bolt, beam, envmap, texture-effect, geometry decal and fog |
| 604–647 | Grass and shadow-grass variants |
| 648–718 | Water stencil, wading water and water |
| 719–727 | Precipitation, sky post, self-illumination sky and self-illumination alpha |
| 728–751 | Water depth variants |
| 752–757 | Blood splatter, blood splatter flare, shadow volume and tile |

Citation: `BSShaderManager::GetPassName`.

### Draw submission and ordering

The original accumulator is a pass-index machine. `BSShaderAccumulator::RenderBatches` walks every batch renderer, asks each for its next active pass, and draws the renderer with the lowest pass ID. Ties are resolved by bucket/sub-index and then by the first-pass flag. Passes are therefore ordered by pass ID first, not by material or distance. Within a pass, the batch renderer walks its geometry groups.

The batch renderer has a fixed array of 13 geometry-group slots and two alpha groups. `BSBatchRenderer::SortAlphaPasses` sorts each alpha group by depth. `ComputeAlphaDepth` uses the maximum of the front alpha item's projection depth and the geometry's bound centre dot the camera position, or centre minus radius when radius sorting is requested. Alpha order is therefore per geometry group and per alpha list, not one global back-to-front sort.

Blended decals are a separate insertion between the opaque range and the alpha range. `BSShaderAccumulator::RenderBlendedDecals` disables depth writes, enables the decal shader passes, applies a small depth constant, renders, and restores depth writes. The original decal pass uses alpha test, a custom blend, colour writes and depth bias; see the geometry decal section.

The main pre-resolve call renders 1 through 567, optionally splits 568 through 603 around a callback, then renders 604 through 647. The post-resolve call renders water stencil, water and the final 719 through 727 group with depth disabled for the last group. `RenderAccumulationPasses` repeats the 1 through 647 range, renders blended decals, sorts alpha, then renders 719 through 727 with depth disabled. `FinishAccumulating_WaterDepth` renders 728 through 751 with depth disabled. `FinishAccumulating_Interface` renders tiles and disables depth.

Citations: `BSShaderAccumulator::RenderBatches`, `BSBatchRenderer::SortAlphaPasses`, `BSBatchRenderer::ComputeAlphaDepth`, `BSShaderAccumulator::RenderBlendedDecals`, `BSShaderAccumulator::FinishAccumulating_Standard_PreResolveDepth`, `BSShaderAccumulator::FinishAccumulating_Standard_PostResolveDepth`, `RenderAccumulationPasses`, `BSShaderAccumulator::FinishAccumulating_Interface`, `BSShaderAccumulator::FinishAccumulating_WaterDepth`.

### Render states

The original uses D3D9 render states, texture-stage states and sampler states. `BSRenderState` wraps the device and keeps refcounted state locks so a pass can set a state and later restore it. A state is written only when its lock count is zero. `BSShader::SetupPassRenderStates` applies a pass's state list, and `BSShader::RestorePassRenderStates` restores it.

| D3D9 state | Original use | wgpu 31 equivalent | Gap |
| --- | --- | --- | --- |
| `D3DRS_CULLMODE` | Two-sided shader properties and special passes | `PrimitiveState.cull_mode` and `front_face` | None, but winding must be matched |
| `D3DRS_ZENABLE`, `ZWRITEENABLE`, `ZFUNC` | Depth test, depth write and compare | `DepthStencilState.depth_compare`, `depth_write_enabled` | None |
| `D3DRS_ALPHATESTENABLE`, `ALPHAREF`, `ALPHAFUNC` | Per-pixel alpha test | No fixed-function field; fragment shader `discard` | Must be shader-emulated |
| `D3DRS_ALPHABLENDENABLE`, `SRCBLEND`, `DESTBLEND`, `BLENDOP` | Alpha blending | `ColorTargetState.blend` | None for fixed factors; arbitrary per-draw state needs pipeline variants |
| `D3DRS_COLORWRITEENABLE` | Per-channel colour writes | `ColorTargetState.write_mask` | None |
| Stencil enable, fail, zfail, pass, func, ref, masks | Water stencil and shadow volumes | `StencilState`, render-pass stencil reference | None, but reference is a pass command |
| `D3DRS_FOGENABLE`, `FOGCOLOR`, `FOGTABLEMODE`, `FOGSTART`, `FOGEND`, `FOGDENSITY` | D3D9 fixed-function fog | No fog field in the pipeline; shader fog | Must be shader-emulated |
| Texture stage states | Multi-texture blending | Fragment shader and bind groups | No fixed-function combiners |
| Sampler states | Address, filter, mip, anisotropy, sRGB, LOD bias | `SamplerDescriptor` | No per-sampler mip LOD bias |
| `D3DRS_DEPTHBIAS`, `SLOPESCALEDEPTHBIAS` | Decals, shadow bias | `DepthBiasState` | None, but bias is pipeline state |
| `D3DRS_SCISSORTESTENABLE` | UI and viewport clipping | Render-pass scissor rect | None |
| `D3DRS_SRGBWRITEENABLE` | Gamma-correct render-target writes | sRGB texture view format | Conversion point must be matched |
| Point size and point sprite states | Particle and debug points | None; point topology has no size control | Must use quads or billboards |
| `D3DRS_CLIPPLANEENABLE` | Water clipping and special views | No user clip-plane field | Must use shader plane test or oblique projection |
| `D3DRS_MULTISAMPLEMASK` | Per-sample writes | `MultisampleState.mask` | None |

Citations: [S1] for the state enumeration, [S3] for texture stage states, [S4] for sampler states, [S5] for depth bias, [S6] for wgpu pipeline state, [S7] for wgpu primitive state, [S8] for wgpu depth/stencil state, [S9] for wgpu blend and colour target state, [S10] for wgpu sampler state, [S11] for wgpu multisample state.

### Alpha test and blend

The original alpha policy comes from `NiAlphaProperty`. Its flag word is interpreted as:

| Bits | Meaning |
| --- | --- |
| 0 | Alpha blend enable |
| 1–4 | Source blend factor |
| 5–8 | Destination blend factor |
| 9 | Alpha test enable |
| 10–12 | Alpha test function |
| 13 | No-sorter flag |
| Separate byte | Alpha test reference |

The blend factor values are the Gamebryo order: 0 one, 1 zero, 2 source colour, 3 inverse source colour, 4 destination colour, 5 inverse destination colour, 6 source alpha, 7 inverse source alpha, 8 destination alpha, 9 inverse destination alpha, 10 source alpha saturate. The test functions are 0 always, 1 less, 2 equal, 3 less-or-equal, 4 greater, 5 not-equal, 6 greater-or-equal, 7 never.

The default `NiAlphaProperty` flag word is `0xEC`: blend disabled, source factor 6, destination factor 7, test disabled, test function always. `NiD3DShader_SetupGeometryAlphaBlending` forces blending on when the material alpha or fade alpha is below one, even if the alpha property's blend bit is clear. If the blend bit is set it uses the property's source and destination factors; otherwise it uses source-alpha and inverse-source-alpha. `BSShader_SetupGeometryAlphaTesting` passes the property's test function and reference to the state cache.

The important parity point is that alpha test is a comparison function, not just a cutoff. Bevy's `AlphaMode::Mask` compares alpha against a threshold and treats values below it as transparent; it does not expose the full D3D9 comparison set. Arbitrary FNV alpha tests therefore need a shader `discard` with a uniform or a pipeline constant, not just a `StandardMaterial` alpha mode. Bevy's `AlphaMode` does provide opaque, mask, blend, premultiplied, alpha-to-coverage, add and multiply; custom blend factors still require `Material::specialize` or a custom pipeline.

Citations: reference unit `NiAlphaProperty`, `NiD3DShader_SetupGeometryAlphaBlending`, `BSShader_SetupGeometryAlphaTesting`, `BSRenderState`; [S12] for D3D9 blend factors, [S13] for D3D9 compare functions, [S14] for Bevy alpha modes, [S15] for Bevy material specialization.

### Shaders and constants

The original has 34 shader slots plus index zero, and each shader owns pass presets, vertex and pixel shader variants, texture stages, render-state groups and constant maps. Shader source is HLSL compiled for Shader Model 3.0, with a shader cache. The reference shows cached shader names such as distant LOD `.vso`/`.pso` files and HLSL paths such as `lighting\2x\v\...` and `distanttree\...`; whether the retail build ships both the source and the cache is an oracle question.

The constant system is a named map, not a fixed uniform block. `NiD3DShaderConstantMap` binds a name to a register, a size and a data source, and the shader updates only dirty entries. The lighting shader alone carries world, view and projection matrices, bone matrices, light positions and colours, material ambient/diffuse/specular/emissive weights, fog parameters, water fog plane, environment map settings, hair tint, refraction power, LOD texture parameters, toggles, eye position and a per-object light array. The water shader carries separate common data, variation amounts, fog, depth, sun light, per-light data, material colours, normal, reflection, refraction and noise textures. The particle shader carries wind, three colours, velocity, acceleration, scale, per-frame variables and a particle data array sized for 26 or 78 particles depending on renderer level.

| Shader family | Main constants and variants |
| --- | --- |
| `Lighting30Shader` | World/view/projection, bones, per-object lights, material channels, fog, water fog, envmap, hair tint, refraction, LOD parameters; 1x, 2x, 3x and ADT variants |
| `ShadowLightShader` | The same lighting families plus landscape, ADT/ADTS, texture effect, depth, normals, local map, velocity, envmap, silhouette, simple shadow and fog |
| `SkyShader` | Sky quad, sun occlusion, clouds, stars, horizon fade, moon/stars mask, sun glare; sky-property kinds |
| `WaterShader` | World/view/projection, common data, variation amounts, fog, depth, sun light, per-light data, material colours, normal/reflection/refraction/noise textures; 51 passes and 38 pixel shader variants |
| `ParticleShader` | World/view/projection, wind, colours, velocity, acceleration, scale, frame variables and particle array; subtexture offset and premultiplied-alpha variants |
| `GeometryDecalShader` | World/view/projection, skin and bone matrices, colour/power constants, two texture stages; skinned and static variants |
| `DistantLODShader` | Instanced LOD geometry, instance data, world/view/projection, fog and landscape parameters |
| `BSDistantTreeShader` | Tree instance data, fog colours, tree vertex shader, alpha-tested leaves and billboards |
| No-lighting and falloff shaders | World/view/projection, eye direction, bones, vertex colours, falloff and subtexture parameters |

Citations: reference units `BSShaderManager`, `Lighting30Shader`, `ShadowLightShader`, `SkyShader`, `WaterShader`, `ParticleShader`, `GeometryDecalShader`, `DistantLODShader`, `BSDistantTreeShader`, `BSShader`, `NiD3DShaderConstantMap`; [S16] for Shader Model 3.0.

The shader permutation drivers are the visible state dimensions: vertex format (static or skinned, vertex colours, tangent space, one or more UV sets), alpha test on or off, alpha blend mode, cull mode, depth test and write, colour write, stencil, fog on or off, texture count and which texture slots are active, lighting family and light count, shadow on or off, LOD family, and special flags such as eye environment mapping, hair tint, refraction, local map, velocity, silhouette and texture effect. A naive one-pipeline-per-combination approach will explode. The original avoids this with pass presets and a state cache; a parity renderer needs the same compact keying.

### Lighting

The original lighting model is not a single clustered forward pass. A shader property owns a list of active lights. The pass families are named 1x, 2x, 3x and ADT4/ADT10, which are different light-count and material techniques. Ambient, diffuse, specular, texture, environment-map, specular-texture and simple-shadow passes are separate preset families. The point-light setter refuses indices at or above 20, so the per-object point-light index space is bounded at 20 even though the scene light list can be larger.

Material handling includes diffuse, normal and specular textures, vertex colours, material alpha and fade alpha, specular LOD fade, hair tint, refraction power, environment mapping, water tint and forced darkness. `Lighting30Shader::SetupGeometryConstants_MaterialAlpha` treats ambient, diffuse, specular and emissive as separate weights and selects them from the shader property flags. `Lighting30Shader::SetupGeometryConstants_Lights` writes per-light positions, colours and radii, transforms point lights into model space, and handles water lighting and the silhouette render mode.

Bevy's `StandardMaterial` uses physically based metallic-roughness shading, clustered forward light selection, image-based lighting and a different shadow model. It cannot reproduce FNV's per-light technique selection, ambient/diffuse/specular pass split, water tint, forced-darkness rules or specular LOD fade. A custom phase can queue the draws and a custom pipeline can encode each technique, but the lighting math and the light-list selection must be reimplemented in the parity shader family.

Citations: reference units `BSShaderLightingProperty`, `BSShaderPPLightingProperty`, `Lighting30Shader`, `ShadowLightShader`; [S17] for Bevy PBR.

### Shadows

The reference exposes a per-light shadow path. It does not show a cascade selector; the sun is one shadow light among the shadow lights. `ShadowSceneNode::SetSunLight` creates a `ShadowSceneLight` for the sun or a default directional light. `ShadowSceneLight::UpdateShadow` builds an orthographic light frustum around the shadow scene, allocates or borrows a shadow texture, assigns the shadow accumulator, sets pass 7 and queues the depth view on the multi-threaded rendering system. `ShadowSceneLight::MTRenderFrustumDepthMap` sets the shadow camera, substitutes the light-space view matrix, renders the depth pass, and applies image-space effect 17 as a filter.

Point lights can use cube shadow maps: the shadow light has a cube-shadow flag, and the code checks whether the light can use a cube map. Shadow lights are sorted by fade state and active/fading fences. The accumulator keeps three sun occlusion queries and clears them after use. Shadow volumes also exist as passes 754 through 756, separate from the shadow-map path.

Bevy has directional cascaded shadow maps and per-light shadow views, but its cascade selection, filtering, bias and fade are its own. A custom Bevy phase can queue a shadow view per light and render a depth pass into a texture; a custom pipeline and shader must reproduce the original light frustum, depth encoding, filtering and fade. The reference does not expose the retail shadow-map resolution or filter kernel as a public constant; those are oracle questions.

Citations: reference units `ShadowSceneNode`, `ShadowSceneLight`, `BSShaderAccumulator`; [S18] for Bevy shadow-related PBR types.

### Fog

Fog is a property, not a D3D9 fixed-function state. `BSFogProperty` carries near and end distances, density and power, colour, water fog distances and colour, and a fog plane. `ShadowSceneNode::SetFogPropertyForIndex` installs a default fog property with huge distances and grey colour when none is supplied. Lighting shaders receive fog as a near/far/density packet and a colour packet; the water shader receives a separate fog packet with fog factor and fog height. The pass namespace also has explicit fog geometry passes 594 through 598 and a volumetric fog shader.

Bevy's `DistanceFog` supports linear, exponential, exponential-squared and atmospheric falloff, plus a directional-light colour term. FNV's power curve, water fog plane, fog-height term and volumetric fog pass are not the same function. A custom fog implementation in the parity shader family is required; `DistanceFog` can be used only if its curve is proven to match a specific FNV case.

Citations: reference units `BSFogProperty`, `ShadowSceneNode`, `Lighting30Shader`, `WaterShader`; [S19] for Bevy distance fog.

### Sky and weather

The sky is a painted sky quad, not a physical atmosphere. `SkyShader` creates a sky quad and has passes for the sky base, sky texture, moon/stars mask, stars, clouds, clouds underwater, sun glare, self-illumination sky, self-illumination clouds and sky quad. `SkyShader::SetupGeometryConstants` handles sky-property kinds for sky colour, clouds, stars, sun and moon, and applies a horizon fade. Weather supplies three cloud layers, four time-of-day colours per layer, cloud speeds and a precipitation model. Sun occlusion is a separate visibility test.

Bevy's `Atmosphere` is a physically based planetary atmosphere with a scattering medium and planet radii. It will not reproduce FNV's layered cloud textures, horizon fade, sun glare, moon/stars mask or weather colour interpolation. A custom sky phase and shader are required. The weather state machine, cloud scroll speeds, colour interpolation and precipitation model are game-side inputs to that phase.

Citations: reference units `SkyShader`, `TESWeather`, `PrecipitationShader`, `ShadowSceneNode`; [S20] for Bevy atmosphere.

### Water

Water is a renderer inside the renderer. `WaterShader::LoadStagesAndPasses` builds 51 passes and 38 pixel shader variants. The pass names cover exterior and interior water, wading water, no-depth, no-reflection, no-refraction, vertex-colour, specular-lighting and underwater variants. `WaterShader::SetupGeometryConstants` supplies material colours, height, amount, refraction, scale, reflection, fog, depth, sun light, per-light data, reflectivity and opacity.

The game side sets up a reflected camera about the water plane, accumulates a selective or world reflection texture, accumulates a sky reflection texture, renders a water depth texture, and uses stencil to restrict water drawing. `TESWaterSystem::MTRenderSelectiveReflectionTexture`, `MTRenderWorldReflectionTexture`, `MTRenderSkyReflectionTexture`, `MTRenderSelectiveDepthTexture` and `RenderWaterGroupStencil` are the main pieces. Wading water has its own geometry and stencil path. The water displacement simulation and FFT effect produce ripple normals. A water clip plane is set for rendering.

Bevy 0.20 has no built-in water renderer. A custom phase can create the reflection and refraction targets, run the reflected camera, render the stencil and depth passes, and draw the water surface. A custom pipeline and shader are required for the 51-pass material space, and the clip plane must become a shader plane test or an oblique projection because wgpu has no user clip-plane state.

Citations: reference units `WaterShader`, `TESWaterSystem`, `ImageSpaceEffectWaterDisplacement`, `ImageSpaceEffectWaterFFT`; [S6] and [S7] for the absence of user clip-plane state.

### Decals

The original decal path is geometry-based. `BSTempEffectSimpleDecal` clips the target mesh against six decal-box planes, generates new triangles with interpolated positions, normals and texture coordinates, creates a temporary triangle shape, attaches it to a decal node, and optionally issues an occlusion query to decide whether the decal is visible. `BGSDecalManager` manages simple decals, decal emitters, skin decal limits and per-cell decal lists. The geometry decal shader uses two texture stages, alpha test, a custom blend, colour writes and depth bias.

Bevy 0.20 now has decals: `ForwardDecal` uses a 1x1 quad and a material extension, and `ClusteredDecalPlugin` provides bounding-region projected decals. Those are screen-space or volume projections, not CPU-clipped per-target geometry with per-vertex normals and occlusion queries. Bevy's decal primitives are useful references and may cover simple flat decals, but they do not reproduce FNV's clipping against the target mesh, skinned decal geometry, occlusion-query culling or decal-node limits.

Citations: reference units `BSTempEffectSimpleDecal`, `BGSDecalManager`, `BGSDecalNode`, `GeometryDecalShader`; [S21] for Bevy decals.

### Particles and precipitation

Particles are a hybrid CPU/GPU system. `ParticleShaderProperty` keeps a CPU particle array, generates particles from geometry, collision bones or a ray, advances age and lifetime, and writes particle data for the vertex shader. `ParticleShader` expands the data into billboards on the GPU. The constant map holds wind, three colours, velocity, acceleration, scale adjustment, frame variables and a particle data array. The shader particle count is 26 or 78 depending on renderer level. The pass namespace has particle, particle prepass, particle-system, subtexture-offset, premultiplied-alpha and strip variants.

Precipitation is a separate shader. `PrecipitationShader` has a velocity constant and pass setup; weather supplies a precipitation model. It should be treated with particles in the parity schedule because it shares the billboard and weather inputs.

Bevy 0.20 has no built-in particle renderer. `bevy_hanabi` 0.20 is a third-party GPU particle plugin with a compute-based data model; it can produce particles but does not match FNV's CPU emitter, 26/78 per-draw layout, subtexture atlas, strip trails or wind/colour packet semantics without an adapter layer. A custom particle phase and shader are the parity path.

Citations: reference units `ParticleShader`, `ParticleShaderProperty`, `PrecipitationShader`, `TESWeather`; [S22] for Bevy Hanabi.

### LOD, terrain and grass

LOD is a set of separate mechanisms, not one system. `NiLODNode` selects a child by range LOD data. `BSFadeNode` has near and far fade distances and an alpha fade for objects that are fading in or out. `DistantLODShader` renders multi-instance LOD geometry grouped by cell. `BSDistantTreeShader` renders instanced distant trees with alpha-tested leaves and billboards. Terrain has its own distant LOD manager. Tall grass has its own shader and terrain-LOD manager.

Terrain itself is a four-quadrant cell mesh. Each quadrant is a 17 by 17 vertex grid, 289 vertices. A quadrant has a base landscape texture plus six additional layers. Each vertex carries blend weights for the layers, and each layer has a specular exponent. The landscape property builds tangent space, attaches the texture sets, stores the extra data pointers and builds the shader. `TESObjectLAND::AdjustTextureArrays` removes near-unused layers, computes per-vertex weights and chooses a default texture. Distant terrain is a separate LOD representation, not the same mesh at a lower mip.

Bevy 0.20's `bevy_pbr` provides no terrain renderer and no range-LOD node. Its experimental meshlet path is a different LOD mechanism. A custom terrain phase and material must own the quadrant mesh, the layer weights, the per-layer specular exponents, the tangent space and the distant LOD representation. LOD selection and fade can reuse Bevy visibility and transform data, but not Bevy's mesh LOD behaviour because there is none to reuse.

Citations: reference units `NiLODNode`, `BSFadeNode`, `DistantLODShader`, `BSDistantTreeShader`, `TESObjectLAND`, `TESTerrainLODManager`, `TallGrassShader`; [S17] for the Bevy PBR module list.

### Image-space effects

The image-space manager owns a list of effects and runs them in enum order. The effects visible in the reference include HDR, bloom, blur, depth of field, radial blur, depth radial blur, motion blur, get-hit, sunbeams, refraction, water displacement, water FFT, VATS scan, TV, noise, menu background and volumetric fog. Some are only active at the end of the frame; `PrepareEndOfFrameEffects` counts active effects and records the last active index.

A Bevy post-process node can express the chain: render to an HDR target, run a compute or full-screen pass per effect, ping-pong targets, and composite. Bevy's built-in bloom, tonemapping, SMAA, TAA, SSR and SSAO are available as references or reusable pieces, but the exact FNV effect order, blur kernels, radial blur centre selection, get-hit mask, sunbeam occlusion, water displacement and VATS/TV curves must be matched by custom shaders.

Citations: reference units `ImageSpaceManager`, `ImageSpaceEffectHDR`, `ImageSpaceEffectBloom`, `ImageSpaceEffectBlur`, `ImageSpaceEffectGetHit`, `ImageSpaceEffectSunbeams`, `ImageSpaceEffectRefraction`, `ImageSpaceEffectWaterDisplacement`, `ImageSpaceEffectVATSScan`, `ImageSpaceEffectTV`, `ImageSpaceEffectNoise`, `ImageSpaceEffectVolumetricFog`; [S17] for Bevy post-process types.

### D3D9-specific behaviour

The following behaviours are specific to D3D9 and have no direct wgpu equivalent. They are the places where a visually correct port can still fail parity.

| D3D9 behaviour | Why it matters | wgpu 31 / Bevy 0.20 handling |
| --- | --- | --- |
| Fixed-function alpha test | FNV uses arbitrary compare functions and 8-bit references | Fragment shader `discard` with a uniform or pipeline constant |
| Fixed-function fog | FNV uses a custom near/far/density/power curve and water fog plane | Shader implementation |
| Texture-stage combiners | FNV's multi-texture materials are stage-state programs | Shader and bind groups |
| Sampler mip LOD bias | FNV can bias mips per sampler | No `lod_bias` in `SamplerDescriptor`; use `textureSampleBias` or pre-biased mips |
| Point size and point sprites | D3D9 exposes point size and point sprites; any FNV effect that relies on them has no wgpu equivalent | Use quads or billboards |
| User clip planes | Water and special views clip against arbitrary planes | Shader plane test or oblique projection |
| sRGB write toggle | Gamma conversion point affects blending and post-process | Use sRGB view formats and verify the conversion point |
| Depth bias | Decals and shadows rely on slope and constant bias | `DepthBiasState` pipeline field |
| State blocks and state caching | The original changes state between passes and restores it | Pipeline cache plus explicit pass boundaries |
| Shader Model 3.0 and HLSL cache | Shipped shaders and cached `.vso`/`.pso` files | Port to WGSL/WESL; Bevy 0.20 uses WESL |
| Pixel centre and half-texel conventions | Post-process and decal sampling can shift by half a texel | Explicit UV correction and visual-frame tests |
| MSAA sample mask | Some passes restrict samples | `MultisampleState.mask` |

Citations: [S1] through [S11], [S16], [S23]; reference units `BSShaderManager`, `BSShader`, `BSRenderState`, `NiD3DShaderConstantMap`.

### What a custom Bevy render phase can express

A custom phase can express the frame skeleton and the draw submission:

- A `PhaseItem` type, a `ViewSortedRenderPhases` or `ViewBinnedRenderPhases` resource, queueing in `RenderSystems::Queue`, sorting in `PhaseSort`, and drawing in `Render` through a `TrackedRenderPass`.
- A custom `Draw` function or a `RenderCommand` that sets the pipeline, bind groups, vertex and index buffers, viewport, scissor, stencil reference and blend constant, then issues indexed, indirect, multi-draw, mesh or mesh-task draws.
- A custom render graph node that creates and orders render passes, reads and writes off-screen textures, and runs compute for post-process or GPU-driven work.
- Render targets for shadow maps, water reflection and refraction, water depth, HDR and post-process ping-pong.
- Occlusion queries through `RenderPassDescriptor.occlusion_query_set` and the raw wgpu pass from `TrackedRenderPass::wgpu_pass`.
- A material pipeline that specializes `RenderPipelineDescriptor` for vertex layout, primitive state, depth/stencil, multisample, blend and shader entry points.

Citations: [S24] for Bevy render phases, [S25] for the custom phase example, [S26] for `TrackedRenderPass`, [S27] for `RenderPassDescriptor`, [S15] for material specialization.

### What needs a custom pipeline and state cache

The original's `NiD3DPass`, `NiD3DRenderStateGroup` and `NiD3DShaderConstantMap` are a pipeline and state cache. The parity renderer needs the same three pieces:

1. A state key that covers primitive topology, cull, depth compare and write, depth bias, stencil, blend, colour write, multisample, render-target formats, vertex layout and shader permutation.
2. A pipeline cache that compiles one pipeline per unique key and reuses it across frames. Bevy's `PipelineCache` and `CachedRenderPipelineId` are the right storage, but the key and the specialization logic are ours.
3. A constant strategy that binds per-frame, per-view, per-material and per-draw data without a per-draw uniform upload. Bevy's dynamic uniform buffers and `AsBindGroup` can carry the data, but the original's named constant map with dirty flags must become an explicit layout and upload policy.

The state key must be compact. A full cross-product of every flag will produce thousands of pipelines. The original avoids that by grouping passes into presets and by using a small number of shader families with macros. A parity renderer should do the same: one shader family per lighting/water/sky/terrain/particle/decal role, with a small set of variants for vertex format, alpha test, shadow and texture count.

### What the API blocks or forces

These are hard API boundaries, not design preferences:

- No fixed-function alpha test, fog, texture-stage combiners or point sprites. Every one becomes shader code.
- No user clip planes. Water clipping must become a shader plane test or an oblique projection.
- No per-sampler mip LOD bias. The shader must sample with a bias or the asset pipeline must pre-bias mips.
- No per-draw render-state changes outside the pipeline. Every state tuple is a pipeline variant.
- No D3D9 state blocks. Pass boundaries and pipeline keys replace them.
- No guarantee that D3D9 pixel centres and half-texel offsets match WebGPU rasterization. Post-process and decal UVs need explicit correction and visual-frame tests.
- No sRGB write toggle independent of the render-target format. Choose sRGB view formats and verify where blending and post-process conversion happen.
- WebGPU's guaranteed texture-unit budget is 16 sampled textures per shader stage [S32]. The landscape, water and lighting shaders may exceed that if ported literally; texture arrays, bindless arrays on supported adapters, or a tighter material layout are required.
- WebGPU does not guarantee a geometry shader. The original path does not appear to need one, but any future effect that does must use mesh shaders, compute or CPU expansion. Mesh shaders are optional in Bevy 0.20 and not available on web [S29].

Citations: [S6], [S7], [S10], [S27], [S28], [S29], [S32] for WebGPU limits and Bevy's texture budget constant.

### Reusable Bevy pieces

Some Bevy 0.20 pieces are useful, but only after the parity math is checked:

- `PipelineCache`, `RenderPipelineDescriptor`, `TrackedRenderPass` and the render graph are infrastructure, not behaviour.
- `Material::specialize` is the natural hook for per-material state tuples and shader variants.
- `BinnedRenderPhase` and `ViewSortedRenderPhases` are the natural storage for opaque and alpha queues, but the sort key must be replaced with the original per-group depth key.
- `ForwardDecal` and `ClusteredDecalPlugin` are useful primitives for simple decals, not for FNV's CPU-clipped decal geometry.
- `Atmosphere`, `DistanceFog`, `VolumetricFog`, `ScreenSpaceReflections`, `ContactShadows` and `ScreenSpaceAmbientOcclusion` are references for effect structure; their math is not FNV's.
- `bevy_hanabi` is a GPU particle system with a different authoring and simulation model; it would need an adapter or a custom particle path.

Citations: [S15], [S17], [S19], [S20], [S21], [S22], [S24].

## Gaps ranked by parity impact

Impact is ordered by how many frames and pixels are affected, and by how visible a mismatch is without a pixel-diff harness.

| Rank | Gap | Original behaviour | Boundary | Parity impact |
| --- | --- | --- | --- | --- |
| 1 | Multi-pass lighting model | 1x/2x/3x and ADT light techniques, ambient/diffuse/specular/texture/envmap passes, per-object light lists, water tint and specular LOD fade | Custom phase plus custom lighting shader family and pipeline variants; Bevy clustered forward cannot be used as-is | Very high: every lit surface |
| 2 | Shadow-light system | Per-light orthographic shadow frustum, borrowed shadow texture, depth pass 7, image-space filter 17, cube shadows, shadow fade, sun occlusion queries, shadow volumes | Custom shadow views and depth pipelines; Bevy cascaded shadows do not match | Very high: all shadows and many interiors |
| 3 | Water | 51 passes, 38 pixel shaders, planar reflection, selective/world/sky reflection, refraction, depth, stencil, wading, FFT displacement, clip plane | Custom water phase, render targets, stencil and shader; no built-in Bevy water | Very high: large screen area and unique look |
| 4 | Sky and weather | Painted sky quad, three cloud layers, four time colours, sun occlusion, stars/moon, sun glare, weather precipitation | Custom sky phase and shader; Bevy atmosphere is a different model | Very high: always visible outdoors |
| 5 | Terrain and landscape | Four quadrants of 17x17 vertices, base plus six layers, per-vertex weights, per-layer specular exponents, tangent space, distant LOD | Custom terrain mesh and material; no built-in Bevy terrain | High: most exterior ground |
| 6 | Alpha ordering and alpha test | Per-geometry-group alpha sort key, arbitrary compare functions, forced blend for material/fade alpha, decals inserted between opaque and alpha | Custom sorted phase and shader discard; Bevy Mask is only a threshold | High: foliage, glass, decals, particles and water edges |
| 7 | Fog | Near/end/density/power curve, water fog plane, fog-height term, fog geometry passes, volumetric fog | Custom fog shader; Bevy DistanceFog is a different curve | High: depth cueing and interior haze |
| 8 | Decals | CPU clipping against six planes, generated geometry, decal node, occlusion query, depth bias and alpha test | Bevy decals are projected volumes/quads, not clipped per-target geometry | Medium-high: impacts, blood, signs and bullet holes |
| 9 | Particles and precipitation | CPU emitter plus GPU billboard expansion, 26/78 per draw, subtexture atlas, premultiplied alpha, strip trails, wind and colour over life | Custom particle phase and shader; Hanabi is a different data model | Medium-high: combat, weather and ambience |
| 10 | LOD and fade | Range LOD nodes, fade-node alpha, distant object LOD groups, distant tree instancing, terrain LOD, grass LOD | Custom selection and fade; Bevy has no range-LOD node | Medium: pop, silhouettes and distant readability |
| 11 | Image-space chain | HDR, bloom, blur, DOF, radial/motion blur, get-hit, sunbeams, refraction, water displacement, VATS/TV/noise | Bevy post-process nodes can express the chain; kernels and curves must be custom | Medium: screen-wide but easier to isolate |
| 12 | D3D9 raster and sampler details | Alpha test, fog, TSS, LOD bias, point sprites, clip planes, sRGB, depth bias, half-texel, state blocks | Shader workarounds, pipeline variants and visual tests | Medium but pervasive: small shifts and blend differences everywhere |

Why the order:

- Lighting and shadows decide the read of every solid surface and every interior. A mismatch here is visible in the first screenshot and contaminates every comparison.
- Water and sky are large, distinctive surfaces. They are also the easiest to identify as "not FNV" even when the geometry is correct.
- Terrain and alpha ordering decide most of the exterior image. Terrain is a large surface; alpha ordering decides foliage, glass and decals.
- Fog, decals, particles and LOD are important but more localized. They should follow the large surfaces, not lead.
- Image-space and D3D9 raster details are pervasive but can be tuned against a frame-diff harness once the large passes exist.

## Open questions

These need the retail oracle or a focused experiment. They are not answered by the reference alone.

- Does the retail build ship HLSL source, precompiled `.vso`/`.pso` caches, or both, and does it recompile on first load? The reference shows both path families.
- What are the retail shadow-map resolutions, formats, filter kernel and bias? The reference shows the shadow frustum and the image-space filter, not a public resolution constant.
- Is the sun a single shadow map, a small set of maps, or a cascade-like scheme? The reference shows one shadow light and a borrowed frustum texture; the selection policy and count need a capture.
- What is the exact blend and pass order for multi-light accumulation? The pass presets show state per technique, but the runtime pass selection and any additive or overwrite behaviour need a frame capture or shader trace.
- What is the exact alpha sort key and grouping? The reference shows per-group sorting and a max-of-depth-and-bound key; tie-breakers and the effective group count need confirmation.
- Which render targets are sRGB, and where does gamma conversion happen relative to blending and post-process? This decides whether a linear HDR chain can match the retail look.
- What half-texel or pixel-centre correction does the original use for post-process and decal sampling? D3D9 rasterization rules and WebGPU rules differ; a visual-frame test can measure the shift.
- What are the water reflection and refraction target sizes, stencil bits and clip-plane behaviour? The reference shows the passes and the reflected camera, not the retail settings.
- What are the sky cloud scroll speeds, time-of-day interpolation and sun-glare occlusion rules? Weather data gives the inputs; the runtime interpolation needs a capture.
- What are the terrain LOD thresholds, distant terrain tile sizes and grass density rules? The terrain LOD manager reads settings; the retail values are oracle data.
- What are the particle counts, sort order, subtexture atlas rules and strip-trail behaviour in the retail renderer level? The shader supports 26 or 78 particles; the actual level and sort need confirmation.
- What decal clip epsilon, depth bias and occlusion-query policy does the retail game use? The CPU clip and query exist; the tolerances need measurement.
- Which Bevy 0.20 features can be reused without a visual mismatch? Decals, atmosphere, distance fog and SSR are candidates, but each needs a side-by-side test before it is trusted.
- Are the WebGPU texture-unit and clip-plane limits acceptable for the desktop target, or does the parity renderer need a downlevel material layout? The landscape and water shaders are the pressure points.

## Source key

- [S1] Microsoft, `D3DRENDERSTATETYPE` enumeration: https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3drenderstatetype
- [S2] Microsoft, Direct3D 9 render states: https://learn.microsoft.com/en-us/windows/win32/direct3d9/render-states
- [S3] Microsoft, `D3DTEXTURESTAGESTATETYPE` enumeration: https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dtexturestagestatetype
- [S4] Microsoft, `D3DSAMPLERSTATETYPE` enumeration: https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dsamplerstatetype
- [S5] Microsoft, Depth Bias (Direct3D 9): https://learn.microsoft.com/en-us/windows/win32/direct3d9/depth-bias
- [S6] wgpu 31.0.1, `RenderPipelineDescriptor`: https://docs.rs/wgpu/31.0.1/wgpu/struct.RenderPipelineDescriptor.html
- [S7] wgpu 31.0.1, `PrimitiveState`: https://docs.rs/wgpu/31.0.1/wgpu/struct.PrimitiveState.html
- [S8] wgpu 31.0.1, `DepthStencilState`: https://docs.rs/wgpu/31.0.1/wgpu/struct.DepthStencilState.html
- [S9] wgpu 31.0.1, `BlendState` and `ColorTargetState`: https://docs.rs/wgpu/31.0.1/wgpu/struct.BlendState.html and https://docs.rs/wgpu/31.0.1/wgpu/struct.ColorTargetState.html
- [S10] wgpu 31.0.1, `SamplerDescriptor`: https://docs.rs/wgpu/31.0.1/wgpu/type.SamplerDescriptor.html
- [S11] wgpu 31.0.1, `MultisampleState`: https://docs.rs/wgpu/31.0.1/wgpu/struct.MultisampleState.html
- [S12] Microsoft, `D3DBLEND` enumeration: https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dblend
- [S13] Microsoft, `D3DCMPFUNC` enumeration: https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dcmpfunc
- [S14] Bevy 0.20.0, `AlphaMode`: https://docs.rs/bevy/0.20.0/bevy/prelude/enum.AlphaMode.html
- [S15] Bevy 0.20.0, `Material` trait: https://docs.rs/bevy/0.20.0/bevy/pbr/trait.Material.html
- [S16] Reference reading: `Lighting30Shader::LoadPixelShaders`, which loads Shader Model 3.0 variants.
- [S17] Bevy 0.20.0, `bevy_pbr` module index: https://docs.rs/bevy/0.20.0/bevy/pbr/index.html
- [S18] Reference reading: `ShadowSceneNode`, `ShadowSceneLight`; Bevy 0.20 `bevy_pbr` shadow types in [S17].
- [S19] Bevy 0.20.0, `DistanceFog`: https://docs.rs/bevy/0.20.0/bevy/pbr/struct.DistanceFog.html
- [S20] Bevy 0.20.0, `Atmosphere`: https://docs.rs/bevy/0.20.0/bevy/light/struct.Atmosphere.html
- [S21] Bevy 0.20.0, `bevy_pbr::decal`: https://docs.rs/bevy/0.20.0/bevy/pbr/decal/index.html
- [S22] bevy_hanabi 0.20.0: https://docs.rs/bevy_hanabi/0.20.0/bevy_hanabi/
- [S23] Microsoft, Rasterization Rules (Direct3D 9): https://learn.microsoft.com/en-us/windows/win32/direct3d9/rasterization-rules
- [S24] Bevy 0.20.0, `bevy_render::render_phase`: https://docs.rs/bevy/0.20.0/bevy/render/render_phase/index.html
- [S25] Bevy 0.20 custom render phase example: https://bevy.org/examples/shaders/custom-render-phase/
- [S26] Bevy 0.20.0, `TrackedRenderPass`: https://docs.rs/bevy/0.20.0/bevy/render/render_phase/struct.TrackedRenderPass.html
- [S27] wgpu 31.0.1, `RenderPassDescriptor`: https://docs.rs/wgpu/31.0.1/wgpu/struct.RenderPassDescriptor.html
- [S28] wgpu 31.0.1, `TextureFormat`: https://docs.rs/wgpu/31.0.1/wgpu/enum.TextureFormat.html
- [S29] Bevy 0.20.0 release notes, including WESL and mesh shaders: https://bevy.org/news/bevy-0-20/
- [S30] wgpu 31.0.0 release notes: https://github.com/gfx-rs/wgpu/releases/tag/v31.0.0
- [S31] Microsoft, `IDirect3DDevice9::BeginScene` and `IDirect3DDevice9::Present`: https://learn.microsoft.com/en-us/windows/win32/api/d3d9helper/nf-d3d9helper-idirect3ddevice9-beginscene and https://learn.microsoft.com/en-us/windows/win32/api/d3d9helper/nf-d3d9helper-idirect3ddevice9-present
- [S32] Bevy 0.20.0, `MESH_PIPELINE_VIEW_LAYOUT_SAFE_MAX_TEXTURES`: https://docs.rs/bevy/0.20.0/bevy/pbr/constant.MESH_PIPELINE_VIEW_LAYOUT_SAFE_MAX_TEXTURES.html

## Reference units read

`BSShaderManager`, `BSShaderAccumulator`, `BSBatchRenderer`, `BSRenderState`, `BSShader`, `BSFogProperty`, `ShadowSceneNode`, `ShadowSceneLight`, `Lighting30Shader`, `ShadowLightShader`, `SkyShader`, `WaterShader`, `ParticleShader`, `ParticleShaderProperty`, `PrecipitationShader`, `GeometryDecalShader`, `DistantLODShader`, `BSDistantTreeShader`, `TESWaterSystem`, `TESObjectLAND`, `TESTerrainLODManager`, `TallGrassShader`, `BGSDecalManager`, `BSTempEffectSimpleDecal`, `BGSDecalNode`, `ImageSpaceManager`, `ImageSpaceEffectHDR`, `ImageSpaceEffectBloom`, `ImageSpaceEffectBlur`, `ImageSpaceEffectGetHit`, `ImageSpaceEffectSunbeams`, `ImageSpaceEffectRefraction`, `ImageSpaceEffectWaterDisplacement`, `ImageSpaceEffectVATSScan`, `ImageSpaceEffectTV`, `ImageSpaceEffectNoise`, `ImageSpaceEffectVolumetricFog`, `NiAlphaProperty`, `NiLODNode`, `BSFadeNode`, `NiD3DShaderConstantMap`, `NiDX9Renderer`.

These names are used only to identify the behaviour being described. No decompiled code, identifiers or layout details are copied into this document.
