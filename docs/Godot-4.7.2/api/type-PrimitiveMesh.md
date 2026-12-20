# PrimitiveMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PrimitiveMesh.xml)

Базовый класс для всех примитивных сеток. Обрабатывает и применяет [Material](type-Material.md) к примитивной сетке.

Базовый класс для всех примитивных сеток. Обрабатывает и применяет [Material](type-Material.md) к примитивной сетке. Примеры включают [BoxMesh](type-BoxMesh.md), [CapsuleMesh](type-CapsuleMesh.md), [CylinderMesh](type-CylinderMesh.md), [PlaneMesh](type-PlaneMesh.md), [PrismMesh](type-PrismMesh.md) и [SphereMesh](type-SphereMesh.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4814fcc7f65525"></a>

### `_create_mesh_array() → Array`

[primitive_meshes.h, строка 75](../source/scene/a5e41baf8134e3.html#f0)

Модификаторы `virtual const`

Переопределите этот метод, чтобы настроить, как должна генерироваться эта примитивная сетка. Должен возвращать [Array](type-Array.md), где каждый элемент — это другой массив значений, требуемых для сетки (см. константы `Mesh.ArrayType`).

<a id="entry-f9b0d5eb0139e1"></a>

### `get_mesh_arrays() → Array`

[primitive_meshes.cpp, строка 287](../source/scene/aec27ee2e9fa85.html#f20)

Модификаторы `const`

Возвращает массивы сеток, используемые для создания поверхности этой примитивной сетки.
**Пример:** Передайте результат в `ArrayMesh.add_surface_from_arrays`, чтобы создать новую поверхность:



```gdscript
var c = CylinderMesh.new()
var arr_mesh = ArrayMesh.new()
arr_mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, c.get_mesh_arrays())
```




```csharp
var c = new CylinderMesh();
var arrMesh = new ArrayMesh();
arrMesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, c.GetMeshArrays());
```

<a id="entry-83cbe3d0db8ce7"></a>

### `request_update() → void`

[primitive_meshes.cpp, строка 139](../source/scene/aec27ee2e9fa85.html#f1)

Запросите обновление этой примитивной сетки на основе ее свойств.

## Свойства

<a id="entry-e88cbaad0aac6d"></a>

### `add_uv2`

Тип `bool` · Запись `set_add_uv2` · Чтение `get_add_uv2` · По умолчанию `false`

Если установлено, генерирует UV2 UV-координаты, применяя заполнение с помощью настройки `uv2_padding`. UV2 необходим для светового отображения.

<a id="entry-56ac30eb97fecc"></a>

### `custom_aabb`

Тип `AABB` · Запись `set_custom_aabb` · Чтение `get_custom_aabb` · По умолчанию `AABB(0, 0, 0, 0, 0, 0)`

Переопределяет [AABB](type-AABB.md) на определенный пользователем для использования с отсечением по усеченной пирамиде. Особенно полезно для избежания неожиданного отсечения при использовании шейдера для смещения вершин.

<a id="entry-189fa8609b59f3"></a>

### `flip_faces`

Тип `bool` · Запись `set_flip_faces` · Чтение `get_flip_faces` · По умолчанию `false`

Если `true`, порядок вершин в каждом треугольнике меняется на обратный, в результате чего рисуется задняя сторона сетки. 
Это дает тот же результат, что и использование `BaseMaterial3D.CULL_FRONT` в `BaseMaterial3D.cull_mode`.

<a id="entry-2949a6d0da147b"></a>

### `material`

Тип `Material` · Запись `set_material` · Чтение `get_material`

Текущий [Material](type-Material.md) примитивной сетки.

<a id="entry-f535daa452f322"></a>

### `uv2_padding`

Тип `float` · Запись `set_uv2_padding` · Чтение `get_uv2_padding` · По умолчанию `2.0`

Если задан `add_uv2`, задает отступ в пикселях, применяемый вдоль швов сетки. Более низкие значения отступа позволяют лучше использовать текстуру карты освещения (что приводит к более высокой плотности текселей), но могут привести к видимому кровотечению карты освещения вдоль краев.
Если размер текстуры карты освещения не может быть определен при генерации сетки, UV2 рассчитывается с учетом размера текстуры 1024x1024.

## Дополнительные методы в дампе Windows

<a id="entry-b8b5cf9b53851f"></a>

### `set_material(material: Material) → void`

[primitive_meshes.cpp, строка 270](../source/scene/aec27ee2e9fa85.html#f18)

Записывает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e34fd8c08bb4b5"></a>

### `get_material() → Material`

[primitive_meshes.cpp, строка 283](../source/scene/aec27ee2e9fa85.html#f19)

Возвращает значение свойства `material`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef423189f62256"></a>

### `set_custom_aabb(aabb: AABB) → void`

[primitive_meshes.cpp, строка 291](../source/scene/aec27ee2e9fa85.html#f21)

Записывает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2e88bed7026882"></a>

### `get_custom_aabb() → AABB`

[primitive_meshes.cpp, строка 300](../source/scene/aec27ee2e9fa85.html#f22)

Возвращает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d2ccc96bd05c4"></a>

### `set_flip_faces(flip_faces: bool) → void`

[primitive_meshes.cpp, строка 304](../source/scene/aec27ee2e9fa85.html#f23)

Записывает значение свойства `flip_faces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-860602aae8dea5"></a>

### `get_flip_faces() → bool`

[primitive_meshes.cpp, строка 312](../source/scene/aec27ee2e9fa85.html#f24)

Возвращает значение свойства `flip_faces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1274c9f92b57eb"></a>

### `set_add_uv2(add_uv2: bool) → void`

[primitive_meshes.cpp, строка 316](../source/scene/aec27ee2e9fa85.html#f25)

Записывает значение свойства `add_uv2`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a28435e5ca4b1"></a>

### `get_add_uv2() → bool`

[primitive_meshes.h, строка 113](../source/scene/a5e41baf8134e3.html#f2)

Возвращает значение свойства `add_uv2`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-39fe63f666147e"></a>

### `set_uv2_padding(uv2_padding: float) → void`

[primitive_meshes.cpp, строка 325](../source/scene/aec27ee2e9fa85.html#f26)

Записывает значение свойства `uv2_padding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5001f7f9da43da"></a>

### `get_uv2_padding() → float`

[primitive_meshes.h, строка 116](../source/scene/a5e41baf8134e3.html#f3)

Возвращает значение свойства `uv2_padding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
- [scene/resources/3d/primitive_meshes.h](../source/scene/a5e41baf8134e3.html)
