# MeshDataTool

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MeshDataTool.xml)

Вспомогательный инструмент для доступа и редактирования данных [Mesh](type-Mesh.md).

MeshDataTool предоставляет доступ к отдельным вершинам в [Mesh](type-Mesh.md). Он позволяет пользователям читать и редактировать данные вершин сеток. Он также создает массив граней и ребер.
Чтобы использовать MeshDataTool, загрузите сетку с помощью `create_from_surface`. Когда вы закончите редактирование данных, зафиксируйте данные в сетке с помощью `commit_to_surface`.
Ниже приведен пример того, как можно использовать MeshDataTool.



```gdscript
var mesh = ArrayMesh.new()
mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, BoxMesh.new().get_mesh_arrays())
var mdt = MeshDataTool.new()
mdt.create_from_surface(mesh, 0)
for i in range(mdt.get_vertex_count()):
	var vertex = mdt.get_vertex(i)
	# В этом примере мы расширяем сетку на одну единицу, что приводит к разделению граней, поскольку она имеет плоское затенение.
	vertex += mdt.get_vertex_normal(i)
	# Сохраните изменения.
	mdt.set_vertex(i, vertex)
mesh.clear_surfaces()
mdt.commit_to_surface(mesh)
var mi = MeshInstance.new()
mi.mesh = mesh
add_child(mi)
```




```csharp
var mesh = new ArrayMesh();
mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, new BoxMesh().GetMeshArrays());
var mdt = new MeshDataTool();
mdt.CreateFromSurface(mesh, 0);
for (var i = 0; i < mdt.GetVertexCount(); i++)
{
	Vector3 vertex = mdt.GetVertex(i);
	// В этом примере мы расширяем сетку на одну единицу, что приводит к разделению граней, поскольку она имеет плоское затенение.
	vertex += mdt.GetVertexNormal(i);
	// Сохраните изменения.
	mdt.SetVertex(i, vertex);
}
mesh.ClearSurfaces();
mdt.CommitToSurface(mesh);
var mi = new MeshInstance();
mi.Mesh = mesh;
AddChild(mi);
```



См. также [ArrayMesh](type-ArrayMesh.md), [ImmediateMesh](type-ImmediateMesh.md) и [SurfaceTool](type-SurfaceTool.md) для создания процедурной геометрии.
**Примечание:** Godot использует по часовой стрелке [порядок намотки](https://learnopengl.com/Advanced-OpenGL/Face-culling) для передних граней примитивных режимов треугольников.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using the MeshDataTool](../manual/tutorials/3d/procedural_geometry/meshdatatool.html)

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[mesh_data_tool.cpp, строка 36](../source/scene/4198ccea029f3c.html#f0)

Очищает все текущие данные в MeshDataTool.

<a id="entry-0bff238f8fc3e4"></a>

### `commit_to_surface(mesh: ArrayMesh, compression_flags: int = 0) → int`

[mesh_data_tool.cpp, строка 196](../source/scene/4198ccea029f3c.html#f2)

Перечисление результата `Error`

Добавляет новую поверхность к указанному [Mesh](type-Mesh.md) с отредактированными данными.

<a id="entry-02e2cd00e1dc74"></a>

### `create_from_surface(mesh: ArrayMesh, surface: int) → int`

[mesh_data_tool.cpp, строка 44](../source/scene/4198ccea029f3c.html#f1)

Перечисление результата `Error`

Использует указанную поверхность заданной [Mesh](type-Mesh.md) для заполнения данных для MeshDataTool.
Требуется [Mesh](type-Mesh.md) с примитивным типом `Mesh.PRIMITIVE_TRIANGLES`.

<a id="entry-bea53e6373e70c"></a>

### `get_edge_count() → int`

[mesh_data_tool.cpp, строка 347](../source/scene/4198ccea029f3c.html#f5)

Модификаторы `const`

Возвращает количество ребер в этом [Mesh](type-Mesh.md)-е.

<a id="entry-83f965af4f8224"></a>

### `get_edge_faces(idx: int) → PackedInt32Array`

[mesh_data_tool.cpp, строка 470](../source/scene/4198ccea029f3c.html#f28)

Модификаторы `const`

Возвращает массив граней (Faces), касающихся заданного ребра.

<a id="entry-78cf58a7e32f62"></a>

### `get_edge_meta(idx: int) → Variant`

[mesh_data_tool.cpp, строка 475](../source/scene/4198ccea029f3c.html#f29)

Модификаторы `const`

Возвращает мета-информацию, назначенную данному ребру.

<a id="entry-4f9496e207804d"></a>

### `get_edge_vertex(idx: int, vertex: int) → int`

[mesh_data_tool.cpp, строка 464](../source/scene/4198ccea029f3c.html#f27)

Модификаторы `const`

Возвращает индекс указанной вершины `vertex`, соединённой с ребром с индексом `idx`.
`vertex` может быть только `0` или `1`, поскольку ребра состоят из двух вершин.

<a id="entry-62ff9d4887c505"></a>

### `get_face_count() → int`

[mesh_data_tool.cpp, строка 351](../source/scene/4198ccea029f3c.html#f6)

Модификаторы `const`

Возвращает количество граней в этом [Mesh](type-Mesh.md)-е.

<a id="entry-994cdfd40485b1"></a>

### `get_face_edge(idx: int, edge: int) → int`

[mesh_data_tool.cpp, строка 491](../source/scene/4198ccea029f3c.html#f32)

Модификаторы `const`

Возвращает ребро, связанное с гранью с индексом `idx`.
Аргумент `edge` должен иметь значение `0`, `1` или `2`, поскольку грань имеет только три ребра.

<a id="entry-9ece2e629d7ea7"></a>

### `get_face_meta(idx: int) → Variant`

[mesh_data_tool.cpp, строка 497](../source/scene/4198ccea029f3c.html#f33)

Модификаторы `const`

Возвращает метаданные, связанные с указанным лицом (Face).

<a id="entry-c24e17c50c1cb2"></a>

### `get_face_normal(idx: int) → Vector3`

[mesh_data_tool.cpp, строка 507](../source/scene/4198ccea029f3c.html#f35)

Модификаторы `const`

Вычисляет и возвращает нормаль заданной грани (Face).

<a id="entry-7e941ccc244642"></a>

### `get_face_vertex(idx: int, vertex: int) → int`

[mesh_data_tool.cpp, строка 485](../source/scene/4198ccea029f3c.html#f31)

Модификаторы `const`

Возвращает указанный индекс вершины заданной грани.
`vertex` должен быть либо `0`, `1`, либо `2`, поскольку грани содержат три вершины.



```gdscript
var index = mesh_data_tool.get_face_vertex(0, 1) # Получает индекс второй вершины первой грани.
var position = mesh_data_tool.get_vertex(index)
var normal = mesh_data_tool.get_vertex_normal(index)
```




```csharp
int index = meshDataTool.GetFaceVertex(0, 1); // Получает индекс второй вершины первой грани.
Vector3 position = meshDataTool.GetVertex(index);
Vector3 normal = meshDataTool.GetVertexNormal(index);
```

<a id="entry-3701044955c5db"></a>

### `get_format() → int`

[mesh_data_tool.cpp, строка 339](../source/scene/4198ccea029f3c.html#f3)

Модификаторы `const`

Возвращает формат [Mesh](type-Mesh.md) как комбинацию флагов `Mesh.ArrayFormat`. Например, сетка, содержащая как вершины, так и нормали, вернет формат `3`, поскольку `Mesh.ARRAY_FORMAT_VERTEX` — это `1`, а `Mesh.ARRAY_FORMAT_NORMAL` — это `2`.

<a id="entry-b79b68071ac5f1"></a>

### `get_material() → Material`

[mesh_data_tool.cpp, строка 516](../source/scene/4198ccea029f3c.html#f36)

Модификаторы `const`

Возвращает материал, назначенный [Mesh](type-Mesh.md).

<a id="entry-d95ce2121a27d1"></a>

### `get_vertex(idx: int) → Vector3`

[mesh_data_tool.cpp, строка 355](../source/scene/4198ccea029f3c.html#f7)

Модификаторы `const`

Возвращает положение заданной вершины.

<a id="entry-76d52e1174378a"></a>

### `get_vertex_bones(idx: int) → PackedInt32Array`

[mesh_data_tool.cpp, строка 420](../source/scene/4198ccea029f3c.html#f19)

Модификаторы `const`

Возвращает кости указанной вершины.

<a id="entry-2ab8ef7d7d77f1"></a>

### `get_vertex_color(idx: int) → Color`

[mesh_data_tool.cpp, строка 409](../source/scene/4198ccea029f3c.html#f17)

Модификаторы `const`

Возвращает цвет заданной вершины.

<a id="entry-79099fa7f33bdc"></a>

### `get_vertex_count() → int`

[mesh_data_tool.cpp, строка 343](../source/scene/4198ccea029f3c.html#f4)

Модификаторы `const`

Возвращает общее количество вершин в [Mesh](type-Mesh.md).

<a id="entry-810e467cf056fa"></a>

### `get_vertex_edges(idx: int) → PackedInt32Array`

[mesh_data_tool.cpp, строка 454](../source/scene/4198ccea029f3c.html#f25)

Модификаторы `const`

Возвращает массив ребер, имеющих общую вершину.

<a id="entry-6198a081e4868b"></a>

### `get_vertex_faces(idx: int) → PackedInt32Array`

[mesh_data_tool.cpp, строка 459](../source/scene/4198ccea029f3c.html#f26)

Модификаторы `const`

Возвращает массив граней (Faces), имеющих общую вершину.

<a id="entry-df532d9c8590dc"></a>

### `get_vertex_meta(idx: int) → Variant`

[mesh_data_tool.cpp, строка 444](../source/scene/4198ccea029f3c.html#f23)

Модификаторы `const`

Возвращает метаданные, связанные с заданной вершиной.

<a id="entry-5da390512b0040"></a>

### `get_vertex_normal(idx: int) → Vector3`

[mesh_data_tool.cpp, строка 365](../source/scene/4198ccea029f3c.html#f9)

Модификаторы `const`

Возвращает нормаль заданной вершины.

<a id="entry-dd5df24ce58c3e"></a>

### `get_vertex_tangent(idx: int) → Plane`

[mesh_data_tool.cpp, строка 376](../source/scene/4198ccea029f3c.html#f11)

Модификаторы `const`

Возвращает тангенс заданной вершины.

<a id="entry-88d45deabfc1ff"></a>

### `get_vertex_uv(idx: int) → Vector2`

[mesh_data_tool.cpp, строка 387](../source/scene/4198ccea029f3c.html#f13)

Модификаторы `const`

Возвращает UV заданной вершины.

<a id="entry-655a8c2c8a011e"></a>

### `get_vertex_uv2(idx: int) → Vector2`

[mesh_data_tool.cpp, строка 398](../source/scene/4198ccea029f3c.html#f15)

Модификаторы `const`

Возвращает UV2 заданной вершины.

<a id="entry-58f37bebb00765"></a>

### `get_vertex_weights(idx: int) → PackedFloat32Array`

[mesh_data_tool.cpp, строка 432](../source/scene/4198ccea029f3c.html#f21)

Модификаторы `const`

Возвращает вес костей заданной вершины.

<a id="entry-10fdd56838838c"></a>

### `set_edge_meta(idx: int, meta: Variant) → void`

[mesh_data_tool.cpp, строка 480](../source/scene/4198ccea029f3c.html#f30)

Устанавливает метаданные указанного ребра.

<a id="entry-5687d5162e5806"></a>

### `set_face_meta(idx: int, meta: Variant) → void`

[mesh_data_tool.cpp, строка 502](../source/scene/4198ccea029f3c.html#f34)

Устанавливает метаданные указанной грани (Faces).

<a id="entry-b28d84e7323ae5"></a>

### `set_material(material: Material) → void`

[mesh_data_tool.cpp, строка 520](../source/scene/4198ccea029f3c.html#f37)

Устанавливает материал, который будет использоваться для вновь созданной [Mesh](type-Mesh.md).

<a id="entry-9db4e7cfab7256"></a>

### `set_vertex(idx: int, vertex: Vector3) → void`

[mesh_data_tool.cpp, строка 360](../source/scene/4198ccea029f3c.html#f8)

Устанавливает положение заданной вершины.

<a id="entry-66f39c466485d9"></a>

### `set_vertex_bones(idx: int, bones: PackedInt32Array) → void`

[mesh_data_tool.cpp, строка 425](../source/scene/4198ccea029f3c.html#f20)

Устанавливает кости заданной вершины.

<a id="entry-103602b7d59824"></a>

### `set_vertex_color(idx: int, color: Color) → void`

[mesh_data_tool.cpp, строка 414](../source/scene/4198ccea029f3c.html#f18)

Устанавливает цвет заданной вершины.

<a id="entry-c6c07ca24c93a1"></a>

### `set_vertex_meta(idx: int, meta: Variant) → void`

[mesh_data_tool.cpp, строка 449](../source/scene/4198ccea029f3c.html#f24)

Устанавливает метаданные, связанные с заданной вершиной.

<a id="entry-24211e07145b74"></a>

### `set_vertex_normal(idx: int, normal: Vector3) → void`

[mesh_data_tool.cpp, строка 370](../source/scene/4198ccea029f3c.html#f10)

Устанавливает нормаль заданной вершины.

<a id="entry-bcfaa5959fd2fd"></a>

### `set_vertex_tangent(idx: int, tangent: Plane) → void`

[mesh_data_tool.cpp, строка 381](../source/scene/4198ccea029f3c.html#f12)

Задает касательную к заданной вершине.
**Примечание:** Хотя `tangent` является [Plane](type-Plane.md), он не представляет собой непосредственно касательную плоскость. Его `Plane.x`, `Plane.y` и `Plane.z` представляют собой касательный вектор, а `Plane.d` должен быть либо `-1`, либо `1`. См. также `Mesh.ARRAY_TANGENT`.

<a id="entry-12d151f5cb13e9"></a>

### `set_vertex_uv(idx: int, uv: Vector2) → void`

[mesh_data_tool.cpp, строка 392](../source/scene/4198ccea029f3c.html#f14)

Устанавливает UV заданной вершины.

<a id="entry-e42312df6837d5"></a>

### `set_vertex_uv2(idx: int, uv2: Vector2) → void`

[mesh_data_tool.cpp, строка 403](../source/scene/4198ccea029f3c.html#f16)

Устанавливает UV2 заданной вершины.

<a id="entry-bf3fe9032e50c3"></a>

### `set_vertex_weights(idx: int, weights: PackedFloat32Array) → void`

[mesh_data_tool.cpp, строка 437](../source/scene/4198ccea029f3c.html#f22)

Устанавливает вес костей заданной вершины.

## Реализация в исходниках

- [scene/resources/mesh_data_tool.compat.inc](../source/scene/911215d3bb6742.html)
- [scene/resources/mesh_data_tool.cpp](../source/scene/4198ccea029f3c.html)
