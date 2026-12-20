# Label

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Label.xml)

Элемент управления для отображения простого текста.

Элемент управления для отображения обычного текста. Он позволяет управлять горизонтальным и вертикальным выравниванием и может переносить текст внутри ограничивающего прямоугольника узла. Он не поддерживает жирный шрифт, курсив или другие форматированные текстовые элементы. Для этого используйте [RichTextLabel](type-RichTextLabel.md).
**Примечание:** Один узел Label не предназначен для отображения больших объемов текста. Для отображения больших объемов текста в одном узле рассмотрите возможность использования [RichTextLabel](type-RichTextLabel.md), поскольку он поддерживает такие функции, как встроенная полоса прокрутки и многопоточность. [RichTextLabel](type-RichTextLabel.md) обычно работает лучше при отображении больших объемов текста (несколько страниц или более).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)

## Методы

<a id="entry-a0d1f69926523f"></a>

### `get_character_bounds(pos: int) → Rect2`

[label.cpp, строка 927](../source/scene/7d292db5ab9e4c.html#f22)

Модификаторы `const`

Возвращает ограничивающий прямоугольник символа в позиции `pos` в локальной системе координат метки. Если символ является невизуальным символом или `pos` находится за пределами допустимого диапазона, возвращается пустой [Rect2](type-Rect2.md). Если символ является частью составной графемы, возвращается ограничивающий прямоугольник всей графемы.

<a id="entry-c0a04c25f1fbde"></a>

### `get_line_count() → int`

[label.cpp, строка 1045](../source/scene/7d292db5ab9e4c.html#f26)

Модификаторы `const`

Возвращает количество строк текста в метке.

<a id="entry-753dffd82f2d6a"></a>

### `get_line_height(line: int = -1) → int`

[label.cpp, строка 117](../source/scene/7d292db5ab9e4c.html#f8)

Модификаторы `const`

Возвращает высоту строки `line`.
Если `line` установлен в `-1`, возвращает наибольшую высоту строки.
Если строк нет, возвращает размер шрифта в пикселях.

<a id="entry-929982940d5203"></a>

### `get_total_character_count() → int`

[label.cpp, строка 1425](../source/scene/7d292db5ab9e4c.html#f66)

Модификаторы `const`

Возвращает общее количество печатных символов в тексте (без учета пробелов и символов новой строки).

<a id="entry-aa228498850c49"></a>

### `get_visible_line_count() → int`

[label.cpp, строка 1054](../source/scene/7d292db5ab9e4c.html#f27)

Модификаторы `const`

Возвращает количество показанных строк. Полезно, если высота [Label](type-Label.md)-ов в данный момент не может отображать все строки.

## Свойства

<a id="entry-0cf5b539fb4199"></a>

### `autowrap_mode`

Тип `int` · Запись `set_autowrap_mode` · Чтение `get_autowrap_mode` · Перечисление `TextServer.AutowrapMode` · По умолчанию `0`

Если установлено значение, отличное от `TextServer.AUTOWRAP_OFF`, текст переносится внутри ограничивающего прямоугольника узла. При изменении размера узла его высота автоматически изменится, чтобы отобразить весь текст.
**Примечание:** Для корректной работы Label'ов с включенным автоматическим переносом текста необходимо задать пользовательскую максимальную ширину, либо с помощью собственного параметра `Control.custom_maximum_size` лейбла, либо в результате распространения максимального размера от родительского элемента управления с включенным параметром `Control.propagate_maximum_size`.

<a id="entry-ab9339285c0ddd"></a>

### `autowrap_trim_flags`

Тип `int` · Запись `set_autowrap_trim_flags` · Чтение `get_autowrap_trim_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true` · По умолчанию `192`

Флаги обрезки пространства автопереноса. См. `TextServer.BREAK_TRIM_START_EDGE_SPACES` и `TextServer.BREAK_TRIM_END_EDGE_SPACES` для получения дополнительной информации.

<a id="entry-3532a2c3a59806"></a>

### `clip_text`

Тип `bool` · Запись `set_clip_text` · Чтение `is_clipping_text` · По умолчанию `false`

Если `true`, метка отображает только тот текст, который помещается внутри ее ограничивающего прямоугольника, и обрезает текст по горизонтали.

<a id="entry-3f3dc589fc0d1f"></a>

### `ellipsis_char`

Тип `String` · Запись `set_ellipsis_char` · Чтение `get_ellipsis_char` · По умолчанию `"…"`

Символ многоточия, используемый для обрезки текста.

<a id="entry-e2e9d3268380e2"></a>

### `horizontal_alignment`

Тип `int` · Запись `set_horizontal_alignment` · Чтение `get_horizontal_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Управляет горизонтальным выравниванием текста. Поддерживает выравнивание по левому краю, по центру, по правому краю и заполнение (также известное как выравнивание по ширине).

<a id="entry-320cca7f3c7f59"></a>

### `justification_flags`

Тип `int` · Запись `set_justification_flags` · Чтение `get_justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true` · По умолчанию `163`

Правила выравнивания заливки линий.

<a id="entry-0f2de363f81bfe"></a>

### `label_settings`

Тип `LabelSettings` · Запись `set_label_settings` · Чтение `get_label_settings`

Ресурс [LabelSettings](type-LabelSettings.md), который может быть общим для нескольких узлов [Label](type-Label.md). Имеет приоритет над свойствами темы.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-162cfab5c45ba3"></a>

### `lines_skipped`

Тип `int` · Запись `set_lines_skipped` · Чтение `get_lines_skipped` · По умолчанию `0`

Количество проигнорированных и неотображаемых строк с начала значения `text`.

<a id="entry-26d5b274e16fd7"></a>

### `max_lines_visible`

Тип `int` · Запись `set_max_lines_visible` · Чтение `get_max_lines_visible` · По умолчанию `-1`

Ограничивает количество строк текста, отображаемых узлом на экране.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Label.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-f2f68b3f1ac32a"></a>

### `paragraph_separator`

Тип `String` · Запись `set_paragraph_separator` · Чтение `get_paragraph_separator` · По умолчанию `"\\n"`

Строка, используемая как разделитель абзацев. Каждый абзац обрабатывается независимо, в своем собственном контексте BiDi.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `4`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Label.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-7e0bd36a6849d9"></a>

### `structured_text_bidi_override`

Тип `int` · Запись `set_structured_text_bidi_override` · Чтение `get_structured_text_bidi_override` · Перечисление `TextServer.StructuredTextParser` · По умолчанию `0`

Установите переопределение алгоритма BiDi для структурированного текста.

<a id="entry-01c76e8b24592c"></a>

### `structured_text_bidi_override_options`

Тип `Array` · Запись `set_structured_text_bidi_override_options` · Чтение `get_structured_text_bidi_override_options` · По умолчанию `[]`

Установите дополнительные параметры для переопределения BiDi.

<a id="entry-385596be9c7c3a"></a>

### `tab_stops`

Тип `PackedFloat32Array` · Запись `set_tab_stops` · Чтение `get_tab_stops` · По умолчанию `PackedFloat32Array()`

Выравнивает текст по указанным позициям табуляции.

<a id="entry-567ed06344a635"></a>

### `text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Текст для отображения на экране.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания базового текста.

<a id="entry-1bfe8fae2e73cd"></a>

### `text_overrun_behavior`

Тип `int` · Запись `set_text_overrun_behavior` · Чтение `get_text_overrun_behavior` · Перечисление `TextServer.OverrunBehavior` · По умолчанию `0`

Поведение обрезки, когда текст выходит за пределы ограничивающего прямоугольника узла.

<a id="entry-d1e6eee36b5fcd"></a>

### `uppercase`

Тип `bool` · Запись `set_uppercase` · Чтение `is_uppercase` · По умолчанию `false`

Если `true`, весь текст отображается в ЗАГЛАВНОМ регистре.

<a id="entry-209b379f36591c"></a>

### `vertical_alignment`

Тип `int` · Запись `set_vertical_alignment` · Чтение `get_vertical_alignment` · Перечисление `VerticalAlignment` · По умолчанию `0`

Управляет вертикальным выравниванием текста. Поддерживает верх, центр, низ и заполнение.

<a id="entry-d0ac8b9967e2d7"></a>

### `visible_characters`

Тип `int` · Запись `set_visible_characters` · Чтение `get_visible_characters` · По умолчанию `-1`

Количество отображаемых символов. Если задано значение `-1`, отображаются все символы. Это может быть полезно при анимации текста, появляющегося в диалоговом окне.
**Примечание:** Установка этого свойства соответствующим образом обновляет `visible_ratio`.
**Примечание:** Символы считаются кодовыми точками Unicode. Одна видимая графема может содержать несколько кодовых точек (например, некоторые эмодзи используют три кодовые точки). Одна кодовая точка может содержать два символа UTF-16, которые используются в строках C#.

<a id="entry-429bee54f01188"></a>

### `visible_characters_behavior`

Тип `int` · Запись `set_visible_characters_behavior` · Чтение `get_visible_characters_behavior` · Перечисление `TextServer.VisibleCharactersBehavior` · По умолчанию `0`

Поведение обрезки, когда задано `visible_characters` или `visible_ratio`.

<a id="entry-cc3f93bacb4da6"></a>

### `visible_ratio`

Тип `float` · Запись `set_visible_ratio` · Чтение `get_visible_ratio` · По умолчанию `1.0`

Доля символов для отображения относительно общего числа символов (см. `get_total_character_count`). Если установлено значение `1.0`, отображаются все символы. Если установлено значение `0.5`, отображается только половина символов. Это может быть полезно при анимации текста, появляющегося в диалоговом окне.
**Примечание:** Установка этого свойства соответствующим образом обновляет `visible_characters`.

## Элементы темы

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) [Label](type-Label.md) текста по умолчанию.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Цвет контура текста.

<a id="entry-a903a9e2de4d3c"></a>

### `font_shadow_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

[Color](type-Color.md) эффекта тени текста.

<a id="entry-c6bf9397faa944"></a>

### `line_spacing`

Категория темы `constant` · Тип `int` · По умолчанию `3`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* раза больше значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.
**Примечание:** Не рекомендуется использовать значение, превышающее половину размера шрифта, так как в этом случае контур шрифта может не полностью закрыться.

<a id="entry-0d0e0657bbf887"></a>

### `paragraph_spacing`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Вертикальный интервал между абзацами. Добавляется поверх `line_spacing`.

<a id="entry-fa7b089507cc40"></a>

### `shadow_offset_x`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Горизонтальное смещение тени текста.

<a id="entry-98f0f466819d9b"></a>

### `shadow_offset_y`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Вертикальное смещение тени текста.

<a id="entry-673653fd3c272e"></a>

### `shadow_outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Размер контура тени.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md), используемый для текста [Label](type-Label.md)-ов.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста [Label](type-Label.md)-ов.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда фокус находится на [Label](type-Label.md) (при использовании со вспомогательными приложениями).

<a id="entry-d8f4515963973b"></a>

### `normal`

Категория темы `style` · Тип `StyleBox`

Фон [StyleBox](type-StyleBox.md) для [Label](type-Label.md).

## Дополнительные методы в дампе Windows

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[label.cpp, строка 1096](../source/scene/7d292db5ab9e4c.html#f28)

Записывает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[label.cpp, строка 1112](../source/scene/7d292db5ab9e4c.html#f29)

Возвращает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb4aeed2b01838"></a>

### `set_vertical_alignment(alignment: enum::VerticalAlignment) → void`

[label.cpp, строка 1116](../source/scene/7d292db5ab9e4c.html#f30)

Записывает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34fe9fb4fb9e88"></a>

### `get_vertical_alignment() → enum::VerticalAlignment`

[label.cpp, строка 1127](../source/scene/7d292db5ab9e4c.html#f31)

Возвращает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[label.cpp, строка 1131](../source/scene/7d292db5ab9e4c.html#f32)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[label.cpp, строка 1331](../source/scene/7d292db5ab9e4c.html#f55)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-627e1d17ba2498"></a>

### `set_label_settings(settings: LabelSettings) → void`

[label.cpp, строка 1168](../source/scene/7d292db5ab9e4c.html#f35)

Записывает значение свойства `label_settings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-797911b7c6d12a"></a>

### `get_label_settings() → LabelSettings`

[label.cpp, строка 1182](../source/scene/7d292db5ab9e4c.html#f36)

Возвращает значение свойства `label_settings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[label.cpp, строка 1186](../source/scene/7d292db5ab9e4c.html#f37)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[label.cpp, строка 1227](../source/scene/7d292db5ab9e4c.html#f42)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[label.cpp, строка 1231](../source/scene/7d292db5ab9e4c.html#f43)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[label.cpp, строка 1241](../source/scene/7d292db5ab9e4c.html#f44)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-919fa734c29e72"></a>

### `set_paragraph_separator(paragraph_separator: String) → void`

[label.cpp, строка 1245](../source/scene/7d292db5ab9e4c.html#f45)

Записывает значение свойства `paragraph_separator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-164cf57f0c05d0"></a>

### `get_paragraph_separator() → String`

[label.cpp, строка 1254](../source/scene/7d292db5ab9e4c.html#f46)

Возвращает значение свойства `paragraph_separator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2438df6398ed0c"></a>

### `set_autowrap_mode(autowrap_mode: enum::TextServer.AutowrapMode) → void`

[label.cpp, строка 41](../source/scene/7d292db5ab9e4c.html#f0)

Записывает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-077be92a7e589c"></a>

### `get_autowrap_mode() → enum::TextServer.AutowrapMode`

[label.cpp, строка 59](../source/scene/7d292db5ab9e4c.html#f1)

Возвращает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa2b4aac1a3cf4"></a>

### `set_autowrap_trim_flags(autowrap_trim_flags: bitfield::TextServer.LineBreakFlag) → void`

[label.cpp, строка 63](../source/scene/7d292db5ab9e4c.html#f2)

Записывает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-188db917ff5e0d"></a>

### `get_autowrap_trim_flags() → bitfield::TextServer.LineBreakFlag`

[label.cpp, строка 81](../source/scene/7d292db5ab9e4c.html#f3)

Возвращает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8374b5f4e10111"></a>

### `set_justification_flags(justification_flags: bitfield::TextServer.JustificationFlag) → void`

[label.cpp, строка 85](../source/scene/7d292db5ab9e4c.html#f4)

Записывает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5f05c17aee137"></a>

### `get_justification_flags() → bitfield::TextServer.JustificationFlag`

[label.cpp, строка 97](../source/scene/7d292db5ab9e4c.html#f5)

Возвращает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51ae9ae75c3814"></a>

### `set_clip_text(enable: bool) → void`

[label.cpp, строка 1258](../source/scene/7d292db5ab9e4c.html#f47)

Записывает значение свойства `clip_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd1dbd7b9885fc"></a>

### `is_clipping_text() → bool`

[label.cpp, строка 1269](../source/scene/7d292db5ab9e4c.html#f48)

Возвращает значение свойства `clip_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d2d1487b550c2e"></a>

### `set_tab_stops(tab_stops: PackedFloat32Array) → void`

[label.cpp, строка 1273](../source/scene/7d292db5ab9e4c.html#f49)

Записывает значение свойства `tab_stops`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d8d6cde69a6c94"></a>

### `get_tab_stops() → PackedFloat32Array`

[label.cpp, строка 1283](../source/scene/7d292db5ab9e4c.html#f50)

Возвращает значение свойства `tab_stops`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-580b2ea613181d"></a>

### `set_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[label.cpp, строка 1287](../source/scene/7d292db5ab9e4c.html#f51)

Записывает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4967d8c85ff72b"></a>

### `get_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[label.cpp, строка 1303](../source/scene/7d292db5ab9e4c.html#f52)

Возвращает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20f673b698b786"></a>

### `set_ellipsis_char(char: String) → void`

[label.cpp, строка 1307](../source/scene/7d292db5ab9e4c.html#f53)

Записывает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0e8990a885603"></a>

### `get_ellipsis_char() → String`

[label.cpp, строка 1327](../source/scene/7d292db5ab9e4c.html#f54)

Возвращает значение свойства `ellipsis_char`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c88b751fb589e"></a>

### `set_uppercase(enable: bool) → void`

[label.cpp, строка 101](../source/scene/7d292db5ab9e4c.html#f6)

Записывает значение свойства `uppercase`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d89822f953848"></a>

### `is_uppercase() → bool`

[label.cpp, строка 113](../source/scene/7d292db5ab9e4c.html#f7)

Возвращает значение свойства `uppercase`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-785b8f698b4c98"></a>

### `set_visible_characters(amount: int) → void`

[label.cpp, строка 1335](../source/scene/7d292db5ab9e4c.html#f56)

Записывает значение свойства `visible_characters`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d8f685ff72eb1"></a>

### `get_visible_characters() → int`

[label.cpp, строка 1351](../source/scene/7d292db5ab9e4c.html#f57)

Возвращает значение свойства `visible_characters`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cea5a444238971"></a>

### `get_visible_characters_behavior() → enum::TextServer.VisibleCharactersBehavior`

[label.cpp, строка 1380](../source/scene/7d292db5ab9e4c.html#f60)

Возвращает значение свойства `visible_characters_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d3f8beb0b6933"></a>

### `set_visible_characters_behavior(behavior: enum::TextServer.VisibleCharactersBehavior) → void`

[label.cpp, строка 1384](../source/scene/7d292db5ab9e4c.html#f61)

Записывает значение свойства `visible_characters_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59d0603555666e"></a>

### `set_visible_ratio(ratio: float) → void`

[label.cpp, строка 1355](../source/scene/7d292db5ab9e4c.html#f58)

Записывает значение свойства `visible_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d100144af649db"></a>

### `get_visible_ratio() → float`

[label.cpp, строка 1376](../source/scene/7d292db5ab9e4c.html#f59)

Возвращает значение свойства `visible_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e884e9b26783bb"></a>

### `set_lines_skipped(lines_skipped: int) → void`

[label.cpp, строка 1395](../source/scene/7d292db5ab9e4c.html#f62)

Записывает значение свойства `lines_skipped`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-81061c8e826216"></a>

### `get_lines_skipped() → int`

[label.cpp, строка 1407](../source/scene/7d292db5ab9e4c.html#f63)

Возвращает значение свойства `lines_skipped`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9fe114f26ebe03"></a>

### `set_max_lines_visible(lines_visible: int) → void`

[label.cpp, строка 1411](../source/scene/7d292db5ab9e4c.html#f64)

Записывает значение свойства `max_lines_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f6bd471f42abc"></a>

### `get_max_lines_visible() → int`

[label.cpp, строка 1421](../source/scene/7d292db5ab9e4c.html#f65)

Возвращает значение свойства `max_lines_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[label.cpp, строка 1197](../source/scene/7d292db5ab9e4c.html#f38)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[label.cpp, строка 1207](../source/scene/7d292db5ab9e4c.html#f39)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[label.cpp, строка 1211](../source/scene/7d292db5ab9e4c.html#f40)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[label.cpp, строка 1223](../source/scene/7d292db5ab9e4c.html#f41)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/label.cpp](../source/scene/7d292db5ab9e4c.html)
- [scene/gui/label.h](../source/scene/5ba5829c8a28a9.html)
