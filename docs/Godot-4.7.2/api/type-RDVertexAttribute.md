# RDVertexAttribute

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDVertexAttribute.xml)

Атрибут вершины (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-0b2926595b9a0a"></a>

### `binding`

Тип `int` · Запись `set_binding` · Чтение `get_binding` · По умолчанию `4294967295`

Индекс буфера в массиве вершинных буферов для привязки этого атрибута вершины. Если установлено значение `-1`, по умолчанию используется индекс атрибута.
**Примечание:** Нельзя смешивать привязку явно назначенных атрибутов с неявно назначенными (т.е. `-1`). Либо все атрибуты должны иметь привязку, установленную на `-1`, либо все должны иметь явную привязку.

<a id="entry-c74eb13e2c9539"></a>

### `format`

Тип `int` · Запись `set_format` · Чтение `get_format` · Перечисление `RenderingDevice.DataFormat` · По умолчанию `232`

Способ интерпретации данных этого атрибута при отправке в шейдер.

<a id="entry-f735bdaf2fb463"></a>

### `frequency`

Тип `int` · Запись `set_frequency` · Чтение `get_frequency` · Перечисление `RenderingDevice.VertexFrequency` · По умолчанию `0`

Скорость, с которой этот атрибут извлекается из буфера вершин.

<a id="entry-3be648fddac0c0"></a>

### `location`

Тип `int` · Запись `set_location` · Чтение `get_location` · По умолчанию `0`

Местоположение в шейдере, к которому привязан этот атрибут.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `int` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `0`

Количество байтов между началом буфера вершин и первым экземпляром этого атрибута.

<a id="entry-e0eb4d8c992906"></a>

### `stride`

Тип `int` · Запись `set_stride` · Чтение `get_stride` · По умолчанию `0`

Количество байтов между началами последовательных экземпляров этого атрибута.

## Дополнительные методы в дампе Windows

<a id="entry-1c85974e4a6fa6"></a>

### `set_binding(p_member: int) → void`

Записывает значение свойства `binding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d24fa29268223c"></a>

### `get_binding() → int`

Возвращает значение свойства `binding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-77b495da6b4e3d"></a>

### `set_location(p_member: int) → void`

Записывает значение свойства `location`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afb23161d31237"></a>

### `get_location() → int`

Возвращает значение свойства `location`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1a10edc9652bcb"></a>

### `set_offset(p_member: int) → void`

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21947a10b30637"></a>

### `get_offset() → int`

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c55bad3830bbdf"></a>

### `set_format(p_member: enum::RenderingDevice.DataFormat) → void`

Записывает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b70e6ee9d9653f"></a>

### `get_format() → enum::RenderingDevice.DataFormat`

Возвращает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1a511b4a6a216c"></a>

### `set_stride(p_member: int) → void`

Записывает значение свойства `stride`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b8a5fe21f9df4"></a>

### `get_stride() → int`

Возвращает значение свойства `stride`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98018df60b7e0d"></a>

### `set_frequency(p_member: enum::RenderingDevice.VertexFrequency) → void`

Записывает значение свойства `frequency`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-db0325ac1ef7b5"></a>

### `get_frequency() → enum::RenderingDevice.VertexFrequency`

Возвращает значение свойства `frequency`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
