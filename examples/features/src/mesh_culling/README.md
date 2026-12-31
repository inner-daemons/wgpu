# mesh_culling

This example draws 64 instances of a mesh with mesh shaders, and only spends work on the parts that the camera can see.

The mesh is split into _meshlets_, small groups of at most 64 vertices and 124 triangles, each with a color of its own. For every instance, the task shader

- picks one of three levels of detail by the distance to the camera,
- skips the meshlets whose bounding sphere is outside the view frustum,
- skips the meshlets whose triangles all face away from the camera, which it knows from a cone around their normals,

and dispatches a mesh shader workgroup for each meshlet that is left.

Culling doesn't change the picture. To see what it does, freeze the camera that culling uses, while the other one keeps moving. This also freezes the levels of detail, which follow the culling camera.

## To Run

```
cargo run --bin wgpu-examples mesh_culling
```

## Controls

- `F`: freeze or unfreeze the culling camera.
- `C`: turn culling off and on.
- Arrow up and down: move closer or further away.

## Screenshot

![The mesh_culling example](./screenshot.png)
