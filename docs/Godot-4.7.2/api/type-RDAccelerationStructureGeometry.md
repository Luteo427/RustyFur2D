# RDAccelerationStructureGeometry

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDAccelerationStructureGeometry.xml)

Геометрия структуры ускорения (используется [RenderingDevice](type-RenderingDevice.md)).

[RDAccelerationStructureGeometry](type-RDAccelerationStructureGeometry.md) описывает набор треугольников, используемых в качестве геометрии для трассировки лучей в методе `RenderingDevice.blas_create`.
Геометрия всегда представлена в виде списка треугольников, либо с индексацией, либо без нее. Полосы треугольников не поддерживаются.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-f826edb6c33e8e"></a>

### `flags`

Тип `int` · Запись `set_flags` · Чтение `get_flags` · Перечисление `RenderingDevice.AccelerationStructureGeometryFlagBits` · Битовая маска `true` · По умолчанию `0`

Флаги для геометрии.

<a id="entry-7ade999bae093a"></a>

### `index_buffer`

Тип `RID` · Запись `set_index_buffer` · Чтение `get_index_buffer` · По умолчанию `RID()`

Буфер, содержащий индексы вершин. Если `null`, треугольники не индексируются.

<a id="entry-fd1c127e169f28"></a>

### `index_count`

Тип `int` · Запись `set_index_count` · Чтение `get_index_count` · По умолчанию `0`

Количество индексов, используемых данной геометрией в `index_buffer`.

<a id="entry-1029bedeeaf81d"></a>

### `index_offset`

Тип `int` · Запись `set_index_offset` · Чтение `get_index_offset` · По умолчанию `0`

Смещение в байтах первого индекса в `index_buffer`.

<a id="entry-45fe24de2af2c5"></a>

### `vertex_buffer`

Тип `RID` · Запись `set_vertex_buffer` · Чтение `get_vertex_buffer` · По умолчанию `RID()`

Буфер, содержащий вершины.

<a id="entry-c86f5ccfeab7c1"></a>

### `vertex_count`

Тип `int` · Запись `set_vertex_count` · Чтение `get_vertex_count` · По умолчанию `0`

Количество вершин, используемых данной геометрией в `vertex_buffer`.

<a id="entry-4e547db3038d44"></a>

### `vertex_format`

Тип `int` · Запись `set_vertex_format` · Чтение `get_vertex_format` · Перечисление `RenderingDevice.DataFormat` · По умолчанию `232`

Формат вершин в `vertex_buffer`.

<a id="entry-7acb01c0a6c00f"></a>

### `vertex_offset`

Тип `int` · Запись `set_vertex_offset` · Чтение `get_vertex_offset` · По умолчанию `0`

Смещение в байтах первой вершины в `vertex_buffer`.

<a id="entry-2d15191092e8e2"></a>

### `vertex_stride`

Тип `int` · Запись `set_vertex_stride` · Чтение `get_vertex_stride` · По умолчанию `0`

Количество байтов между каждой вершиной в `vertex_buffer`.

## Дополнительные методы в дампе Windows

<a id="entry-5867e664d87d27"></a>

### `set_flags(p_member: bitfield::RenderingDevice.AccelerationStructureGeometryFlagBits) → void`

Записывает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e9653a6d070ce"></a>

### `get_flags() → bitfield::RenderingDevice.AccelerationStructureGeometryFlagBits`

Возвращает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98a92137b37df8"></a>

### `set_vertex_buffer(p_member: RID) → void`

Записывает значение свойства `vertex_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1a51ca1f826b74"></a>

### `get_vertex_buffer() → RID`

Возвращает значение свойства `vertex_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-45b1eac5b11f10"></a>

### `set_vertex_offset(p_member: int) → void`

Записывает значение свойства `vertex_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5a80b5015f38c6"></a>

### `get_vertex_offset() → int`

Возвращает значение свойства `vertex_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ecba51d77fe8a8"></a>

### `set_vertex_stride(p_member: int) → void`

Записывает значение свойства `vertex_stride`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2fdcd2f348e4db"></a>

### `get_vertex_stride() → int`

Возвращает значение свойства `vertex_stride`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-481d9bf304e905"></a>

### `set_vertex_count(p_member: int) → void`

Записывает значение свойства `vertex_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0ccd82fdeefd8"></a>

### `get_vertex_count() → int`

Возвращает значение свойства `vertex_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50bcaea6a895c2"></a>

### `set_vertex_format(p_member: enum::RenderingDevice.DataFormat) → void`

Записывает значение свойства `vertex_format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ada7d033c844ec"></a>

### `get_vertex_format() → enum::RenderingDevice.DataFormat`

Возвращает значение свойства `vertex_format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a3c96b89b0294"></a>

### `set_index_buffer(p_member: RID) → void`

Записывает значение свойства `index_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b184cc68683d52"></a>

### `get_index_buffer() → RID`

Возвращает значение свойства `index_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b3bd5ff678084e"></a>

### `set_index_offset(p_member: int) → void`

Записывает значение свойства `index_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e2eeec51f8464"></a>

### `get_index_offset() → int`

Возвращает значение свойства `index_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ebd1e59b1a833f"></a>

### `set_index_count(p_member: int) → void`

Записывает значение свойства `index_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-060335b419ee41"></a>

### `get_index_count() → int`

Возвращает значение свойства `index_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
