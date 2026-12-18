//! Access to the scene stream's chunk state for shared stream systems.

use super::{ChunkStream, ChunkStreamResource, SceneStream};

impl ChunkStreamResource for SceneStream {
    fn chunks_mut(&mut self) -> &mut ChunkStream {
        &mut self.chunks
    }
}
