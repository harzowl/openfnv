//! PROTOTYPE for issue #4: the object model.
//!
//! This is throwaway code. It answers one question: does a header arena with
//! typed component tables, generational handles and ordered cell ownership
//! model forms, references and the Bevy mirror without losing domain types?
//!
//! Run with:
//!
//! ```sh
//! rustc --edition 2024 prototype/object_model.rs -o /tmp/object_model
//! /tmp/object_model
//! ```

use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct FormId {
    raw: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct RefId {
    raw: u32,
}

/// A typed slot reference. The generation invalidates stale handles.
struct Handle<T> {
    slot: usize,
    generation: u32,
    marker: PhantomData<T>,
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Handle<T> {}

impl<T> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.slot == other.slot && self.generation == other.generation
    }
}

impl<T> Eq for Handle<T> {}

impl<T> Hash for Handle<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.slot.hash(state);
        self.generation.hash(state);
    }
}

impl<T> fmt::Debug for Handle<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.slot, self.generation)
    }
}

struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

struct Arena<T> {
    slots: Vec<Slot<T>>,
    order: Vec<Handle<T>>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    fn new() -> Self {
        Self {
            slots: Vec::new(),
            order: Vec::new(),
        }
    }

    fn insert(&mut self, value: T) -> Handle<T> {
        self.slots.push(Slot {
            generation: 0,
            value: Some(value),
        });
        let handle = Handle {
            slot: self.slots.len() - 1,
            generation: 0,
            marker: PhantomData,
        };
        self.order.push(handle);
        handle
    }

    fn get(&self, handle: Handle<T>) -> Option<&T> {
        let slot = self.slots.get(handle.slot)?;

        if slot.generation != handle.generation {
            return None;
        }

        slot.value.as_ref()
    }

    fn get_mut(&mut self, handle: Handle<T>) -> Option<&mut T> {
        let slot = self.slots.get_mut(handle.slot)?;

        if slot.generation != handle.generation {
            return None;
        }

        slot.value.as_mut()
    }

    fn remove(&mut self, handle: Handle<T>) -> Option<T> {
        let slot = self.slots.get_mut(handle.slot)?;

        if slot.generation != handle.generation {
            return None;
        }

        let value = slot.value.take();
        slot.generation = slot.generation.wrapping_add(1);
        self.order.retain(|entry| *entry != handle);
        value
    }

    fn iter(&self) -> impl Iterator<Item = (Handle<T>, &T)> {
        self.order
            .iter()
            .filter_map(|handle| self.get(*handle).map(|value| (*handle, value)))
    }
}

/// Typed storage for one component, keyed by a typed handle.
struct Table<K, V> {
    values: HashMap<K, V>,
}

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> Table<K, V> {
    fn new() -> Self {
        Self {
            values: HashMap::new(),
        }
    }
}

impl<K: Eq + Hash, V> Table<K, V> {
    fn insert(&mut self, key: K, value: V) {
        self.values.insert(key, value);
    }

    fn get(&self, key: K) -> Option<&V> {
        self.values.get(&key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormKind {
    Static,
    Container,
    Actor,
}

struct Form {
    id: FormId,
    kind: FormKind,
}

struct Model {
    path: String,
}

struct Container {
    items: Vec<FormId>,
}

struct Actor {
    name: String,
}

struct Cell {
    name: String,
    references: Vec<Handle<Reference>>,
}

#[derive(Debug)]
struct Reference {
    ref_id: RefId,
    base: Handle<Form>,
    cell: Handle<Cell>,
}

#[derive(Default)]
struct World {
    forms: Arena<Form>,
    models: Table<Handle<Form>, Model>,
    containers: Table<Handle<Form>, Container>,
    actors: Table<Handle<Reference>, Actor>,
    cells: Arena<Cell>,
    references: Arena<Reference>,
}

impl World {
    fn add_form(&mut self, id: FormId, kind: FormKind) -> Handle<Form> {
        self.forms.insert(Form { id, kind })
    }

    fn add_cell(&mut self, name: &str) -> Handle<Cell> {
        self.cells.insert(Cell {
            name: name.to_string(),
            references: Vec::new(),
        })
    }

    fn place(&mut self, base: Handle<Form>, cell: Handle<Cell>, ref_id: RefId) -> Handle<Reference> {
        let reference = self.references.insert(Reference {
            ref_id,
            base,
            cell,
        });

        if let Some(target) = self.cells.get_mut(cell) {
            target.references.push(reference);
        }

        reference
    }

    fn move_reference(&mut self, reference: Handle<Reference>, target: Handle<Cell>) {
        let Some(current) = self.references.get(reference).map(|item| item.cell) else {
            return;
        };

        if let Some(cell) = self.cells.get_mut(current) {
            cell.references.retain(|entry| *entry != reference);
        }

        if let Some(item) = self.references.get_mut(reference) {
            item.cell = target;
        }

        if let Some(cell) = self.cells.get_mut(target) {
            cell.references.push(reference);
        }
    }

    fn remove_reference(&mut self, reference: Handle<Reference>) -> Option<Reference> {
        let cell = self.references.get(reference).map(|item| item.cell)?;

        if let Some(target) = self.cells.get_mut(cell) {
            target.references.retain(|entry| *entry != reference);
        }

        self.references.remove(reference)
    }

    fn remove_cell(&mut self, cell: Handle<Cell>) {
        let Some(contents) = self.cells.get(cell).map(|item| item.references.clone()) else {
            return;
        };

        self.cells.remove(cell);

        for reference in contents {
            self.references.remove(reference);
        }
    }

    fn model(&self, form: Handle<Form>) -> Option<&Model> {
        self.models.get(form)
    }

    fn references_in(&self, cell: Handle<Cell>) -> Vec<Handle<Reference>> {
        self.cells
            .get(cell)
            .map(|item| item.references.clone())
            .unwrap_or_default()
    }

    fn save(&self) -> (Vec<SavedForm>, Vec<SavedReference>) {
        let mut forms = Vec::new();

        for (handle, form) in self.forms.iter() {
            forms.push(SavedForm {
                id: form.id,
                kind: form.kind,
                model: self.model(handle).map(|model| model.path.clone()),
            });
        }

        let mut references = Vec::new();

        for (_, reference) in self.references.iter() {
            let base = self
                .forms
                .get(reference.base)
                .map(|form| form.id)
                .expect("live reference has a base");
            let cell = self
                .cells
                .get(reference.cell)
                .map(|cell| cell.name.clone())
                .expect("live reference has a cell");

            references.push(SavedReference {
                ref_id: reference.ref_id,
                base,
                cell,
            });
        }

        (forms, references)
    }
}

#[derive(Debug)]
struct SavedForm {
    id: FormId,
    kind: FormKind,
    model: Option<String>,
}

#[derive(Debug)]
struct SavedReference {
    ref_id: RefId,
    base: FormId,
    cell: String,
}

/// The host-side mirror. The core never sees these entity ids.
#[derive(Default)]
struct BevyMirror {
    entities: HashMap<Handle<Reference>, u32>,
    next: u32,
}

impl BevyMirror {
    fn sync(&mut self, world: &World) {
        let live: Vec<Handle<Reference>> = world.references.iter().map(|(handle, _)| handle).collect();
        self.entities
            .retain(|handle, _| live.iter().any(|entry| entry == handle));

        for handle in live {
            if self.entities.contains_key(&handle) {
                continue;
            }

            self.entities.insert(handle, self.next);
            self.next += 1;
        }
    }
}

fn print_world(world: &World) {
    println!("  forms:");
    for (handle, form) in world.forms.iter() {
        let model = world.model(handle).map_or("-", |model| model.path.as_str());
        println!("    {handle:?} {:?} model={model}", form.id);
    }

    println!("  cells:");
    for (handle, cell) in world.cells.iter() {
        let names: Vec<String> = cell
            .references
            .iter()
            .map(|reference| format!("{reference:?}"))
            .collect();
        println!("    {handle:?} {} refs=[{}]", cell.name, names.join(", "));
    }

    println!("  references:");
    for (handle, reference) in world.references.iter() {
        let base = world
            .forms
            .get(reference.base)
            .map_or("stale".to_string(), |form| format!("{:?}", form.id));
        let cell = world
            .cells
            .get(reference.cell)
            .map_or("stale".to_string(), |cell| cell.name.clone());
        let actor = world
            .actors
            .get(handle)
            .map_or("-", |actor| actor.name.as_str());
        println!(
            "    {handle:?} {:?} base={base} cell={cell} actor={actor}",
            reference.ref_id
        );
    }
}

fn main() {
    println!("PROTOTYPE #4: header arena + typed tables + generational handles.");

    let mut world = World::default();

    println!("\n== 1. Add forms, a model component, a cell and two references ==");
    let rock = world.add_form(FormId { raw: 0x0000_0800 }, FormKind::Static);
    world.models.insert(
        rock,
        Model {
            path: "meshes\\rocks\\rock01.nif".to_string(),
        },
    );
    let box_form = world.add_form(FormId { raw: 0x0000_0900 }, FormKind::Container);
    world.containers.insert(
        box_form,
        Container {
            items: vec![FormId { raw: 0x0000_0a00 }],
        },
    );

    let goodsprings = world.add_cell("Goodsprings");
    let saloon = world.add_cell("Prospector Saloon");
    let first = world.place(rock, goodsprings, RefId { raw: 0x0010_0001 });
    let second = world.place(box_form, goodsprings, RefId { raw: 0x0010_0002 });
    print_world(&world);

    println!("\n== 2. Move the second reference to another cell ==");
    world.move_reference(second, saloon);
    print_world(&world);

    println!("\n== 3. Remove the first reference; its handle must go stale ==");
    world.remove_reference(first);
    println!("  first handle after removal: {:?}", world.references.get(first));
    print_world(&world);

    println!("\n== 4. Remove the saloon; its reference must vanish too ==");
    world.remove_cell(saloon);
    println!("  second handle after cell removal: {:?}", world.references.get(second));
    print_world(&world);

    println!("\n== 5. Save identity: FormID, RefID and cell name, never a handle ==");
    let npc = world.add_form(FormId { raw: 0x0000_0c00 }, FormKind::Actor);
    world.models.insert(
        npc,
        Model {
            path: r"meshes\characters\sunny.nif".to_string(),
        },
    );
    let npc_ref = world.place(npc, goodsprings, RefId { raw: 0x0010_0004 });
    world.actors.insert(
        npc_ref,
        Actor {
            name: "Sunny Smiles".to_string(),
        },
    );
    print_world(&world);
    let (forms, references) = world.save();
    println!("  forms: {forms:?}");
    println!("  references: {references:?}");

    println!("\n== 6. Bevy mirror: handles map to host entity ids ==");
    println!(
        "  Goodsprings reference order: {:?}",
        world.references_in(goodsprings)
    );
    let mut mirror = BevyMirror::default();
    mirror.sync(&world);
    println!("  entities: {:?}", mirror.entities);

    let after_save = world.add_form(FormId { raw: 0x0000_0b00 }, FormKind::Actor);
    world.models.insert(
        after_save,
        Model {
            path: "meshes\\actors\\placeholder.nif".to_string(),
        },
    );
    let third = world.place(after_save, goodsprings, RefId { raw: 0x0010_0003 });
    mirror.sync(&world);
    println!("  entities after a new reference: {:?}", mirror.entities);
    println!("  new reference handle: {third:?}");

    println!("\nDONE: domain types stay, tables are storage, handles never enter a save.");
}
