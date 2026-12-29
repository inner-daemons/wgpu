/// Options for how a backend prepares the outputs of mesh shaders.
///
/// With both off, the shader must keep to the rules of the target API itself.
/// Breaking them is undefined behavior.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(feature = "deserialize", serde(default))]
pub struct MeshOutputOptions {
    /// Clamp the vertex and primitive counts and the vertex indices of
    /// primitives, and drop writes to outputs that are out of range.
    pub checks: bool,
    /// Zero all vertices, primitives and vertex indices before the shader
    /// writes them.
    pub zero_init: bool,
}

impl Default for MeshOutputOptions {
    fn default() -> Self {
        Self {
            checks: true,
            zero_init: true,
        }
    }
}
