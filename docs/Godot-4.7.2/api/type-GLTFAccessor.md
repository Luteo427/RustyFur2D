# GLTFAccessor

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFAccessor.xml)

Представляет средство доступа к glTF.

GLTFAccessor — это структура данных, представляющая glTF `accessor`, которая будет найдена в массиве `"accessors"`. Буфер — это блок двоичных данных. Представление буфера — это срез буфера. Аксессор — это типизированная интерпретация данных в представлении буфера.
Большинству пользовательских данных, хранящихся в glTF, не нужны аксессоры, только представления буфера (см. [GLTFBufferView](type-GLTFBufferView.md)). Аксессоры предназначены для более сложных случаев использования, таких как данные сетки с чередованием, закодированные для GPU.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Buffers, BufferViews, and Accessors in Khronos glTF specification](https://github.com/KhronosGroup/glTF-Tutorials/blob/master/gltfTutorial/gltfTutorial_005_BuffersBufferViewsAccessors.md)
- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-7dbba2e0361a83"></a>

### `from_dictionary(dictionary: Dictionary) → GLTFAccessor`

[gltf_accessor.cpp, строка 1709](../source/modules/335f1864680768.html#f76)

Модификаторы `static`

Создает новый экземпляр GLTFAccessor путем анализа заданного [Dictionary](type-Dictionary.md).

<a id="entry-30c1e57bae9857"></a>

### `to_dictionary() → Dictionary`

[gltf_accessor.cpp, строка 1764](../source/modules/335f1864680768.html#f77)

Модификаторы `const`

Сериализует этот экземпляр GLTFAccessor в [Dictionary](type-Dictionary.md).

## Свойства

<a id="entry-a87c4f7ce2ce51"></a>

### `accessor_type`

Тип `int` · Запись `set_accessor_type` · Чтение `get_accessor_type` · Перечисление `GLTFAccessor.GLTFAccessorType` · По умолчанию `0`

Тип доступа glTF как перечисление.

<a id="entry-103b11050afeb6"></a>

### `buffer_view`

Тип `int` · Запись `set_buffer_view` · Чтение `get_buffer_view` · По умолчанию `-1`

Индекс буферного представления, на которое ссылается этот аксессор. Если `-1`, этот аксессор не ссылается ни на какое буферное представление.

<a id="entry-22c2fe98a14cef"></a>

### `byte_offset`

Тип `int` · Запись `set_byte_offset` · Чтение `get_byte_offset` · По умолчанию `0`

Смещение относительно начала представления буфера в байтах.

<a id="entry-8b394a3fe739ca"></a>

### `component_type`

Тип `int` · Запись `set_component_type` · Чтение `get_component_type` · Перечисление `GLTFAccessor.GLTFComponentType` · По умолчанию `0`

Тип компонента glTF как перечисление. См. `GLTFComponentType` для возможных значений. В базовой спецификации glTF значение 5125 или "UNSIGNED_INT" не должно использоваться для любого аксессора, на который не ссылается mesh.primitive.indices.

<a id="entry-bc8c7b560f225a"></a>

### `count`

Тип `int` · Запись `set_count` · Чтение `get_count` · По умолчанию `0`

Количество элементов, на которые ссылается этот аксессор.

<a id="entry-ffba26e92f16ff"></a>

### `max`

Тип `PackedFloat64Array` · Запись `set_max` · Чтение `get_max` · По умолчанию `PackedFloat64Array()`

Максимальное значение каждого компонента в этом аксессоре.

<a id="entry-70b3b8e2b4aec1"></a>

### `min`

Тип `PackedFloat64Array` · Запись `set_min` · Чтение `get_min` · По умолчанию `PackedFloat64Array()`

Минимальное значение каждого компонента в этом аксессоре.

<a id="entry-d273abccf04c9f"></a>

### `normalized`

Тип `bool` · Запись `set_normalized` · Чтение `get_normalized` · По умолчанию `false`

Указывает, нормализуются ли целочисленные значения данных перед использованием.

<a id="entry-cd8d76a134b37e"></a>

### `sparse_count`

Тип `int` · Запись `set_sparse_count` · Чтение `get_sparse_count` · По умолчанию `0`

Количество отклоняющихся значений аксессоров, хранящихся в разреженном массиве.

<a id="entry-76561d5b8ede91"></a>

### `sparse_indices_buffer_view`

Тип `int` · Запись `set_sparse_indices_buffer_view` · Чтение `get_sparse_indices_buffer_view` · По умолчанию `0`

Индекс буферного представления с разреженными индексами. Указанное буферное представление НЕ ДОЛЖНО иметь определенные свойства target или byteStride. Буферное представление и необязательный byteOffset ДОЛЖНЫ быть выровнены по длине байта componentType.

<a id="entry-7e9e4a9b04c652"></a>

### `sparse_indices_byte_offset`

Тип `int` · Запись `set_sparse_indices_byte_offset` · Чтение `get_sparse_indices_byte_offset` · По умолчанию `0`

Смещение относительно начала представления буфера в байтах.

<a id="entry-24fbff3c0366ba"></a>

### `sparse_indices_component_type`

Тип `int` · Запись `set_sparse_indices_component_type` · Чтение `get_sparse_indices_component_type` · Перечисление `GLTFAccessor.GLTFComponentType` · По умолчанию `0`

Тип данных компонента индексов как перечисление. Возможные значения: 5121 для "UNSIGNED_BYTE", 5123 для "UNSIGNED_SHORT" и 5125 для "UNSIGNED_INT".

<a id="entry-7c56a457fd70f8"></a>

### `sparse_values_buffer_view`

Тип `int` · Запись `set_sparse_values_buffer_view` · Чтение `get_sparse_values_buffer_view` · По умолчанию `0`

Индекс bufferView с разреженными значениями. Указанное буферное представление НЕ ДОЛЖНО иметь определенные свойства target или byteStride.

<a id="entry-5c93ed3371d517"></a>

### `sparse_values_byte_offset`

Тип `int` · Запись `set_sparse_values_byte_offset` · Чтение `get_sparse_values_byte_offset` · По умолчанию `0`

Смещение относительно начала bufferView в байтах.

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_type` · Чтение `get_type`

Тип доступа glTF как [int](type-int.md). Возможные значения: `0` для "SCALAR", `1` для "VEC2", `2` для "VEC3", `3` для "VEC4", `4` для "MAT2", `5` для "MAT3" и `6` для "MAT4".

**deprecated** Вместо этого используйте `accessor_type`.

## Константы и перечисления

<a id="entry-4b5a172936d058"></a>

### `TYPE_SCALAR`

Значение `0` · Перечисление `GLTFAccessorType`

Тип аксессора "SCALAR". Для объектной модели glTF это может использоваться для сопоставления с одним значением float, int или bool или массивом float.

<a id="entry-88af3177a55f01"></a>

### `TYPE_VEC2`

Значение `1` · Перечисление `GLTFAccessorType`

Тип аксессора"VEC2". Для объектной модели glTF это соответствует "float2", представленному в glTF JSON как массив из двух float.

<a id="entry-88c6d42b51801c"></a>

### `TYPE_VEC3`

Значение `2` · Перечисление `GLTFAccessorType`

Тип аксессора"VEC3". Для объектной модели glTF это соответствует "float3", представленному в glTF JSON как массив из трех float.

<a id="entry-5d9b51a8ec55f6"></a>

### `TYPE_VEC4`

Значение `3` · Перечисление `GLTFAccessorType`

Тип аксессора"VEC4". Для объектной модели glTF это соответствует "float4", представленному в glTF JSON как массив из четырех float.

<a id="entry-5604b431b2967d"></a>

### `TYPE_MAT2`

Значение `4` · Перечисление `GLTFAccessorType`

Тип аксессора"MAT2". Для объектной модели glTF это соответствует "float2x2", представленному в glTF JSON как массив из четырех float.

<a id="entry-3acc66a969070d"></a>

### `TYPE_MAT3`

Значение `5` · Перечисление `GLTFAccessorType`

Тип аксессора"MAT3". Для объектной модели glTF это соответствует "float3x3", представленному в glTF JSON как массив из девяти float.

<a id="entry-79cfacd15ba9f4"></a>

### `TYPE_MAT4`

Значение `6` · Перечисление `GLTFAccessorType`

Тип аксессора"MAT4". Для объектной модели glTF это соответствует "float4x4", представленному в glTF JSON как массив из шестнадцати float.

<a id="entry-ffc8b31c609080"></a>

### `COMPONENT_TYPE_NONE`

Значение `0` · Перечисление `GLTFComponentType`

Тип компонента "NONE". Это недопустимый тип компонента, и используется для указания того, что тип компонента не установлен.

<a id="entry-272186e18592f6"></a>

### `COMPONENT_TYPE_SIGNED_BYTE`

Значение `5120` · Перечисление `GLTFComponentType`

Тип компонента "BYTE". Значение `0x1400`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 1-байтовых или 8-битных знаковых целых числах. Это основная часть спецификации glTF.

<a id="entry-a484d9e530f263"></a>

### `COMPONENT_TYPE_UNSIGNED_BYTE`

Значение `5121` · Перечисление `GLTFComponentType`

Тип компонента "UNSIGNED_BYTE". Значение `0x1401`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 1-байтовых или 8-битных беззнаковых целых числах. Это основная часть спецификации glTF.

<a id="entry-0495193808a1fb"></a>

### `COMPONENT_TYPE_SIGNED_SHORT`

Значение `5122` · Перечисление `GLTFComponentType`

Тип компонента "SHORT". Значение `0x1402`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 2-байтовых или 16-битных знаковых целых числах. Это основная часть спецификации glTF.

<a id="entry-ccd488b0e93b19"></a>

### `COMPONENT_TYPE_UNSIGNED_SHORT`

Значение `5123` · Перечисление `GLTFComponentType`

Тип компонента "UNSIGNED_SHORT". Значение `0x1403`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 2-байтовых или 16-битных беззнаковых целых числах. Это основная часть спецификации glTF.

<a id="entry-c83eb3360c46e8"></a>

### `COMPONENT_TYPE_SIGNED_INT`

Значение `5124` · Перечисление `GLTFComponentType`

Тип компонента "INT". Значение `0x1404`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 4-байтовых или 32-битных знаковых целых числах. Это НЕ является основной частью спецификации glTF и может не поддерживаться всеми импортерами glTF. Может использоваться некоторыми расширениями, включая `KHR_interactivity`.

<a id="entry-dabe0a4b400c35"></a>

### `COMPONENT_TYPE_UNSIGNED_INT`

Значение `5125` · Перечисление `GLTFComponentType`

Тип компонента "UNSIGNED_INT". Значение `0x1405`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 4-байтовых или 32-битных беззнаковых целых числах. Это основная часть спецификации glTF.

<a id="entry-2eeaeb5a40f3e5"></a>

### `COMPONENT_TYPE_SINGLE_FLOAT`

Значение `5126` · Перечисление `GLTFComponentType`

Тип компонента "FLOAT". Значение `0x1406`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 4-байтовых или 32-битных числах с плавающей точкой. Это основная часть спецификации glTF.

<a id="entry-95aafb5bd2fc90"></a>

### `COMPONENT_TYPE_DOUBLE_FLOAT`

Значение `5130` · Перечисление `GLTFComponentType`

Тип компонента "DOUBLE". Значение `0x140A`, которое исходит из OpenGL. Это указывает на то, что данные хранятся в 8-байтовых или 64-битных числах с плавающей точкой. Это НЕ является основной частью спецификации glTF и может не поддерживаться всеми импортерами glTF. Может использоваться некоторыми расширениями, включая `KHR_interactivity`.

<a id="entry-7fbd1095d2ad65"></a>

### `COMPONENT_TYPE_HALF_FLOAT`

Значение `5131` · Перечисление `GLTFComponentType`

Тип компонента "HALF_FLOAT". Значение равно `0x140B`, что исходит из OpenGL. Это указывает на то, что данные хранятся в 2-байтовых или 16-битных числах с плавающей точкой. Это НЕ является основной частью спецификации glTF и может не поддерживаться всеми импортерами glTF. Может использоваться некоторыми расширениями, включая `KHR_interactivity`.

<a id="entry-b51397842c5f12"></a>

### `COMPONENT_TYPE_SIGNED_LONG`

Значение `5134` · Перечисление `GLTFComponentType`

Тип компонента "LONG". Значение равно `0x140E`, что исходит из OpenGL. Это указывает на то, что данные хранятся в 8-байтовых или 64-битных знаковых целых числах. Это НЕ является основной частью спецификации glTF и может не поддерживаться всеми импортерами glTF. Может использоваться некоторыми расширениями, включая `KHR_interactivity`.

<a id="entry-c8ffce5abbb8c7"></a>

### `COMPONENT_TYPE_UNSIGNED_LONG`

Значение `5135` · Перечисление `GLTFComponentType`

Тип компонента "UNSIGNED_LONG". Значение равно `0x140F`, что исходит из OpenGL. Это указывает на то, что данные хранятся в 8-байтовых или 64-битных беззнаковых целых числах. Это НЕ является основной частью спецификации glTF и может не поддерживаться всеми импортерами glTF. Может использоваться некоторыми расширениями, включая `KHR_interactivity`.

## Дополнительные методы в дампе Windows

<a id="entry-1bd6a07b7fc493"></a>

### `get_buffer_view() → int`

[gltf_accessor.cpp, строка 113](../source/modules/335f1864680768.html#f1)

Возвращает значение свойства `buffer_view`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc32201ecabfe7"></a>

### `set_buffer_view(buffer_view: int) → void`

[gltf_accessor.cpp, строка 117](../source/modules/335f1864680768.html#f2)

Записывает значение свойства `buffer_view`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-45e95b7b4b92e8"></a>

### `get_byte_offset() → int`

[gltf_accessor.cpp, строка 121](../source/modules/335f1864680768.html#f3)

Возвращает значение свойства `byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-572eae3b5e233f"></a>

### `set_byte_offset(byte_offset: int) → void`

[gltf_accessor.cpp, строка 125](../source/modules/335f1864680768.html#f4)

Записывает значение свойства `byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92d1b1f9122835"></a>

### `get_component_type() → enum::GLTFAccessor.GLTFComponentType`

[gltf_accessor.cpp, строка 129](../source/modules/335f1864680768.html#f5)

Возвращает значение свойства `component_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c49c94e331b69"></a>

### `set_component_type(component_type: enum::GLTFAccessor.GLTFComponentType) → void`

[gltf_accessor.cpp, строка 133](../source/modules/335f1864680768.html#f6)

Записывает значение свойства `component_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-61bd0cec3c90f9"></a>

### `get_normalized() → bool`

[gltf_accessor.cpp, строка 137](../source/modules/335f1864680768.html#f7)

Возвращает значение свойства `normalized`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79a4ba920d1a66"></a>

### `set_normalized(normalized: bool) → void`

[gltf_accessor.cpp, строка 141](../source/modules/335f1864680768.html#f8)

Записывает значение свойства `normalized`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb8d2b386ca4fa"></a>

### `get_count() → int`

[gltf_accessor.cpp, строка 145](../source/modules/335f1864680768.html#f9)

Возвращает значение свойства `count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6c92e23fcc6f8"></a>

### `set_count(count: int) → void`

[gltf_accessor.cpp, строка 149](../source/modules/335f1864680768.html#f10)

Записывает значение свойства `count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-458edf5657aa56"></a>

### `get_accessor_type() → enum::GLTFAccessor.GLTFAccessorType`

[gltf_accessor.cpp, строка 153](../source/modules/335f1864680768.html#f11)

Возвращает значение свойства `accessor_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3e13f353eb4df4"></a>

### `set_accessor_type(accessor_type: enum::GLTFAccessor.GLTFAccessorType) → void`

[gltf_accessor.cpp, строка 157](../source/modules/335f1864680768.html#f12)

Записывает значение свойства `accessor_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d3fbf6a9e342ea"></a>

### `get_type() → int`

[gltf_accessor.cpp, строка 161](../source/modules/335f1864680768.html#f13)

Возвращает значение свойства `type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c72d334811657"></a>

### `set_type(type: int) → void`

[gltf_accessor.cpp, строка 165](../source/modules/335f1864680768.html#f14)

Записывает значение свойства `type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c3a5a62c15a27"></a>

### `get_min() → PackedFloat64Array`

[gltf_accessor.cpp, строка 169](../source/modules/335f1864680768.html#f15)

Возвращает значение свойства `min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-864a91916505ea"></a>

### `set_min(min: PackedFloat64Array) → void`

[gltf_accessor.cpp, строка 173](../source/modules/335f1864680768.html#f16)

Записывает значение свойства `min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0750c97499c51b"></a>

### `get_max() → PackedFloat64Array`

[gltf_accessor.cpp, строка 177](../source/modules/335f1864680768.html#f17)

Возвращает значение свойства `max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a11a8be4d43581"></a>

### `set_max(max: PackedFloat64Array) → void`

[gltf_accessor.cpp, строка 181](../source/modules/335f1864680768.html#f18)

Записывает значение свойства `max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00e9596e98523f"></a>

### `get_sparse_count() → int`

[gltf_accessor.cpp, строка 185](../source/modules/335f1864680768.html#f19)

Возвращает значение свойства `sparse_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-261ece501cae0b"></a>

### `set_sparse_count(sparse_count: int) → void`

[gltf_accessor.cpp, строка 189](../source/modules/335f1864680768.html#f20)

Записывает значение свойства `sparse_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d00bc0d7d7774e"></a>

### `get_sparse_indices_buffer_view() → int`

[gltf_accessor.cpp, строка 193](../source/modules/335f1864680768.html#f21)

Возвращает значение свойства `sparse_indices_buffer_view`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6114fa2dd7b0a2"></a>

### `set_sparse_indices_buffer_view(sparse_indices_buffer_view: int) → void`

[gltf_accessor.cpp, строка 197](../source/modules/335f1864680768.html#f22)

Записывает значение свойства `sparse_indices_buffer_view`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e16d58dae000fa"></a>

### `get_sparse_indices_byte_offset() → int`

[gltf_accessor.cpp, строка 201](../source/modules/335f1864680768.html#f23)

Возвращает значение свойства `sparse_indices_byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-65a42989922da6"></a>

### `set_sparse_indices_byte_offset(sparse_indices_byte_offset: int) → void`

[gltf_accessor.cpp, строка 205](../source/modules/335f1864680768.html#f24)

Записывает значение свойства `sparse_indices_byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b723033b9a7b1"></a>

### `get_sparse_indices_component_type() → enum::GLTFAccessor.GLTFComponentType`

[gltf_accessor.cpp, строка 209](../source/modules/335f1864680768.html#f25)

Возвращает значение свойства `sparse_indices_component_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b162bcb2d3771"></a>

### `set_sparse_indices_component_type(sparse_indices_component_type: enum::GLTFAccessor.GLTFComponentType) → void`

[gltf_accessor.cpp, строка 213](../source/modules/335f1864680768.html#f26)

Записывает значение свойства `sparse_indices_component_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1de044b9c52776"></a>

### `get_sparse_values_buffer_view() → int`

[gltf_accessor.cpp, строка 217](../source/modules/335f1864680768.html#f27)

Возвращает значение свойства `sparse_values_buffer_view`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d4d8c634f0a6c"></a>

### `set_sparse_values_buffer_view(sparse_values_buffer_view: int) → void`

[gltf_accessor.cpp, строка 221](../source/modules/335f1864680768.html#f28)

Записывает значение свойства `sparse_values_buffer_view`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d965e2ba3d35d"></a>

### `get_sparse_values_byte_offset() → int`

[gltf_accessor.cpp, строка 225](../source/modules/335f1864680768.html#f29)

Возвращает значение свойства `sparse_values_byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-481db05ea4b2a9"></a>

### `set_sparse_values_byte_offset(sparse_values_byte_offset: int) → void`

[gltf_accessor.cpp, строка 229](../source/modules/335f1864680768.html#f30)

Записывает значение свойства `sparse_values_byte_offset`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_accessor.compat.inc](../source/modules/e0c8fa3251234d.html)
- [modules/gltf/structures/gltf_accessor.cpp](../source/modules/335f1864680768.html)
