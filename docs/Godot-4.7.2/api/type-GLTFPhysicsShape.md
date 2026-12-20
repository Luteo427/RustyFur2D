# GLTFPhysicsShape

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFPhysicsShape.xml)

Представляет собой физическую форму glTF.

Представляет физическую форму, определенную расширениями glTF `OMI_physics_shape` или `OMI_collider`. Этот класс является посредником между данными glTF и узлами Godot, и он абстрагирован таким образом, что позволяет добавлять поддержку различных расширений физики glTF в будущем.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [OMI_physics_shape glTF extension](https://github.com/omigroup/gltf-extensions/tree/main/extensions/2.0/OMI_physics_shape)
- [OMI_collider glTF extension](https://github.com/omigroup/gltf-extensions/tree/main/extensions/2.0/Archived/OMI_collider)

## Методы

<a id="entry-d79cfffec1e52f"></a>

### `from_dictionary(dictionary: Dictionary) → GLTFPhysicsShape`

[gltf_physics_shape.cpp, строка 269](../source/modules/c46fca848b520f.html#f20)

Модификаторы `static`

Создает новый экземпляр GLTFPhysicsShape путем анализа указанного [Dictionary](type-Dictionary.md).

<a id="entry-35e4edfc5cc7a8"></a>

### `from_node(shape_node: CollisionShape3D) → GLTFPhysicsShape`

[gltf_physics_shape.cpp, строка 162](../source/modules/c46fca848b520f.html#f16)

Модификаторы `static`

Создает новый экземпляр GLTFPhysicsShape из заданного узла Godot [CollisionShape3D](type-CollisionShape3D.md).

<a id="entry-d9e6e4db48de48"></a>

### `from_resource(shape_resource: Shape3D) → GLTFPhysicsShape`

[gltf_physics_shape.cpp, строка 183](../source/modules/c46fca848b520f.html#f18)

Модификаторы `static`

Создает новый экземпляр GLTFPhysicsShape из заданного ресурса Godot [Shape3D](type-Shape3D.md).

<a id="entry-30c1e57bae9857"></a>

### `to_dictionary() → Dictionary`

[gltf_physics_shape.cpp, строка 313](../source/modules/c46fca848b520f.html#f21)

Модификаторы `const`

Сериализует этот экземпляр GLTFPhysicsShape в [Dictionary](type-Dictionary.md) в формате, определенном `OMI_physics_shape`.

<a id="entry-2033e3e5db73d8"></a>

### `to_node(cache_shapes: bool = false) → CollisionShape3D`

[gltf_physics_shape.cpp, строка 176](../source/modules/c46fca848b520f.html#f17)

Преобразует этот экземпляр GLTFPhysicsShape в узел Godot [CollisionShape3D](type-CollisionShape3D.md).

<a id="entry-e6c3ee4ebe993c"></a>

### `to_resource(cache_shapes: bool = false) → Shape3D`

[gltf_physics_shape.cpp, строка 230](../source/modules/c46fca848b520f.html#f19)

Преобразует этот экземпляр GLTFPhysicsShape в ресурс Godot [Shape3D](type-Shape3D.md).

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `2.0`

Высота формы в метрах. Используется только в том случае, если тип формы — `"capsule"` или `"cylinder"`. Это значение не должно быть отрицательным, а для `"capsule"` оно должно быть как минимум в два раза больше радиуса.

<a id="entry-0fade66e178164"></a>

### `importer_mesh`

Тип `ImporterMesh` · Запись `set_importer_mesh` · Чтение `get_importer_mesh`

Ресурс [ImporterMesh](type-ImporterMesh.md) формы. Используется только когда тип формы — `"hull"` (выпуклая оболочка) или `"trimesh"` (вогнутая тримеш).

<a id="entry-d412eabc73b683"></a>

### `is_trigger`

Тип `bool` · Запись `set_is_trigger` · Чтение `get_is_trigger` · По умолчанию `false`

Если `true`, это указывает, что эта форма является триггером. Для Godot это означает, что форма должна быть дочерним элементом узла [Area3D](type-Area3D.md).
Это единственная переменная, не используемая в методе `to_node`, она предназначена для использования вместе с ним при принятии решения о том, куда добавить сгенерированный узел в качестве дочернего элемента.

<a id="entry-4fe253ba7d4e2f"></a>

### `mesh_index`

Тип `int` · Запись `set_mesh_index` · Чтение `get_mesh_index` · По умолчанию `-1`

Индекс сетки формы в файле glTF. Используется только когда тип формы — `"hull"` (выпуклая оболочка) или `"trimesh"` (вогнутая тримеш).

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус формы в метрах. Используется только в том случае, если тип формы — `"capsule"`, `"cylinder"` или `"sphere"`. Это значение не должно быть отрицательным.

<a id="entry-99c28e7cd05196"></a>

### `shape_type`

Тип `String` · Запись `set_shape_type` · Чтение `get_shape_type` · По умолчанию `""`

Тип фигуры, которую представляет эта фигура. Допустимые значения: `"box"`, `"capsule"`, `"cylinder"`, `"sphere"`, `"hull"` и `"trimesh"`.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(1, 1, 1)`

Размер фигуры в метрах. Используется только когда тип фигуры — `"box"`, и представляет `"diameter"` коробки. Это значение не должно быть отрицательным.

## Дополнительные методы в дампе Windows

<a id="entry-86eee1b5cf4f32"></a>

### `get_shape_type() → String`

[gltf_physics_shape.cpp, строка 78](../source/modules/c46fca848b520f.html#f1)

Возвращает значение свойства `shape_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bde3820838bfc9"></a>

### `set_shape_type(shape_type: String) → void`

[gltf_physics_shape.cpp, строка 82](../source/modules/c46fca848b520f.html#f2)

Записывает значение свойства `shape_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[gltf_physics_shape.cpp, строка 86](../source/modules/c46fca848b520f.html#f3)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[gltf_physics_shape.cpp, строка 90](../source/modules/c46fca848b520f.html#f4)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[gltf_physics_shape.cpp, строка 94](../source/modules/c46fca848b520f.html#f5)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[gltf_physics_shape.cpp, строка 98](../source/modules/c46fca848b520f.html#f6)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[gltf_physics_shape.cpp, строка 102](../source/modules/c46fca848b520f.html#f7)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[gltf_physics_shape.cpp, строка 106](../source/modules/c46fca848b520f.html#f8)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc0775a6722b67"></a>

### `get_is_trigger() → bool`

[gltf_physics_shape.cpp, строка 110](../source/modules/c46fca848b520f.html#f9)

Возвращает значение свойства `is_trigger`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4efe897de87d4"></a>

### `set_is_trigger(is_trigger: bool) → void`

[gltf_physics_shape.cpp, строка 114](../source/modules/c46fca848b520f.html#f10)

Записывает значение свойства `is_trigger`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1845437e294ad6"></a>

### `get_mesh_index() → int`

[gltf_physics_shape.cpp, строка 118](../source/modules/c46fca848b520f.html#f11)

Возвращает значение свойства `mesh_index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1174fd3bbc904"></a>

### `set_mesh_index(mesh_index: int) → void`

[gltf_physics_shape.cpp, строка 122](../source/modules/c46fca848b520f.html#f12)

Записывает значение свойства `mesh_index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-05d31319b1de18"></a>

### `get_importer_mesh() → ImporterMesh`

[gltf_physics_shape.cpp, строка 126](../source/modules/c46fca848b520f.html#f13)

Возвращает значение свойства `importer_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0dcb52d24f787e"></a>

### `set_importer_mesh(importer_mesh: ImporterMesh) → void`

[gltf_physics_shape.cpp, строка 130](../source/modules/c46fca848b520f.html#f14)

Записывает значение свойства `importer_mesh`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/extensions/physics/gltf_physics_shape.cpp](../source/modules/c46fca848b520f.html)
