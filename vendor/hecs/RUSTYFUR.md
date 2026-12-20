Local hecs 0.10.5 from the Cargo registry, distributed under LICENSE-MIT.
Only sources, licenses, README and the normalized manifest are included. Bench target omitted.
RustyFur keeps TypeInfo names in release, exposes EntityRef::component_info, and adds a
World removal listener after successful remove/exchange. In-place updates and transfers
with World::take retain component identity. See hierarchy/component_lookup.rs and
runtime_scenes/object_reference.rs. Preserve these changes when upgrading hecs.
