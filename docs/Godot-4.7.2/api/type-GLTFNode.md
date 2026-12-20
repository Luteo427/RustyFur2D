# GLTFNode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFNode.xml)

Класс узла glTF.

Представляет узел glTF. Узлы glTF могут иметь имена, преобразования, дочерние элементы (другие узлы glTF) и более специализированные свойства (представленные их собственными классами).
Узлы glTF обычно существуют внутри [GLTFState](type-GLTFState.md), который представляет все данные файла glTF. Большинство свойств GLTFNode являются индексами других данных в файле glTF. Вы можете расширить узел glTF дополнительными свойствами, используя `get_additional_data` и `set_additional_data`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [glTF scene and node spec](https://github.com/KhronosGroup/glTF-Tutorials/blob/master/gltfTutorial/gltfTutorial_004_ScenesNodes.md")

## Методы

<a id="entry-a4b68a41ef63cc"></a>

### `append_child_index(child_index: int) → void`

[gltf_node.cpp, строка 182](../source/modules/ce08466cc053aa.html#f25)

Добавляет заданный индекс дочернего узла к массиву `children`.

<a id="entry-42a7e1515caa1e"></a>

### `get_additional_data(extension_name: StringName) → Variant`

[gltf_node.cpp, строка 202](../source/modules/ce08466cc053aa.html#f30)

Получает дополнительные произвольные данные в этом экземпляре [GLTFNode](type-GLTFNode.md). Это можно использовать для хранения данных о состоянии каждого узла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а возвращаемое значение может быть любым, которое вы задали. Если ничего не было задано, возвращаемое значение равно `null`.

<a id="entry-fae83e002b9216"></a>

### `get_scene_node_path(gltf_state: GLTFState, handle_skeletons: bool = true) → NodePath`

[gltf_node.cpp, строка 214](../source/modules/ce08466cc053aa.html#f33)

Возвращает [NodePath](type-NodePath.md), который будет у этого узла GLTF в дереве сцены Godot после импорта. Это полезно при импорте указателей модели объекта glTF с помощью [GLTFObjectModelProperty](type-GLTFObjectModelProperty.md) для обработки расширений, таких как `KHR_animation_pointer` или `KHR_interactivity`.
Если `handle_skeletons` равен `true`, пути к узлам скелетной кости glTF будут разрешены правильно. Например, путь, который будет `^"A/B/C/Bone1/Bone2/Bone3"`, если `false` станет `^"A/B/C/Skeleton3D:Bone3"`.

<a id="entry-200d0d9f98acfa"></a>

### `set_additional_data(extension_name: StringName, additional_data: Variant) → void`

[gltf_node.cpp, строка 210](../source/modules/ce08466cc053aa.html#f32)

Устанавливает дополнительные произвольные данные в этом экземпляре [GLTFNode](type-GLTFNode.md). Это можно использовать для хранения данных о состоянии каждого узла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Первым аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а вторым аргументом может быть все, что угодно.

## Свойства

<a id="entry-b28bc87bee0a48"></a>

### `camera`

Тип `int` · Запись `set_camera` · Чтение `get_camera` · По умолчанию `-1`

Если этот узел glTF является камерой, индекс [GLTFCamera](type-GLTFCamera.md) в [GLTFState](type-GLTFState.md), который описывает свойства камеры. Если `-1`, этот узел не является камерой.

<a id="entry-e19b2de9440e97"></a>

### `children`

Тип `PackedInt32Array` · Запись `set_children` · Чтение `get_children` · По умолчанию `PackedInt32Array()`

Индексы дочерних узлов в [GLTFState](type-GLTFState.md). Если у этого узла glTF нет дочерних узлов, это будет пустой массив.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `int` · Запись `set_height` · Чтение `get_height` · По умолчанию `-1`

Насколько глубоко в иерархии узлов находится этот узел. Корневой узел будет иметь высоту 0, его потомки будут иметь высоту 1 и т. д. Если -1, высота не была рассчитана.

<a id="entry-445fcc3895e900"></a>

### `light`

Тип `int` · Запись `set_light` · Чтение `get_light` · По умолчанию `-1`

Если этот узел glTF является источником света, индекс [GLTFLight](type-GLTFLight.md) в [GLTFState](type-GLTFState.md), который описывает свойства источника света. Если -1, этот узел не является источником света.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `int` · Запись `set_mesh` · Чтение `get_mesh` · По умолчанию `-1`

Если этот узел glTF является сеткой, индекс [GLTFMesh](type-GLTFMesh.md) в [GLTFState](type-GLTFState.md), который описывает свойства сетки. Если -1, этот узел не является сеткой.

<a id="entry-bdaa4a3f3b4530"></a>

### `original_name`

Тип `String` · Запись `set_original_name` · Чтение `get_original_name` · По умолчанию `""`

Первоначальное имя узла.

<a id="entry-84ff9f7da4c3f2"></a>

### `parent`

Тип `int` · Запись `set_parent` · Чтение `get_parent` · По умолчанию `-1`

Индекс родительского узла в [GLTFState](type-GLTFState.md). Если -1, этот узел является корневым узлом.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector3` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector3(0, 0, 0)`

Положение узла glTF относительно его родителя.

<a id="entry-60156d91126a74"></a>

### `rotation`

Тип `Quaternion` · Запись `set_rotation` · Чтение `get_rotation` · По умолчанию `Quaternion(0, 0, 0, 1)`

Вращение узла glTF относительно его родителя.

<a id="entry-7d84d7ce9fb83a"></a>

### `scale`

Тип `Vector3` · Запись `set_scale` · Чтение `get_scale` · По умолчанию `Vector3(1, 1, 1)`

Масштаб узла glTF относительно его родителя.

<a id="entry-695e8b618afa21"></a>

### `skeleton`

Тип `int` · Запись `set_skeleton` · Чтение `get_skeleton` · По умолчанию `-1`

Если этот узел glTF имеет скелет, индекс [GLTFSkeleton](type-GLTFSkeleton.md) в [GLTFState](type-GLTFState.md), который описывает свойства скелета. Если -1, этот узел не имеет скелета.

<a id="entry-93bf1c8652e587"></a>

### `skin`

Тип `int` · Запись `set_skin` · Чтение `get_skin` · По умолчанию `-1`

Если этот узел glTF имеет скин, индекс [GLTFSkin](type-GLTFSkin.md) в [GLTFState](type-GLTFState.md), который описывает свойства скина. Если -1, этот узел не имеет скина.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `get_visible` · По умолчанию `true`

Если `true`, узел GLTF виден. Если `false`, узел GLTF невидим. Это преобразуется в свойство `Node3D.visible` в сцене Godot и экспортируется в `KHR_node_visibility`, когда `false`.

<a id="entry-984a890f9e6aa4"></a>

### `xform`

Тип `Transform3D` · Запись `set_xform` · Чтение `get_xform` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Преобразование узла glTF относительно его родителя. Это свойство обычно не используется, поскольку предпочтительны свойства положения, вращения и масштаба.

## Дополнительные методы в дампе Windows

<a id="entry-a5b96c0d0033ae"></a>

### `get_original_name() → String`

[gltf_node.cpp, строка 87](../source/modules/ce08466cc053aa.html#f1)

Возвращает значение свойства `original_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a63b925d0610bd"></a>

### `set_original_name(original_name: String) → void`

[gltf_node.cpp, строка 90](../source/modules/ce08466cc053aa.html#f2)

Записывает значение свойства `original_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b140ff5b63e9c7"></a>

### `get_parent() → int`

[gltf_node.cpp, строка 94](../source/modules/ce08466cc053aa.html#f3)

Возвращает значение свойства `parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b5b3c770470cd"></a>

### `set_parent(parent: int) → void`

[gltf_node.cpp, строка 98](../source/modules/ce08466cc053aa.html#f4)

Записывает значение свойства `parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-993be80fe6c764"></a>

### `get_height() → int`

[gltf_node.cpp, строка 102](../source/modules/ce08466cc053aa.html#f5)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e0e7b2f4a498f"></a>

### `set_height(height: int) → void`

[gltf_node.cpp, строка 106](../source/modules/ce08466cc053aa.html#f6)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a9c51cc480dd5f"></a>

### `get_xform() → Transform3D`

[gltf_node.cpp, строка 110](../source/modules/ce08466cc053aa.html#f7)

Возвращает значение свойства `xform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5825b55eefcb91"></a>

### `set_xform(xform: Transform3D) → void`

[gltf_node.cpp, строка 114](../source/modules/ce08466cc053aa.html#f8)

Записывает значение свойства `xform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb742d74d0c727"></a>

### `get_mesh() → int`

[gltf_node.cpp, строка 118](../source/modules/ce08466cc053aa.html#f9)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12c91a18b8e947"></a>

### `set_mesh(mesh: int) → void`

[gltf_node.cpp, строка 122](../source/modules/ce08466cc053aa.html#f10)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-af2392e858ecc1"></a>

### `get_camera() → int`

[gltf_node.cpp, строка 126](../source/modules/ce08466cc053aa.html#f11)

Возвращает значение свойства `camera`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f12e08e4ddbdd1"></a>

### `set_camera(camera: int) → void`

[gltf_node.cpp, строка 130](../source/modules/ce08466cc053aa.html#f12)

Записывает значение свойства `camera`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d99d43d0b3d2d2"></a>

### `get_skin() → int`

[gltf_node.cpp, строка 134](../source/modules/ce08466cc053aa.html#f13)

Возвращает значение свойства `skin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43966aca323d56"></a>

### `set_skin(skin: int) → void`

[gltf_node.cpp, строка 138](../source/modules/ce08466cc053aa.html#f14)

Записывает значение свойства `skin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d5f4f86610b25"></a>

### `get_skeleton() → int`

[gltf_node.cpp, строка 142](../source/modules/ce08466cc053aa.html#f15)

Возвращает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34ae0a1cde8076"></a>

### `set_skeleton(skeleton: int) → void`

[gltf_node.cpp, строка 146](../source/modules/ce08466cc053aa.html#f16)

Записывает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1f26b27eb3e53"></a>

### `get_position() → Vector3`

[gltf_node.cpp, строка 150](../source/modules/ce08466cc053aa.html#f17)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f261043263cec6"></a>

### `set_position(position: Vector3) → void`

[gltf_node.cpp, строка 154](../source/modules/ce08466cc053aa.html#f18)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2aeb77b7697f20"></a>

### `get_rotation() → Quaternion`

[gltf_node.cpp, строка 158](../source/modules/ce08466cc053aa.html#f19)

Возвращает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0bb4ff1b843381"></a>

### `set_rotation(rotation: Quaternion) → void`

[gltf_node.cpp, строка 162](../source/modules/ce08466cc053aa.html#f20)

Записывает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2fe970515d08f4"></a>

### `get_scale() → Vector3`

[gltf_node.cpp, строка 166](../source/modules/ce08466cc053aa.html#f21)

Возвращает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a135bd3bd1b1a9"></a>

### `set_scale(scale: Vector3) → void`

[gltf_node.cpp, строка 170](../source/modules/ce08466cc053aa.html#f22)

Записывает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-14bf90f659957d"></a>

### `get_children() → PackedInt32Array`

[gltf_node.cpp, строка 174](../source/modules/ce08466cc053aa.html#f23)

Возвращает значение свойства `children`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eba61978c3f44a"></a>

### `set_children(children: PackedInt32Array) → void`

[gltf_node.cpp, строка 178](../source/modules/ce08466cc053aa.html#f24)

Записывает значение свойства `children`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3e997224f62f7"></a>

### `get_light() → int`

[gltf_node.cpp, строка 186](../source/modules/ce08466cc053aa.html#f26)

Возвращает значение свойства `light`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f8d00452b974cf"></a>

### `set_light(light: int) → void`

[gltf_node.cpp, строка 190](../source/modules/ce08466cc053aa.html#f27)

Записывает значение свойства `light`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-653e62ac665b5a"></a>

### `get_visible() → bool`

[gltf_node.cpp, строка 194](../source/modules/ce08466cc053aa.html#f28)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a5982e8e3c6cfd"></a>

### `set_visible(visible: bool) → void`

[gltf_node.cpp, строка 198](../source/modules/ce08466cc053aa.html#f29)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_node.cpp](../source/modules/ce08466cc053aa.html)
