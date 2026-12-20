# GLTFBufferView

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFBufferView.xml)

Представляет - представление буфера glTF.

GLTFBufferView — это структура данных, представляющая glTF `bufferView`, которая будет найдена в массиве `"bufferViews"`. Буфер — это блок двоичных данных. Представление буфера — это срез буфера, который можно использовать для идентификации и извлечения данных из буфера.
Для большинства пользовательских применений буферов требуется использовать только `buffer`, `byte_length` и `byte_offset`. Свойства `byte_stride` и `indexes` предназначены для более сложных случаев использования, таких как данные сетки с чередованием, закодированные для GPU.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Buffers, BufferViews, and Accessors in Khronos glTF specification](https://github.com/KhronosGroup/glTF-Tutorials/blob/master/gltfTutorial/gltfTutorial_005_BuffersBufferViewsAccessors.md)
- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-ebc1673b0d34d2"></a>

### `from_dictionary(dictionary: Dictionary) → GLTFBufferView`

[gltf_buffer_view.cpp, строка 187](../source/modules/5c769d0363ed9d.html#f15)

Модификаторы `static`

Создает новый экземпляр GLTFBufferView путем анализа заданного [Dictionary](type-Dictionary.md).

<a id="entry-e7a7433f5231fd"></a>

### `load_buffer_view_data(state: GLTFState) → PackedByteArray`

[gltf_buffer_view.cpp, строка 113](../source/modules/5c769d0363ed9d.html#f13)

Модификаторы `const`

Загружает данные представления буфера из буфера, на который ссылается это представление буфера в заданном [GLTFState](type-GLTFState.md). Перемежающиеся данные с шагом байта пока не поддерживаются этим методом. Данные возвращаются как [PackedByteArray](type-PackedByteArray.md).

<a id="entry-30c1e57bae9857"></a>

### `to_dictionary() → Dictionary`

[gltf_buffer_view.cpp, строка 214](../source/modules/5c769d0363ed9d.html#f16)

Модификаторы `const`

Сериализует этот экземпляр GLTFBufferView в [Dictionary](type-Dictionary.md).

## Свойства

<a id="entry-b8d0c0759bdc1c"></a>

### `buffer`

Тип `int` · Запись `set_buffer` · Чтение `get_buffer` · По умолчанию `-1`

Индекс буфера, на который ссылается это буферное представление. Если `-1`, это буферное представление не ссылается ни на какой буфер.

<a id="entry-c9fefb44d68199"></a>

### `byte_length`

Тип `int` · Запись `set_byte_length` · Чтение `get_byte_length` · По умолчанию `0`

Длина, в байтах, этого буферного представления. Если `0`, это буферное представление пусто.

<a id="entry-22c2fe98a14cef"></a>

### `byte_offset`

Тип `int` · Запись `set_byte_offset` · Чтение `get_byte_offset` · По умолчанию `0`

Смещение в байтах от начала буфера до начала этого представления буфера.

<a id="entry-86514cff8aae54"></a>

### `byte_stride`

Тип `int` · Запись `set_byte_stride` · Чтение `get_byte_stride` · По умолчанию `-1`

Шаг, в байтах, между чередующимися данными. Если `-1`, это представление буфера не чередуется.

<a id="entry-f4a2ab21f1dd72"></a>

### `indices`

Тип `bool` · Запись `set_indices` · Чтение `get_indices` · По умолчанию `false`

`true`, если тип буфера OpenGL GPU GLTFBufferView — это `ELEMENT_ARRAY_BUFFER`, используемый для индексов вершин (целочисленная константа `34963`). `false`, если тип буфера — это любое другое значение. См. [Buffers, BufferViews и Accessors](https://github.com/KhronosGroup/glTF-Tutorials/blob/master/gltfTutorial/gltfTutorial_005_BuffersBufferViewsAccessors.md) для возможных значений. Это свойство задается при импорте и используется при экспорте.

<a id="entry-d85033bd86f484"></a>

### `vertex_attributes`

Тип `bool` · Запись `set_vertex_attributes` · Чтение `get_vertex_attributes` · По умолчанию `false`

`true`, если тип буфера OpenGL GPU GLTFBufferView — это `ARRAY_BUFFER`, используемый для атрибутов вершин (целочисленная константа `34962`). `false`, если тип буфера — это любое другое значение. См. [Buffers, BufferViews и Accessors](https://github.com/KhronosGroup/glTF-Tutorials/blob/master/gltfTutorial/gltfTutorial_005_BuffersBufferViewsAccessors.md) для возможных значений. Это свойство задается при импорте и используется при экспорте.

## Дополнительные методы в дампе Windows

<a id="entry-066605a4149380"></a>

### `get_buffer() → int`

[gltf_buffer_view.cpp, строка 65](../source/modules/5c769d0363ed9d.html#f1)

Возвращает значение свойства `buffer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6ced5df7d21cfc"></a>

### `set_buffer(buffer: int) → void`

[gltf_buffer_view.cpp, строка 69](../source/modules/5c769d0363ed9d.html#f2)

Записывает значение свойства `buffer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-45e95b7b4b92e8"></a>

### `get_byte_offset() → int`

[gltf_buffer_view.cpp, строка 73](../source/modules/5c769d0363ed9d.html#f3)

Возвращает значение свойства `byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-572eae3b5e233f"></a>

### `set_byte_offset(byte_offset: int) → void`

[gltf_buffer_view.cpp, строка 77](../source/modules/5c769d0363ed9d.html#f4)

Записывает значение свойства `byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef5297f4529288"></a>

### `get_byte_length() → int`

[gltf_buffer_view.cpp, строка 81](../source/modules/5c769d0363ed9d.html#f5)

Возвращает значение свойства `byte_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e4f0c253ea1b0d"></a>

### `set_byte_length(byte_length: int) → void`

[gltf_buffer_view.cpp, строка 85](../source/modules/5c769d0363ed9d.html#f6)

Записывает значение свойства `byte_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-521c6f0607ae59"></a>

### `get_byte_stride() → int`

[gltf_buffer_view.cpp, строка 89](../source/modules/5c769d0363ed9d.html#f7)

Возвращает значение свойства `byte_stride`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa033af84cc882"></a>

### `set_byte_stride(byte_stride: int) → void`

[gltf_buffer_view.cpp, строка 93](../source/modules/5c769d0363ed9d.html#f8)

Записывает значение свойства `byte_stride`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-787406c7f1fc82"></a>

### `get_indices() → bool`

[gltf_buffer_view.cpp, строка 97](../source/modules/5c769d0363ed9d.html#f9)

Возвращает значение свойства `indices`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b97efac42c56f0"></a>

### `set_indices(indices: bool) → void`

[gltf_buffer_view.cpp, строка 101](../source/modules/5c769d0363ed9d.html#f10)

Записывает значение свойства `indices`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d97a2c29fe18a4"></a>

### `get_vertex_attributes() → bool`

[gltf_buffer_view.cpp, строка 105](../source/modules/5c769d0363ed9d.html#f11)

Возвращает значение свойства `vertex_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-538455de439ded"></a>

### `set_vertex_attributes(is_attributes: bool) → void`

[gltf_buffer_view.cpp, строка 109](../source/modules/5c769d0363ed9d.html#f12)

Записывает значение свойства `vertex_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_buffer_view.compat.inc](../source/modules/b9e852d74a8972.html)
- [modules/gltf/structures/gltf_buffer_view.cpp](../source/modules/5c769d0363ed9d.html)
