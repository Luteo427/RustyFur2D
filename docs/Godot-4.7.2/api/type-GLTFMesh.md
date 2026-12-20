# GLTFMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFMesh.xml)

GLTFMesh представляет собой сетку glTF.

GLTFMesh обрабатывает данные 3D-сетки, импортированные из файлов glTF. Он включает свойства для каналов смешивания, весов смешивания, материалов экземпляров и самой сетки.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-42a7e1515caa1e"></a>

### `get_additional_data(extension_name: StringName) → Variant`

[gltf_mesh.cpp, строка 86](../source/modules/c4d7e02e3c0e6c.html#f9)

Получает дополнительные произвольные данные в этом экземпляре [GLTFMesh](type-GLTFMesh.md). Это можно использовать для хранения данных о состоянии по узлам в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а возвращаемое значение может быть любым, которое вы задали. Если ничего не было задано, возвращаемое значение равно `null`.

<a id="entry-200d0d9f98acfa"></a>

### `set_additional_data(extension_name: StringName, additional_data: Variant) → void`

[gltf_mesh.cpp, строка 90](../source/modules/c4d7e02e3c0e6c.html#f10)

Устанавливает дополнительные произвольные данные в этом экземпляре [GLTFMesh](type-GLTFMesh.md). Это можно использовать для хранения данных о состоянии каждого узла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Первым аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а вторым аргументом может быть все, что угодно.

## Свойства

<a id="entry-0e6f45186be718"></a>

### `blend_weights`

Тип `PackedFloat32Array` · Запись `set_blend_weights` · Чтение `get_blend_weights` · По умолчанию `PackedFloat32Array()`

Массив чисел с плавающей точкой, представляющий веса смешивания сетки.

<a id="entry-daf1ca4de57f54"></a>

### `instance_materials`

Тип `Material[]` · Запись `set_instance_materials` · Чтение `get_instance_materials` · По умолчанию `[]`

Массив объектов Material, представляющих материалы, используемые в сетке.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `ImporterMesh` · Запись `set_mesh` · Чтение `get_mesh`

Объект [ImporterMesh](type-ImporterMesh.md), представляющий саму сетку.

<a id="entry-bdaa4a3f3b4530"></a>

### `original_name`

Тип `String` · Запись `set_original_name` · Чтение `get_original_name` · По умолчанию `""`

Оригинальное название сетки.

## Дополнительные методы в дампе Windows

<a id="entry-a5b96c0d0033ae"></a>

### `get_original_name() → String`

[gltf_mesh.cpp, строка 54](../source/modules/c4d7e02e3c0e6c.html#f1)

Возвращает значение свойства `original_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a63b925d0610bd"></a>

### `set_original_name(original_name: String) → void`

[gltf_mesh.cpp, строка 58](../source/modules/c4d7e02e3c0e6c.html#f2)

Записывает значение свойства `original_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00cd3f95900a9d"></a>

### `get_mesh() → ImporterMesh`

[gltf_mesh.cpp, строка 62](../source/modules/c4d7e02e3c0e6c.html#f3)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e05a7d4fcda89"></a>

### `set_mesh(mesh: ImporterMesh) → void`

[gltf_mesh.cpp, строка 66](../source/modules/c4d7e02e3c0e6c.html#f4)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ddf9dd8fa017be"></a>

### `get_blend_weights() → PackedFloat32Array`

[gltf_mesh.cpp, строка 78](../source/modules/c4d7e02e3c0e6c.html#f7)

Возвращает значение свойства `blend_weights`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97485bf3b27b22"></a>

### `set_blend_weights(blend_weights: PackedFloat32Array) → void`

[gltf_mesh.cpp, строка 82](../source/modules/c4d7e02e3c0e6c.html#f8)

Записывает значение свойства `blend_weights`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-91e47e758a4a09"></a>

### `get_instance_materials() → typedarray::Material`

[gltf_mesh.cpp, строка 70](../source/modules/c4d7e02e3c0e6c.html#f5)

Возвращает значение свойства `instance_materials`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe2a349fb6a80b"></a>

### `set_instance_materials(instance_materials: typedarray::Material) → void`

[gltf_mesh.cpp, строка 74](../source/modules/c4d7e02e3c0e6c.html#f6)

Записывает значение свойства `instance_materials`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_mesh.cpp](../source/modules/c4d7e02e3c0e6c.html)
