+++
category = "bug-fixes"
area = "naga"
+++

Fixed HLSL output for mesh shaders with more than one `@per_primitive` location, which DXC rejected. Per-primitive fragment inputs are now `nointerpolation`.
