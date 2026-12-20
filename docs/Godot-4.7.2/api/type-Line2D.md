# Line2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Line2D.xml)

Двумерная полилиния, которую при желании можно текстурировать.

Этот узел рисует 2D-полилинию, т. е. фигуру, состоящую из нескольких точек, соединенных сегментами. [Line2D](type-Line2D.md) не является математической полилинией, т. е. сегменты не бесконечно тонкие. Он предназначен для рендеринга и может быть окрашен и опционально текстурирован.
**Предупреждение:** Некоторые конфигурации может быть невозможно нарисовать красиво, например, очень острые углы. В таких ситуациях узел использует резервную логику рисования, чтобы выглядеть прилично.
**Примечание:** [Line2D](type-Line2D.md) рисуется с использованием 2D-сетки.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Matrix Transform Demo](https://godotengine.org/asset-library/asset/2787)
- [2.5D Game Demo](https://godotengine.org/asset-library/asset/2783)

## Методы

<a id="entry-3670bd8def51a0"></a>

### `add_point(position: Vector2, index: int = -1) → void`

[line_2d.cpp, строка 152](../source/scene/81ece7a9275528.html#f16)

Добавляет точку с указанным `position` относительно собственного положения полилинии. Если `index` не указан, новая точка будет добавлена в конец массива точек.
Если указан `index`, новая точка вставляется перед существующей точкой, идентифицированной индексом `index`. Индексы точек после новой точки увеличиваются на 1. Предоставленный `index` не должен превышать количество существующих точек в полилинии. См. `get_point_count`.

<a id="entry-28d8a47e960019"></a>

### `clear_points() → void`

[line_2d.cpp, строка 144](../source/scene/81ece7a9275528.html#f15)

Удаляет все точки из полилинии, делая ее пустой.

<a id="entry-2343ebf51d6402"></a>

### `get_point_count() → int`

[line_2d.cpp, строка 140](../source/scene/81ece7a9275528.html#f14)

Модификаторы `const`

Возвращает количество точек в полилинии.

<a id="entry-4f0d881727e0f6"></a>

### `get_point_position(index: int) → Vector2`

[line_2d.cpp, строка 135](../source/scene/81ece7a9275528.html#f13)

Модификаторы `const`

Возвращает положение точки с индексом `index`.

<a id="entry-a20db65149d007"></a>

### `remove_point(index: int) → void`

[line_2d.cpp, строка 161](../source/scene/81ece7a9275528.html#f17)

Удаляет точку с индексом `index` из полилинии.

<a id="entry-042c5a7dc2e838"></a>

### `set_point_position(index: int, position: Vector2) → void`

[line_2d.cpp, строка 129](../source/scene/81ece7a9275528.html#f12)

Заменяет позицию точки с указанным `index` на предоставленную `position`.

## Свойства

<a id="entry-c0a8937e4628f1"></a>

### `antialiased`

Тип `bool` · Запись `set_antialiased` · Чтение `get_antialiased` · По умолчанию `false`

Если `true`, граница полилинии будет сглажена.
**Примечание:** [Line2D](type-Line2D.md) не ускоряется пакетированием при сглаживании.

<a id="entry-34df7e91ef8cde"></a>

### `begin_cap_mode`

Тип `int` · Запись `set_begin_cap_mode` · Чтение `get_begin_cap_mode` · Перечисление `Line2D.LineCapMode` · По умолчанию `0`

Стиль начала полилинии, если `closed` равен `false`.

<a id="entry-8d8c6a3c521b8c"></a>

### `closed`

Тип `bool` · Запись `set_closed` · Чтение `is_closed` · По умолчанию `false`

Если `true` и полилиния имеет более 2 точек, последняя точка и первая будут соединены сегментом.
**Примечание:** Форма замыкающего сегмента не гарантируется бесшовной, если указан `width_curve`.
**Примечание:** Стык между замыкающим сегментом и первым сегментом рисуется первым, и он выбирает `gradient` и `width_curve` в начале. Это деталь реализации, которая может измениться в будущей версии.

<a id="entry-1cbdcf1af27ad0"></a>

### `default_color`

Тип `Color` · Запись `set_default_color` · Чтение `get_default_color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет полилинии. Не будет использоваться, если задан градиент.

<a id="entry-097561841c54ea"></a>

### `end_cap_mode`

Тип `int` · Запись `set_end_cap_mode` · Чтение `get_end_cap_mode` · Перечисление `Line2D.LineCapMode` · По умолчанию `0`

Стиль окончания полилинии, если `closed` равен `false`.

<a id="entry-5e56ff836f8eb9"></a>

### `gradient`

Тип `Gradient` · Запись `set_gradient` · Чтение `get_gradient`

Градиент рисуется по всей линии от начала до конца. `default_color` не будет использоваться, если это свойство установлено.

<a id="entry-2f1e17a97c568e"></a>

### `joint_mode`

Тип `int` · Запись `set_joint_mode` · Чтение `get_joint_mode` · Перечисление `Line2D.LineJointMode` · По умолчанию `0`

Стиль соединений между сегментами полилинии.

<a id="entry-e394d233cbc828"></a>

### `points`

Тип `PackedVector2Array` · Запись `set_points` · Чтение `get_points` · По умолчанию `PackedVector2Array()`

Точки полилинии, интерпретированные в локальных 2D-координатах. Сегменты рисуются между соседними точками в этом массиве.

<a id="entry-9272653005b51f"></a>

### `round_precision`

Тип `int` · Запись `set_round_precision` · Чтение `get_round_precision` · По умолчанию `8`

Гладкость, используемая для закругленных соединений и крышек. Более высокие значения приводят к более гладким углам, но более требовательны к визуализации и обновлению.

<a id="entry-2713f7faa1cad3"></a>

### `sharp_limit`

Тип `float` · Запись `set_sharp_limit` · Чтение `get_sharp_limit` · По умолчанию `2.0`

Определяет предел скоса полилинии. Обычно, когда `joint_mode` установлен на `LINE_JOINT_SHARP`, острые углы возвращаются к использованию логики соединений `LINE_JOINT_BEVEL` для предотвращения слишком длинных скосов. Более высокие значения этого свойства означают, что возврат к скошенному соединению произойдет при более острых углах.

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

Текстура, используемая для полилинии. Использует `texture_mode` для стиля рисования.

<a id="entry-24949b12e54021"></a>

### `texture_mode`

Тип `int` · Запись `set_texture_mode` · Чтение `get_texture_mode` · Перечисление `Line2D.LineTextureMode` · По умолчанию `0`

Стиль для визуализации `texture` полилинии.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `float` · Запись `set_width` · Чтение `get_width` · По умолчанию `10.0`

Ширина полилинии.

<a id="entry-4b3eadb2781054"></a>

### `width_curve`

Тип `Curve` · Запись `set_curve` · Чтение `get_curve`

Кривая ширины полилинии. Ширина полилинии по ее длине будет эквивалентна значению кривой ширины по ее домену. Кривая ширины должна быть единицей [Curve](type-Curve.md).

## Константы и перечисления

<a id="entry-f62de9882d98f5"></a>

### `LINE_JOINT_SHARP`

Значение `0` · Перечисление `LineJointMode`

Делает сочленения полилинии заостренными, соединяя стороны двух сегментов, удлиняя их до пересечения. Если вращение сочленения слишком велико (на основе `sharp_limit`), сочленение возвращается к `LINE_JOINT_BEVEL`, чтобы предотвратить слишком длинные скосы.

<a id="entry-4470de764f4a95"></a>

### `LINE_JOINT_BEVEL`

Значение `1` · Перечисление `LineJointMode`

Делает стыки полилинии скошенными/скошенными, соединяя стороны двух сегментов простой линией.

<a id="entry-296fe42c763266"></a>

### `LINE_JOINT_ROUND`

Значение `2` · Перечисление `LineJointMode`

Делает стыки полилинии скругленными, соединяя стороны двух сегментов дугой. Детализация этой дуги зависит от `round_precision`.

<a id="entry-a7c7cb809596fa"></a>

### `LINE_CAP_NONE`

Значение `0` · Перечисление `LineCapMode`

Не рисует линию.

<a id="entry-404f2d76c331b7"></a>

### `LINE_CAP_BOX`

Значение `1` · Перечисление `LineCapMode`

Рисует окончание линии в виде прямоугольника, слегка расширяя первый/последний сегмент.

<a id="entry-c5513c46100313"></a>

### `LINE_CAP_ROUND`

Значение `2` · Перечисление `LineCapMode`

Рисует окончание линии в виде полукруга, прикрепленного к первому/последнему сегменту.

<a id="entry-1b13223e6cf559"></a>

### `LINE_TEXTURE_NONE`

Значение `0` · Перечисление `LineTextureMode`

Берет левые пиксели текстуры и визуализирует их по всей полилинии.

<a id="entry-e8dade12eb9062"></a>

### `LINE_TEXTURE_TILE`

Значение `1` · Перечисление `LineTextureMode`

Размещает текстуру на полилинии. `CanvasItem.texture_repeat` узла [Line2D](type-Line2D.md) должен быть `CanvasItem.TEXTURE_REPEAT_ENABLED` или `CanvasItem.TEXTURE_REPEAT_MIRROR` для правильной работы.

<a id="entry-2aae0d03934841"></a>

### `LINE_TEXTURE_STRETCH`

Значение `2` · Перечисление `LineTextureMode`

Растягивает текстуру по полилинии. `CanvasItem.texture_repeat` узла [Line2D](type-Line2D.md) должен быть `CanvasItem.TEXTURE_REPEAT_DISABLED` для достижения наилучших результатов.

## Дополнительные методы в дампе Windows

<a id="entry-3af88e8b4bde0b"></a>

### `set_points(points: PackedVector2Array) → void`

[line_2d.cpp, строка 81](../source/scene/81ece7a9275528.html#f4)

Записывает значение свойства `points`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eca6c915353760"></a>

### `get_points() → PackedVector2Array`

[line_2d.cpp, строка 125](../source/scene/81ece7a9275528.html#f11)

Возвращает значение свойства `points`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d204b5cf28cf25"></a>

### `set_closed(closed: bool) → void`

[line_2d.cpp, строка 86](../source/scene/81ece7a9275528.html#f5)

Записывает значение свойства `closed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6bff07b25121a8"></a>

### `is_closed() → bool`

[line_2d.cpp, строка 91](../source/scene/81ece7a9275528.html#f6)

Возвращает значение свойства `closed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d363c3d6a914ec"></a>

### `set_width(width: float) → void`

[line_2d.cpp, строка 95](../source/scene/81ece7a9275528.html#f7)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d5e533722fa77"></a>

### `get_width() → float`

[line_2d.cpp, строка 103](../source/scene/81ece7a9275528.html#f8)

Возвращает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3633276b1e1590"></a>

### `set_curve(curve: Curve) → void`

[line_2d.cpp, строка 107](../source/scene/81ece7a9275528.html#f9)

Записывает значение свойства `width_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-386196df1db96d"></a>

### `get_curve() → Curve`

[line_2d.cpp, строка 121](../source/scene/81ece7a9275528.html#f10)

Возвращает значение свойства `width_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2870ebc56d1d12"></a>

### `set_default_color(color: Color) → void`

[line_2d.cpp, строка 166](../source/scene/81ece7a9275528.html#f18)

Записывает значение свойства `default_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba77a80893d16c"></a>

### `get_default_color() → Color`

[line_2d.cpp, строка 171](../source/scene/81ece7a9275528.html#f19)

Возвращает значение свойства `default_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e67fb62cb5ff04"></a>

### `set_gradient(color: Gradient) → void`

[line_2d.cpp, строка 175](../source/scene/81ece7a9275528.html#f20)

Записывает значение свойства `gradient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1226d50aef0564"></a>

### `get_gradient() → Gradient`

[line_2d.cpp, строка 189](../source/scene/81ece7a9275528.html#f21)

Возвращает значение свойства `gradient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[line_2d.cpp, строка 193](../source/scene/81ece7a9275528.html#f22)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[line_2d.cpp, строка 198](../source/scene/81ece7a9275528.html#f23)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0f8379d44c8885"></a>

### `set_texture_mode(mode: enum::Line2D.LineTextureMode) → void`

[line_2d.cpp, строка 202](../source/scene/81ece7a9275528.html#f24)

Записывает значение свойства `texture_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e0f284132bc17"></a>

### `get_texture_mode() → enum::Line2D.LineTextureMode`

[line_2d.cpp, строка 207](../source/scene/81ece7a9275528.html#f25)

Возвращает значение свойства `texture_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06be8c5164e999"></a>

### `set_joint_mode(mode: enum::Line2D.LineJointMode) → void`

[line_2d.cpp, строка 211](../source/scene/81ece7a9275528.html#f26)

Записывает значение свойства `joint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dea20051a4eb32"></a>

### `get_joint_mode() → enum::Line2D.LineJointMode`

[line_2d.cpp, строка 216](../source/scene/81ece7a9275528.html#f27)

Возвращает значение свойства `joint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bacbf5f88f8c50"></a>

### `set_begin_cap_mode(mode: enum::Line2D.LineCapMode) → void`

[line_2d.cpp, строка 220](../source/scene/81ece7a9275528.html#f28)

Записывает значение свойства `begin_cap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bac0b04717085e"></a>

### `get_begin_cap_mode() → enum::Line2D.LineCapMode`

[line_2d.cpp, строка 225](../source/scene/81ece7a9275528.html#f29)

Возвращает значение свойства `begin_cap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dabbbe8ca25b7e"></a>

### `set_end_cap_mode(mode: enum::Line2D.LineCapMode) → void`

[line_2d.cpp, строка 229](../source/scene/81ece7a9275528.html#f30)

Записывает значение свойства `end_cap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1ca8a3138d463"></a>

### `get_end_cap_mode() → enum::Line2D.LineCapMode`

[line_2d.cpp, строка 234](../source/scene/81ece7a9275528.html#f31)

Возвращает значение свойства `end_cap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b0c9d6631bb377"></a>

### `set_sharp_limit(limit: float) → void`

[line_2d.cpp, строка 246](../source/scene/81ece7a9275528.html#f33)

Записывает значение свойства `sharp_limit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-573cfeb05d9032"></a>

### `get_sharp_limit() → float`

[line_2d.cpp, строка 254](../source/scene/81ece7a9275528.html#f34)

Возвращает значение свойства `sharp_limit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-abe0b683b7ed0e"></a>

### `set_round_precision(precision: int) → void`

[line_2d.cpp, строка 258](../source/scene/81ece7a9275528.html#f35)

Записывает значение свойства `round_precision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d754ffc2d3c2c"></a>

### `get_round_precision() → int`

[line_2d.cpp, строка 263](../source/scene/81ece7a9275528.html#f36)

Возвращает значение свойства `round_precision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12b86b6b775095"></a>

### `set_antialiased(antialiased: bool) → void`

[line_2d.cpp, строка 267](../source/scene/81ece7a9275528.html#f37)

Записывает значение свойства `antialiased`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9f48727ca62a0"></a>

### `get_antialiased() → bool`

[line_2d.cpp, строка 272](../source/scene/81ece7a9275528.html#f38)

Возвращает значение свойства `antialiased`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/line_2d.cpp](../source/scene/81ece7a9275528.html)
