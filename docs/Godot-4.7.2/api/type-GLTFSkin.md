# GLTFSkin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFSkin.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-da33dcc4a398da"></a>

### `get_inverse_binds() → Transform3D[]`

[gltf_skin.cpp, строка 89](../source/modules/dc936d2e79c01a.html#f5)

Возвращает массив обратных преобразований привязки.

<a id="entry-0d2ddb2a6b0b18"></a>

### `get_joint_i_to_bone_i() → Dictionary`

[gltf_skin.cpp, строка 129](../source/modules/dc936d2e79c01a.html#f15)

Возвращает соответствие между индексами суставов glTF и индексами костей Godot.

<a id="entry-cfde5e3e8a2296"></a>

### `get_joint_i_to_name() → Dictionary`

[gltf_skin.cpp, строка 137](../source/modules/dc936d2e79c01a.html#f17)

Возвращает соответствие между индексами суставов и именами костей.

<a id="entry-6a46ff195b56fa"></a>

### `set_inverse_binds(inverse_binds: Transform3D[]) → void`

[gltf_skin.cpp, строка 93](../source/modules/dc936d2e79c01a.html#f6)

Заменяет массив обратных преобразований привязки переданным значением.

<a id="entry-4556b023ec78a7"></a>

### `set_joint_i_to_bone_i(joint_i_to_bone_i: Dictionary) → void`

[gltf_skin.cpp, строка 133](../source/modules/dc936d2e79c01a.html#f16)

Заменяет соответствие между индексами суставов glTF и индексами костей Godot переданным значением.

<a id="entry-9c475ffce9d128"></a>

### `set_joint_i_to_name(joint_i_to_name: Dictionary) → void`

[gltf_skin.cpp, строка 147](../source/modules/dc936d2e79c01a.html#f18)

Заменяет соответствие между индексами суставов и именами костей переданным значением.

## Свойства

<a id="entry-d654cdc79b3cf6"></a>

### `godot_skin`

Тип `Skin` · Запись `set_godot_skin` · Чтение `get_godot_skin`

Ресурс Skin, сопоставляющий обратные преобразования привязки с костями сгенерированного скелета.

<a id="entry-d1f13c4cdbce4a"></a>

### `joints`

Тип `PackedInt32Array` · Запись `set_joints` · Чтение `get_joints` · По умолчанию `PackedInt32Array()`

Индексы узлов glTF, включённых в рассчитанную структуру суставов.

<a id="entry-98971c83729554"></a>

### `joints_original`

Тип `PackedInt32Array` · Запись `set_joints_original` · Чтение `get_joints_original` · По умолчанию `PackedInt32Array()`

Исходная последовательность индексов суставов в skin glTF. Её порядок используется при сопоставлении с костями.

<a id="entry-369718b45acc73"></a>

### `non_joints`

Тип `PackedInt32Array` · Запись `set_non_joints` · Чтение `get_non_joints` · По умолчанию `PackedInt32Array()`

Индексы промежуточных узлов между суставами, которые не объявлены суставами ни одной оболочки.

<a id="entry-0f7ae133e01236"></a>

### `roots`

Тип `PackedInt32Array` · Запись `set_roots` · Чтение `get_roots` · По умолчанию `PackedInt32Array()`

Индексы корневых узлов полученных поддеревьев. При нескольких корнях они должны иметь общего родителя.

<a id="entry-695e8b618afa21"></a>

### `skeleton`

Тип `int` · Запись `set_skeleton` · Чтение `get_skeleton` · По умолчанию `-1`

Индекс GLTFSkeleton, назначенного этой оболочке после построения скелетов.

<a id="entry-4162e452240008"></a>

### `skin_root`

Тип `int` · Запись `set_skin_root` · Чтение `get_skin_root` · По умолчанию `-1`

Индекс исходного узла, указанного полем skeleton объекта skin в glTF. Значение −1 означает корень сцены.

## Дополнительные методы в дампе Windows

<a id="entry-b35b4e4d7fe90a"></a>

### `get_skin_root() → int`

[gltf_skin.cpp, строка 73](../source/modules/dc936d2e79c01a.html#f1)

Возвращает значение свойства `skin_root`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b23c7993cfc4a"></a>

### `set_skin_root(skin_root: int) → void`

[gltf_skin.cpp, строка 77](../source/modules/dc936d2e79c01a.html#f2)

Записывает значение свойства `skin_root`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a2b8b323e2344c"></a>

### `get_joints_original() → PackedInt32Array`

[gltf_skin.cpp, строка 81](../source/modules/dc936d2e79c01a.html#f3)

Возвращает значение свойства `joints_original`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d921f992cc2754"></a>

### `set_joints_original(joints_original: PackedInt32Array) → void`

[gltf_skin.cpp, строка 85](../source/modules/dc936d2e79c01a.html#f4)

Записывает значение свойства `joints_original`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4148817246ba3c"></a>

### `get_joints() → PackedInt32Array`

[gltf_skin.cpp, строка 97](../source/modules/dc936d2e79c01a.html#f7)

Возвращает значение свойства `joints`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-39c63e511d7286"></a>

### `set_joints(joints: PackedInt32Array) → void`

[gltf_skin.cpp, строка 101](../source/modules/dc936d2e79c01a.html#f8)

Записывает значение свойства `joints`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c1ea0e6330404f"></a>

### `get_non_joints() → PackedInt32Array`

[gltf_skin.cpp, строка 105](../source/modules/dc936d2e79c01a.html#f9)

Возвращает значение свойства `non_joints`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-51b9e717b0df25"></a>

### `set_non_joints(non_joints: PackedInt32Array) → void`

[gltf_skin.cpp, строка 109](../source/modules/dc936d2e79c01a.html#f10)

Записывает значение свойства `non_joints`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22dd40a498faa6"></a>

### `get_roots() → PackedInt32Array`

[gltf_skin.cpp, строка 113](../source/modules/dc936d2e79c01a.html#f11)

Возвращает значение свойства `roots`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f8041538e44a3"></a>

### `set_roots(roots: PackedInt32Array) → void`

[gltf_skin.cpp, строка 117](../source/modules/dc936d2e79c01a.html#f12)

Записывает значение свойства `roots`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d5f4f86610b25"></a>

### `get_skeleton() → int`

[gltf_skin.cpp, строка 121](../source/modules/dc936d2e79c01a.html#f13)

Возвращает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34ae0a1cde8076"></a>

### `set_skeleton(skeleton: int) → void`

[gltf_skin.cpp, строка 125](../source/modules/dc936d2e79c01a.html#f14)

Записывает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c5b625394173f"></a>

### `get_godot_skin() → Skin`

[gltf_skin.cpp, строка 154](../source/modules/dc936d2e79c01a.html#f19)

Возвращает значение свойства `godot_skin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b47705d84cb1d0"></a>

### `set_godot_skin(godot_skin: Skin) → void`

[gltf_skin.cpp, строка 158](../source/modules/dc936d2e79c01a.html#f20)

Записывает значение свойства `godot_skin`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_skin.cpp](../source/modules/dc936d2e79c01a.html)
