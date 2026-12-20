# VisualShaderNodeBillboard

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeBillboard.xml)

Узел, который управляет тем, как объект обращен к камере, для использования в графе визуального шейдера.

Выходной порт этого узла должен быть подключен к порту `Model View Matrix` [VisualShaderNodeOutput](type-VisualShaderNodeOutput.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-0ed282b8920b42"></a>

### `billboard_type`

Тип `int` · Запись `set_billboard_type` · Чтение `get_billboard_type` · Перечисление `VisualShaderNodeBillboard.BillboardType` · По умолчанию `1`

Управляет направлением объекта к камере.

<a id="entry-a0e0537f133642"></a>

### `keep_scale`

Тип `bool` · Запись `set_keep_scale_enabled` · Чтение `is_keep_scale_enabled` · По умолчанию `false`

Если `true`, шейдер сохранит масштаб, установленный для сетки. В противном случае масштаб теряется при билбординге.

## Константы и перечисления

<a id="entry-8f7d2b799fa5dd"></a>

### `BILLBOARD_TYPE_DISABLED`

Значение `0` · Перечисление `BillboardType`

Billboarding отключен, и узел ничего не делает.

<a id="entry-f6e77b40b0d41c"></a>

### `BILLBOARD_TYPE_ENABLED`

Значение `1` · Перечисление `BillboardType`

Включен стандартный алгоритм размещения billboard'ов.

<a id="entry-5dc3247499d4f0"></a>

### `BILLBOARD_TYPE_FIXED_Y`

Значение `2` · Перечисление `BillboardType`

Включен алгоритм вращения билборда вокруг оси Y.

<a id="entry-00b9cdea2fa2ee"></a>

### `BILLBOARD_TYPE_PARTICLES`

Значение `3` · Перечисление `BillboardType`

Включен алгоритм билбординга, предназначенный для использования с частицами.

<a id="entry-022ef9be155df3"></a>

### `BILLBOARD_TYPE_MAX`

Значение `4` · Перечисление `BillboardType`

Представляет размер перечисления `BillboardType`.

## Дополнительные методы в дампе Windows

<a id="entry-85f77cd131db07"></a>

### `set_billboard_type(billboard_type: enum::VisualShaderNodeBillboard.BillboardType) → void`

[visual_shader_nodes.cpp, строка 7926](../source/modules/da1c5bf4357422.html#f967)

Записывает значение свойства `billboard_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-acf10c803d0866"></a>

### `get_billboard_type() → enum::VisualShaderNodeBillboard.BillboardType`

[visual_shader_nodes.cpp, строка 7937](../source/modules/da1c5bf4357422.html#f968)

Возвращает значение свойства `billboard_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1ff6ae6d0026fe"></a>

### `set_keep_scale_enabled(enabled: bool) → void`

[visual_shader_nodes.cpp, строка 7941](../source/modules/da1c5bf4357422.html#f969)

Записывает значение свойства `keep_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1cb180d51ddd95"></a>

### `is_keep_scale_enabled() → bool`

[visual_shader_nodes.cpp, строка 7946](../source/modules/da1c5bf4357422.html#f970)

Возвращает значение свойства `keep_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
