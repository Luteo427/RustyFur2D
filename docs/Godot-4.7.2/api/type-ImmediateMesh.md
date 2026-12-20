# ImmediateMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImmediateMesh.xml)

Сетка оптимизирована для создания геометрии вручную.

Тип сетки, оптимизированный для создания геометрии вручную, аналогичный непосредственному режиму OpenGL 1.x.
Вот пример того, как сгенерировать треугольную грань:



```gdscript
var mesh = ImmediateMesh.new()
mesh.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
mesh.surface_add_vertex(Vector3.LEFT)
mesh.surface_add_vertex(Vector3.FORWARD)
mesh.surface_add_vertex(Vector3.ZERO)
mesh.surface_end()
```




```csharp
var mesh = new ImmediateMesh();
mesh.SurfaceBegin(Mesh.PrimitiveType.Triangles);
mesh.SurfaceAddVertex(Vector3.Left);
mesh.SurfaceAddVertex(Vector3.Forward);
mesh.SurfaceAddVertex(Vector3.Zero);
mesh.SurfaceEnd();
```



**Примечание:** Генерация сложной геометрии с помощью [ImmediateMesh](type-ImmediateMesh.md) крайне неэффективна. Вместо этого она предназначена для генерации простой геометрии, которая часто меняется.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using ImmediateMesh](../manual/tutorials/3d/procedural_geometry/immediatemesh.html)

## Методы

<a id="entry-7703b949fed892"></a>

### `clear_surfaces() → void`

[immediate_mesh.cpp, строка 324](../source/scene/a36a9433f02d69.html#f9)

Очистить все поверхности.

<a id="entry-a7548de163c26a"></a>

### `surface_add_vertex(vertex: Vector3) → void`

[immediate_mesh.cpp, строка 104](../source/scene/a36a9433f02d69.html#f6)

Добавьте 3D-вершину, используя текущие атрибуты, установленные ранее.

<a id="entry-38351cd4157005"></a>

### `surface_add_vertex_2d(vertex: Vector2) → void`

[immediate_mesh.cpp, строка 126](../source/scene/a36a9433f02d69.html#f7)

Добавьте 2D-вершину, используя текущие атрибуты, установленные ранее.

<a id="entry-41ce6cbbcb2e49"></a>

### `surface_begin(primitive: int, material: Material = null) → void`

[immediate_mesh.cpp, строка 36](../source/scene/a36a9433f02d69.html#f0)

Аргумент `primitive` · Перечисление `Mesh.PrimitiveType`

Начните новую поверхность.

<a id="entry-ddd6f35fdf8d00"></a>

### `surface_end() → void`

[immediate_mesh.cpp, строка 151](../source/scene/a36a9433f02d69.html#f8)

Завершить и зафиксировать текущую поверхность. Обратите внимание, что создаваемая поверхность не будет видна, пока не будет вызвана эта функция.

<a id="entry-d101f313553ee8"></a>

### `surface_set_color(color: Color) → void`

[immediate_mesh.cpp, строка 42](../source/scene/a36a9433f02d69.html#f1)

Установите атрибут цвета, который будет добавлен вместе со следующей вершиной.

<a id="entry-b7819643b61e91"></a>

### `surface_set_normal(normal: Vector3) → void`

[immediate_mesh.cpp, строка 55](../source/scene/a36a9433f02d69.html#f2)

Установите атрибут нормали, который будет добавлен вместе со следующей вершиной.

<a id="entry-b956c12ebfef90"></a>

### `surface_set_tangent(tangent: Plane) → void`

[immediate_mesh.cpp, строка 68](../source/scene/a36a9433f02d69.html#f3)

Установите атрибут касательной, который будет добавлен к следующей вершине.
**Примечание:** Хотя `tangent` является [Plane](type-Plane.md), он не представляет собой непосредственно касательную плоскость. Его `Plane.x`, `Plane.y` и `Plane.z` представляют собой касательный вектор, а `Plane.d` должен быть либо `-1`, либо `1`. См. также `Mesh.ARRAY_TANGENT`.

<a id="entry-cf5c95e9b6dea9"></a>

### `surface_set_uv(uv: Vector2) → void`

[immediate_mesh.cpp, строка 80](../source/scene/a36a9433f02d69.html#f4)

Установите атрибут UV, который будет добавлен вместе со следующей вершиной.

<a id="entry-7024b98c796ec9"></a>

### `surface_set_uv2(uv2: Vector2) → void`

[immediate_mesh.cpp, строка 92](../source/scene/a36a9433f02d69.html#f5)

Установите атрибут UV2, который будет добавляться вместе со следующей вершиной.

## Реализация в исходниках

- [scene/resources/immediate_mesh.cpp](../source/scene/a36a9433f02d69.html)
