# GLTFSkeleton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFSkeleton.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-80d11ee5df13e0"></a>

### `get_bone_attachment(idx: int) → BoneAttachment3D`

[gltf_skeleton.cpp, строка 93](../source/modules/23461098c59c3b.html#f10)

Возвращает BoneAttachment3D по индексу в списке привязок скелета.

<a id="entry-71d8ced3992662"></a>

### `get_bone_attachment_count() → int`

[gltf_skeleton.cpp, строка 98](../source/modules/23461098c59c3b.html#f11)

Возвращает число объектов BoneAttachment3D, доступных через get_bone_attachment.

<a id="entry-49a0fddad4e804"></a>

### `get_godot_bone_node() → Dictionary`

[gltf_skeleton.cpp, строка 85](../source/modules/23461098c59c3b.html#f8)

Возвращает [Dictionary](type-Dictionary.md), который сопоставляет индексы костей скелета с индексами узлов glTF. Это свойство не используется во время импорта и устанавливается только во время экспорта. В файле glTF кость является узлом, поэтому Godot преобразует кости скелета в узлы glTF.

<a id="entry-0f5cc40e6c8333"></a>

### `get_godot_skeleton() → Skeleton3D`

[gltf_skeleton.cpp, строка 73](../source/modules/23461098c59c3b.html#f5)

Возвращает узел Skeleton3D, связанный с представлением скелета в документе glTF.

<a id="entry-fc83df0115de49"></a>

### `get_unique_names() → String[]`

[gltf_skeleton.cpp, строка 77](../source/modules/23461098c59c3b.html#f6)

Возвращает набор уникальных имён, используемых при построении скелета.

<a id="entry-93dc3d9c7fc209"></a>

### `set_godot_bone_node(godot_bone_node: Dictionary) → void`

[gltf_skeleton.cpp, строка 89](../source/modules/23461098c59c3b.html#f9)

Устанавливает [Dictionary](type-Dictionary.md), который сопоставляет индексы костей скелета с индексами узлов glTF. Это свойство не используется во время импорта и устанавливается только во время экспорта. В файле glTF кость является узлом, поэтому Godot преобразует кости скелета в узлы glTF.

<a id="entry-b593c671d6171e"></a>

### `set_unique_names(unique_names: String[]) → void`

[gltf_skeleton.cpp, строка 81](../source/modules/23461098c59c3b.html#f7)

Заменяет набор уникальных имён, используемых при построении скелета переданным значением.

## Свойства

<a id="entry-d1f13c4cdbce4a"></a>

### `joints`

Тип `PackedInt32Array` · Запись `set_joints` · Чтение `get_joints` · По умолчанию `PackedInt32Array()`

Индексы узлов glTF, включённых в рассчитанную структуру суставов.

<a id="entry-0f7ae133e01236"></a>

### `roots`

Тип `PackedInt32Array` · Запись `set_roots` · Чтение `get_roots` · По умолчанию `PackedInt32Array()`

Индексы корневых узлов полученных поддеревьев. При нескольких корнях они должны иметь общего родителя.

## Дополнительные методы в дампе Windows

<a id="entry-4148817246ba3c"></a>

### `get_joints() → PackedInt32Array`

[gltf_skeleton.cpp, строка 57](../source/modules/23461098c59c3b.html#f1)

Возвращает значение свойства `joints`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-39c63e511d7286"></a>

### `set_joints(joints: PackedInt32Array) → void`

[gltf_skeleton.cpp, строка 61](../source/modules/23461098c59c3b.html#f2)

Записывает значение свойства `joints`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22dd40a498faa6"></a>

### `get_roots() → PackedInt32Array`

[gltf_skeleton.cpp, строка 65](../source/modules/23461098c59c3b.html#f3)

Возвращает значение свойства `roots`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f8041538e44a3"></a>

### `set_roots(roots: PackedInt32Array) → void`

[gltf_skeleton.cpp, строка 69](../source/modules/23461098c59c3b.html#f4)

Записывает значение свойства `roots`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_skeleton.cpp](../source/modules/23461098c59c3b.html)
