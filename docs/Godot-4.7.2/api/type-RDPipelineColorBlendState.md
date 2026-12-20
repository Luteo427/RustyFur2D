# RDPipelineColorBlendState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineColorBlendState.xml)

Состояние смешивания цветов конвейера (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-6bd47179df8cf0"></a>

### `attachments`

Тип `RDPipelineColorBlendStateAttachment[]` · Запись `set_attachments` · Чтение `get_attachments` · По умолчанию `[]`

Вложения, которые смешаны вместе.

<a id="entry-76764448e4e57d"></a>

### `blend_constant`

Тип `Color` · Запись `set_blend_constant` · Чтение `get_blend_constant` · По умолчанию `Color(0, 0, 0, 1)`

Константа цвета для смешивания. См. также `RenderingDevice.draw_list_set_blend_constants`.

<a id="entry-4022b84f2d59b5"></a>

### `enable_logic_op`

Тип `bool` · Запись `set_enable_logic_op` · Чтение `get_enable_logic_op` · По умолчанию `false`

Если `true`, выполняет логическую операцию, определенную в `logic_op`.

<a id="entry-bdd5e57f719e5a"></a>

### `logic_op`

Тип `int` · Запись `set_logic_op` · Чтение `get_logic_op` · Перечисление `RenderingDevice.LogicOperation` · По умолчанию `0`

Логическая операция для выполнения смешивания. Действует только если `enable_logic_op` равен `true`.

## Дополнительные методы в дампе Windows

<a id="entry-ace8d80aaa8730"></a>

### `set_enable_logic_op(p_member: bool) → void`

Записывает значение свойства `enable_logic_op`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a3f7f9db8c72c"></a>

### `get_enable_logic_op() → bool`

Возвращает значение свойства `enable_logic_op`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6779ba21314f95"></a>

### `set_logic_op(p_member: enum::RenderingDevice.LogicOperation) → void`

Записывает значение свойства `logic_op`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0bbc6678563354"></a>

### `get_logic_op() → enum::RenderingDevice.LogicOperation`

Возвращает значение свойства `logic_op`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ec992861dea3b"></a>

### `set_blend_constant(p_member: Color) → void`

Записывает значение свойства `blend_constant`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2eb3b859d21d69"></a>

### `get_blend_constant() → Color`

Возвращает значение свойства `blend_constant`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a922d54a9219f0"></a>

### `set_attachments(attachments: typedarray::RDPipelineColorBlendStateAttachment) → void`

Записывает значение свойства `attachments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-88f2e2c6e4a070"></a>

### `get_attachments() → typedarray::RDPipelineColorBlendStateAttachment`

[rendering_device_binds.h, строка 733](../source/servers/6a6a3208b0af7c.html#f56)

Возвращает значение свойства `attachments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
