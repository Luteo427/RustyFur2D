# RDPipelineSpecializationConstant

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineSpecializationConstant.xml)

Константа специализации конвейера (используется [RenderingDevice](type-RenderingDevice.md)).

*Константа специализации* — это способ создания дополнительных вариантов шейдеров без фактического увеличения количества компилируемых версий шейдеров. Это позволяет повысить производительность за счет сокращения количества версий шейдеров и сокращения ветвления `if`, при этом сохраняя гибкость шейдеров для различных вариантов использования.
Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c1b10f47c1b750"></a>

### `constant_id`

Тип `int` · Запись `set_constant_id` · Чтение `get_constant_id` · По умолчанию `0`

Идентификатор константы специализации. Это значение, начинающееся с `0` и увеличивающееся для каждой другой константы специализации для данного шейдера.

<a id="entry-cd3363336b011d"></a>

### `value`

Тип `Variant` · Запись `set_value` · Чтение `get_value`

Значение константы специализации. Для констант специализации допустимы только типы [bool](type-bool.md), [int](type-int.md) и [float](type-float.md).

## Дополнительные методы в дампе Windows

<a id="entry-4c8acecb5fc218"></a>

### `set_value(value: Variant) → void`

[rendering_device_binds.h, строка 521](../source/servers/6a6a3208b0af7c.html#f40)

Записывает значение свойства `value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a9d8851000c0ad"></a>

### `get_value() → Variant`

[rendering_device_binds.h, строка 525](../source/servers/6a6a3208b0af7c.html#f41)

Возвращает значение свойства `value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3b8f468592bb86"></a>

### `set_constant_id(constant_id: int) → void`

[rendering_device_binds.h, строка 527](../source/servers/6a6a3208b0af7c.html#f42)

Записывает значение свойства `constant_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6fcb3aa985c587"></a>

### `get_constant_id() → int`

[rendering_device_binds.h, строка 530](../source/servers/6a6a3208b0af7c.html#f43)

Возвращает значение свойства `constant_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
