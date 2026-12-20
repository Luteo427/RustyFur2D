# FlowContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FlowContainer.xml)

Контейнер, который располагает свои дочерние элементы управления горизонтально или вертикально и оборачивает их по границам.

Контейнер, который размещает свои дочерние элементы управления горизонтально или вертикально и оборачивает их вокруг границ. Это похоже на то, как текст в книге оборачивается, когда больше слов не помещается на строке.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Методы

<a id="entry-c0a04c25f1fbde"></a>

### `get_line_count() → int`

[flow_container.cpp, строка 430](../source/scene/4820662eb328e6.html#f8)

Модификаторы `const`

Возвращает текущее количество строк.

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_alignment` · Чтение `get_alignment` · Перечисление `FlowContainer.AlignmentMode` · По умолчанию `0`

Выравнивание дочерних элементов контейнера (должно быть одним из `ALIGNMENT_BEGIN`, `ALIGNMENT_CENTER` или `ALIGNMENT_END`).

<a id="entry-524e9b81e44327"></a>

### `last_wrap_alignment`

Тип `int` · Запись `set_last_wrap_alignment` · Чтение `get_last_wrap_alignment` · Перечисление `FlowContainer.LastWrapAlignmentMode` · По умолчанию `0`

Поведение переноса последней, частично заполненной строки или столбца (должно быть одним из `LAST_WRAP_ALIGNMENT_INHERIT`, `LAST_WRAP_ALIGNMENT_BEGIN`, `LAST_WRAP_ALIGNMENT_CENTER` или `LAST_WRAP_ALIGNMENT_END`).

<a id="entry-5ce0e7082a0165"></a>

### `reverse_fill`

Тип `bool` · Запись `set_reverse_fill` · Чтение `is_reverse_fill` · По умолчанию `false`

Если `true`, меняет направление заполнения. Горизонтальные [FlowContainer](type-FlowContainer.md) будут заполнять строки снизу вверх, вертикальные [FlowContainer](type-FlowContainer.md) будут заполнять столбцы справа налево.
При использовании вертикального [FlowContainer](type-FlowContainer.md) с `Control.layout_direction` справа налево столбцы будут заполняться слева направо.

<a id="entry-dbeb3198c66da5"></a>

### `vertical`

Тип `bool` · Запись `set_vertical` · Чтение `is_vertical` · По умолчанию `false`

Если `true`, [FlowContainer](type-FlowContainer.md) расположит свои дочерние элементы вертикально, а не горизонтально.
Нельзя изменить при использовании [HFlowContainer](type-HFlowContainer.md) и [VFlowContainer](type-VFlowContainer.md).

## Элементы темы

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное разделение дочерних узлов.

<a id="entry-efe3066e49da22"></a>

### `v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальное разделение дочерних узлов.

## Константы и перечисления

<a id="entry-c82a0eb7d08acd"></a>

### `ALIGNMENT_BEGIN`

Значение `0` · Перечисление `AlignmentMode`

Дочерние элементы управления будут расположены в начале контейнера, т. е. сверху, если ориентация вертикальная, слева, если ориентация горизонтальная (справа для макета RTL).

<a id="entry-64c44f27f00fd4"></a>

### `ALIGNMENT_CENTER`

Значение `1` · Перечисление `AlignmentMode`

Дочерние элементы управления будут размещены в центре контейнера.

<a id="entry-069dc98ae96f0e"></a>

### `ALIGNMENT_END`

Значение `2` · Перечисление `AlignmentMode`

Дочерние элементы управления будут располагаться в конце контейнера, т. е. внизу, если ориентация вертикальная, справа, если ориентация горизонтальная (слева для макета RTL).

<a id="entry-dd8eeacc77b15f"></a>

### `LAST_WRAP_ALIGNMENT_INHERIT`

Значение `0` · Перечисление `LastWrapAlignmentMode`

Последняя частично заполненная строка или столбец будут перенесены и выровнены относительно предыдущей строки или столбца в соответствии с `alignment`.

<a id="entry-41bb872f7f9da0"></a>

### `LAST_WRAP_ALIGNMENT_BEGIN`

Значение `1` · Перечисление `LastWrapAlignmentMode`

Последняя частично заполненная строка или столбец будут перенесены и выровнены по началу предыдущей строки или столбца.

<a id="entry-ef1d3609fc4083"></a>

### `LAST_WRAP_ALIGNMENT_CENTER`

Значение `2` · Перечисление `LastWrapAlignmentMode`

Последняя частично заполненная строка или столбец будут перенесены и выровнены по центру предыдущей строки или столбца.

<a id="entry-81216b659ed879"></a>

### `LAST_WRAP_ALIGNMENT_END`

Значение `3` · Перечисление `LastWrapAlignmentMode`

Последняя частично заполненная строка или столбец будут перенесены и выровнены по концу предыдущей строки или столбца.

## Дополнительные методы в дампе Windows

<a id="entry-7757275440b872"></a>

### `set_alignment(alignment: enum::FlowContainer.AlignmentMode) → void`

[flow_container.cpp, строка 438](../source/scene/4820662eb328e6.html#f10)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d519cd41d86b0"></a>

### `get_alignment() → enum::FlowContainer.AlignmentMode`

[flow_container.cpp, строка 446](../source/scene/4820662eb328e6.html#f11)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f95310a90412ca"></a>

### `set_last_wrap_alignment(last_wrap_alignment: enum::FlowContainer.LastWrapAlignmentMode) → void`

[flow_container.cpp, строка 450](../source/scene/4820662eb328e6.html#f12)

Записывает значение свойства `last_wrap_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5d790db6660a9d"></a>

### `get_last_wrap_alignment() → enum::FlowContainer.LastWrapAlignmentMode`

[flow_container.cpp, строка 458](../source/scene/4820662eb328e6.html#f13)

Возвращает значение свойства `last_wrap_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a45bfe4c886b98"></a>

### `set_vertical(vertical: bool) → void`

[flow_container.cpp, строка 462](../source/scene/4820662eb328e6.html#f14)

Записывает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-07940723d3bb00"></a>

### `is_vertical() → bool`

[flow_container.cpp, строка 469](../source/scene/4820662eb328e6.html#f15)

Возвращает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-db099cdc2a7bb5"></a>

### `set_reverse_fill(reverse_fill: bool) → void`

[flow_container.cpp, строка 473](../source/scene/4820662eb328e6.html#f16)

Записывает значение свойства `reverse_fill`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bdf68599944d12"></a>

### `is_reverse_fill() → bool`

[flow_container.cpp, строка 481](../source/scene/4820662eb328e6.html#f17)

Возвращает значение свойства `reverse_fill`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/flow_container.cpp](../source/scene/4820662eb328e6.html)
