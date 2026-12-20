# Реестр бинарного интерфейса

Дамп официальной Windows-сборки содержит следующие singleton-объекты, структуры нативного вызова и конфигурации размещения значений. Размеры указаны в байтах. Название конфигурации задаёт точность real_t и разрядность указателей.

## Singleton-объекты

- `Performance` · [Performance](api/type-Performance.md)
- `Engine` · [Engine](api/type-Engine.md)
- `ProjectSettings` · [ProjectSettings](api/type-ProjectSettings.md)
- `OS` · [OS](api/type-OS.md)
- `Time` · [Time](api/type-Time.md)
- `ClassDB` · [ClassDB](api/type-ClassDB.md)
- `TextServerManager` · [TextServerManager](api/type-TextServerManager.md)
- `NavigationServer2DManager` · [NavigationServer2DManager](api/type-NavigationServer2DManager.md)
- `PhysicsServer2DManager` · [PhysicsServer2DManager](api/type-PhysicsServer2DManager.md)
- `NavigationServer3DManager` · [NavigationServer3DManager](api/type-NavigationServer3DManager.md)
- `PhysicsServer3DManager` · [PhysicsServer3DManager](api/type-PhysicsServer3DManager.md)
- `NavigationMeshGenerator` · [NavigationMeshGenerator](api/type-NavigationMeshGenerator.md)
- `IP` · [IP](api/type-IP.md)
- `Geometry2D` · [Geometry2D](api/type-Geometry2D.md)
- `Geometry3D` · [Geometry3D](api/type-Geometry3D.md)
- `ResourceLoader` · [ResourceLoader](api/type-ResourceLoader.md)
- `ResourceSaver` · [ResourceSaver](api/type-ResourceSaver.md)
- `Marshalls` · [Marshalls](api/type-Marshalls.md)
- `TranslationServer` · [TranslationServer](api/type-TranslationServer.md)
- `Input` · [Input](api/type-Input.md)
- `InputMap` · [InputMap](api/type-InputMap.md)
- `EngineDebugger` · [EngineDebugger](api/type-EngineDebugger.md)
- `GDExtensionManager` · [GDExtensionManager](api/type-GDExtensionManager.md)
- `ResourceUID` · [ResourceUID](api/type-ResourceUID.md)
- `WorkerThreadPool` · [WorkerThreadPool](api/type-WorkerThreadPool.md)
- `ThemeDB` · [ThemeDB](api/type-ThemeDB.md)
- `EditorInterface` · [EditorInterface](api/type-EditorInterface.md)
- `GDScriptLanguageProtocol` · [GDScriptLanguageProtocol](api/type-GDScriptLanguageProtocol.md)
- `JavaClassWrapper` · [JavaClassWrapper](api/type-JavaClassWrapper.md)
- `JavaScriptBridge` · [JavaScriptBridge](api/type-JavaScriptBridge.md)
- `AccessibilityServer` · [AccessibilityServer](api/type-AccessibilityServer.md)
- `AudioServer` · [AudioServer](api/type-AudioServer.md)
- `CameraServer` · [CameraServer](api/type-CameraServer.md)
- `DisplayServer` · [DisplayServer](api/type-DisplayServer.md)
- `NativeMenu` · [NativeMenu](api/type-NativeMenu.md)
- `RenderingServer` · [RenderingServer](api/type-RenderingServer.md)
- `NavigationServer2D` · [NavigationServer2D](api/type-NavigationServer2D.md)
- `NavigationServer3D` · [NavigationServer3D](api/type-NavigationServer3D.md)
- `PhysicsServer2D` · [PhysicsServer2D](api/type-PhysicsServer2D.md)
- `PhysicsServer3D` · [PhysicsServer3D](api/type-PhysicsServer3D.md)
- `XRServer` · [XRServer](api/type-XRServer.md)

## Нативные структуры

### AudioFrame

```cpp
float left;
float right;
```

### CaretInfo

```cpp
Rect2 leading_caret;
Rect2 trailing_caret;
TextServer::Direction leading_direction;
TextServer::Direction trailing_direction;
```

### Glyph

```cpp
int start = -1;
int end = -1;
uint8_t count = 0;
uint8_t repeat = 1;
uint16_t flags = 0;
float x_off = 0.f;
float y_off = 0.f;
float advance = 0.f;
RID font_rid;
int font_size = 0;
int32_t index = 0;
```

### ObjectID

```cpp
uint64_t id = 0;
```

### PhysicsServer2DExtensionMotionResult

```cpp
Vector2 travel;
Vector2 remainder;
Vector2 collision_point;
Vector2 collision_normal;
Vector2 collider_velocity;
real_t collision_depth;
real_t collision_safe_fraction;
real_t collision_unsafe_fraction;
int collision_local_shape;
ObjectID collider_id;
RID collider;
int collider_shape;
```

### PhysicsServer2DExtensionRayResult

```cpp
Vector2 position;
Vector2 normal;
RID rid;
ObjectID collider_id;
Object *collider;
int shape;
```

### PhysicsServer2DExtensionShapeRestInfo

```cpp
Vector2 point;
Vector2 normal;
RID rid;
ObjectID collider_id;
int shape;
Vector2 linear_velocity;
```

### PhysicsServer2DExtensionShapeResult

```cpp
RID rid;
ObjectID collider_id;
Object *collider;
int shape;
```

### PhysicsServer3DExtensionMotionCollision

```cpp
Vector3 position;
Vector3 normal;
Vector3 collider_velocity;
Vector3 collider_angular_velocity;
real_t depth;
int local_shape;
ObjectID collider_id;
RID collider;
int collider_shape;
```

### PhysicsServer3DExtensionMotionResult

```cpp
Vector3 travel;
Vector3 remainder;
real_t collision_depth;
real_t collision_safe_fraction;
real_t collision_unsafe_fraction;
PhysicsServer3DExtensionMotionCollision collisions[32];
int collision_count;
```

### PhysicsServer3DExtensionRayResult

```cpp
Vector3 position;
Vector3 normal;
RID rid;
ObjectID collider_id;
Object *collider;
int shape;
int face_index;
```

### PhysicsServer3DExtensionShapeRestInfo

```cpp
Vector3 point;
Vector3 normal;
RID rid;
ObjectID collider_id;
int shape;
Vector3 linear_velocity;
```

### PhysicsServer3DExtensionShapeResult

```cpp
RID rid;
ObjectID collider_id;
Object *collider;
int shape;
```

### ScriptLanguageExtensionProfilingInfo

```cpp
StringName signature;
uint64_t call_count;
uint64_t total_time;
uint64_t self_time;
```

## Размеры встроенных типов

### float_32

- Nil · 0
- bool · 1
- int · 8
- float · 8
- String · 4
- Vector2 · 8
- Vector2i · 8
- Rect2 · 16
- Rect2i · 16
- Vector3 · 12
- Vector3i · 12
- Transform2D · 24
- Vector4 · 16
- Vector4i · 16
- Plane · 16
- Quaternion · 16
- AABB · 24
- Basis · 36
- Transform3D · 48
- Projection · 64
- Color · 16
- StringName · 4
- NodePath · 4
- RID · 8
- Object · 4
- Callable · 16
- Signal · 16
- Dictionary · 4
- Array · 4
- PackedByteArray · 8
- PackedInt32Array · 8
- PackedInt64Array · 8
- PackedFloat32Array · 8
- PackedFloat64Array · 8
- PackedStringArray · 8
- PackedVector2Array · 8
- PackedVector3Array · 8
- PackedColorArray · 8
- PackedVector4Array · 8
- Variant · 24

### float_64

- Nil · 0
- bool · 1
- int · 8
- float · 8
- String · 8
- Vector2 · 8
- Vector2i · 8
- Rect2 · 16
- Rect2i · 16
- Vector3 · 12
- Vector3i · 12
- Transform2D · 24
- Vector4 · 16
- Vector4i · 16
- Plane · 16
- Quaternion · 16
- AABB · 24
- Basis · 36
- Transform3D · 48
- Projection · 64
- Color · 16
- StringName · 8
- NodePath · 8
- RID · 8
- Object · 8
- Callable · 16
- Signal · 16
- Dictionary · 8
- Array · 8
- PackedByteArray · 16
- PackedInt32Array · 16
- PackedInt64Array · 16
- PackedFloat32Array · 16
- PackedFloat64Array · 16
- PackedStringArray · 16
- PackedVector2Array · 16
- PackedVector3Array · 16
- PackedColorArray · 16
- PackedVector4Array · 16
- Variant · 24

### double_32

- Nil · 0
- bool · 1
- int · 8
- float · 8
- String · 4
- Vector2 · 16
- Vector2i · 8
- Rect2 · 32
- Rect2i · 16
- Vector3 · 24
- Vector3i · 12
- Transform2D · 48
- Vector4 · 32
- Vector4i · 16
- Plane · 32
- Quaternion · 32
- AABB · 48
- Basis · 72
- Transform3D · 96
- Projection · 128
- Color · 16
- StringName · 4
- NodePath · 4
- RID · 8
- Object · 4
- Callable · 16
- Signal · 16
- Dictionary · 4
- Array · 4
- PackedByteArray · 8
- PackedInt32Array · 8
- PackedInt64Array · 8
- PackedFloat32Array · 8
- PackedFloat64Array · 8
- PackedStringArray · 8
- PackedVector2Array · 8
- PackedVector3Array · 8
- PackedColorArray · 8
- PackedVector4Array · 8
- Variant · 40

### double_64

- Nil · 0
- bool · 1
- int · 8
- float · 8
- String · 8
- Vector2 · 16
- Vector2i · 8
- Rect2 · 32
- Rect2i · 16
- Vector3 · 24
- Vector3i · 12
- Transform2D · 48
- Vector4 · 32
- Vector4i · 16
- Plane · 32
- Quaternion · 32
- AABB · 48
- Basis · 72
- Transform3D · 96
- Projection · 128
- Color · 16
- StringName · 8
- NodePath · 8
- RID · 8
- Object · 8
- Callable · 16
- Signal · 16
- Dictionary · 8
- Array · 8
- PackedByteArray · 16
- PackedInt32Array · 16
- PackedInt64Array · 16
- PackedFloat32Array · 16
- PackedFloat64Array · 16
- PackedStringArray · 16
- PackedVector2Array · 16
- PackedVector3Array · 16
- PackedColorArray · 16
- PackedVector4Array · 16
- Variant · 40

## Смещения полей

### float_32

- Vector2 · x +0 (float), y +4 (float)
- Vector2i · x +0 (int32), y +4 (int32)
- Rect2 · position +0 (Vector2), size +8 (Vector2)
- Rect2i · position +0 (Vector2i), size +8 (Vector2i)
- Vector3 · x +0 (float), y +4 (float), z +8 (float)
- Vector3i · x +0 (int32), y +4 (int32), z +8 (int32)
- Transform2D · x +0 (Vector2), y +8 (Vector2), origin +16 (Vector2)
- Vector4 · x +0 (float), y +4 (float), z +8 (float), w +12 (float)
- Vector4i · x +0 (int32), y +4 (int32), z +8 (int32), w +12 (int32)
- Plane · normal +0 (Vector3), d +12 (float)
- Quaternion · x +0 (float), y +4 (float), z +8 (float), w +12 (float)
- AABB · position +0 (Vector3), size +12 (Vector3)
- Basis · x +0 (Vector3), y +12 (Vector3), z +24 (Vector3)
- Transform3D · basis +0 (Basis), origin +36 (Vector3)
- Projection · x +0 (Vector4), y +16 (Vector4), z +32 (Vector4), w +48 (Vector4)
- Color · r +0 (float), g +4 (float), b +8 (float), a +12 (float)

### float_64

- Vector2 · x +0 (float), y +4 (float)
- Vector2i · x +0 (int32), y +4 (int32)
- Rect2 · position +0 (Vector2), size +8 (Vector2)
- Rect2i · position +0 (Vector2i), size +8 (Vector2i)
- Vector3 · x +0 (float), y +4 (float), z +8 (float)
- Vector3i · x +0 (int32), y +4 (int32), z +8 (int32)
- Transform2D · x +0 (Vector2), y +8 (Vector2), origin +16 (Vector2)
- Vector4 · x +0 (float), y +4 (float), z +8 (float), w +12 (float)
- Vector4i · x +0 (int32), y +4 (int32), z +8 (int32), w +12 (int32)
- Plane · normal +0 (Vector3), d +12 (float)
- Quaternion · x +0 (float), y +4 (float), z +8 (float), w +12 (float)
- AABB · position +0 (Vector3), size +12 (Vector3)
- Basis · x +0 (Vector3), y +12 (Vector3), z +24 (Vector3)
- Transform3D · basis +0 (Basis), origin +36 (Vector3)
- Projection · x +0 (Vector4), y +16 (Vector4), z +32 (Vector4), w +48 (Vector4)
- Color · r +0 (float), g +4 (float), b +8 (float), a +12 (float)

### double_32

- Vector2 · x +0 (double), y +8 (double)
- Vector2i · x +0 (int32), y +4 (int32)
- Rect2 · position +0 (Vector2), size +16 (Vector2)
- Rect2i · position +0 (Vector2i), size +8 (Vector2i)
- Vector3 · x +0 (double), y +8 (double), z +16 (double)
- Vector3i · x +0 (int32), y +4 (int32), z +8 (int32)
- Transform2D · x +0 (Vector2), y +16 (Vector2), origin +32 (Vector2)
- Vector4 · x +0 (double), y +8 (double), z +16 (double), w +24 (double)
- Vector4i · x +0 (int32), y +4 (int32), z +8 (int32), w +12 (int32)
- Plane · normal +0 (Vector3), d +24 (double)
- Quaternion · x +0 (double), y +8 (double), z +16 (double), w +24 (double)
- AABB · position +0 (Vector3), size +24 (Vector3)
- Basis · x +0 (Vector3), y +24 (Vector3), z +48 (Vector3)
- Transform3D · basis +0 (Basis), origin +72 (Vector3)
- Projection · x +0 (Vector4), y +32 (Vector4), z +64 (Vector4), w +96 (Vector4)
- Color · r +0 (float), g +4 (float), b +8 (float), a +12 (float)

### double_64

- Vector2 · x +0 (double), y +8 (double)
- Vector2i · x +0 (int32), y +4 (int32)
- Rect2 · position +0 (Vector2), size +16 (Vector2)
- Rect2i · position +0 (Vector2i), size +8 (Vector2i)
- Vector3 · x +0 (double), y +8 (double), z +16 (double)
- Vector3i · x +0 (int32), y +4 (int32), z +8 (int32)
- Transform2D · x +0 (Vector2), y +16 (Vector2), origin +32 (Vector2)
- Vector4 · x +0 (double), y +8 (double), z +16 (double), w +24 (double)
- Vector4i · x +0 (int32), y +4 (int32), z +8 (int32), w +12 (int32)
- Plane · normal +0 (Vector3), d +24 (double)
- Quaternion · x +0 (double), y +8 (double), z +16 (double), w +24 (double)
- AABB · position +0 (Vector3), size +24 (Vector3)
- Basis · x +0 (Vector3), y +24 (Vector3), z +48 (Vector3)
- Transform3D · basis +0 (Basis), origin +72 (Vector3)
- Projection · x +0 (Vector4), y +32 (Vector4), z +64 (Vector4), w +96 (Vector4)
- Color · r +0 (float), g +4 (float), b +8 (float), a +12 (float)
