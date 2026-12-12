//! Differential tests for the distant terrain family under both x87 control words.

use engine as _;

#[path = "typed_distant_terrain/object_block.rs"]
mod object_block;
#[path = "typed_distant_terrain/terrain_chunk.rs"]
mod terrain_chunk;
#[path = "typed_distant_terrain/terrain_node.rs"]
mod terrain_node;
#[path = "typed_distant_terrain/tree_block.rs"]
mod tree_block;
#[path = "typed_distant_terrain/world.rs"]
mod world;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;
#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;
