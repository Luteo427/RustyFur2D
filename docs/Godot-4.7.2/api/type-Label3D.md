# Label3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Label3D.xml)

Узел для отображения простого текста в 3D-пространстве.

Узел для отображения обычного текста в 3D-пространстве. Регулируя различные свойства этого узла, вы можете настроить такие вещи, как внешний вид текста и то, всегда ли он обращен к камере.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [3D text](../manual/tutorials/3d/3d_text.html)

## Методы

<a id="entry-cf1ee63b197ae3"></a>

### `generate_triangle_mesh() → TriangleMesh`

[label_3d.cpp, строка 250](../source/scene/6c5c80baf261e1.html#f6)

Модификаторы `const`

Возвращает [TriangleMesh](type-TriangleMesh.md) с вершинами метки, соответствующими ее текущей конфигурации (например, ее `pixel_size`).

<a id="entry-da9fe4858c0a1a"></a>

### `get_draw_flag(flag: int) → bool`

[label_3d.cpp, строка 997](../source/scene/6c5c80baf261e1.html#f56)

Модификаторы `const`

Аргумент `flag` · Перечисление `Label3D.DrawFlags`

Возвращает значение указанного флага.

<a id="entry-bf72dd0d59f605"></a>

### `set_draw_flag(flag: int, enabled: bool) → void`

[label_3d.cpp, строка 989](../source/scene/6c5c80baf261e1.html#f55)

Аргумент `flag` · Перечисление `Label3D.DrawFlags`

Если `true`, указанный `flag` будет включен.

## Свойства

<a id="entry-2ed0d0f92bbff3"></a>

### `alpha_antialiasing_edge`

Тип `float` · Запись `set_alpha_antialiasing_edge` · Чтение `get_alpha_antialiasing_edge` · По умолчанию `0.0`

Порог, при котором к альфа-каналу будет применено сглаживание.

<a id="entry-0ff8fda7eb12ec"></a>

### `alpha_antialiasing_mode`

Тип `int` · Запись `set_alpha_antialiasing` · Чтение `get_alpha_antialiasing` · Перечисление `BaseMaterial3D.AlphaAntiAliasing` · По умолчанию `0`

Тип применяемого альфа-сглаживания.

<a id="entry-a4d79966f02e38"></a>

### `alpha_cut`

Тип `int` · Запись `set_alpha_cut_mode` · Чтение `get_alpha_cut_mode` · Перечисление `Label3D.AlphaCutMode` · По умолчанию `0`

Режим альфа-резки, используемый для спрайта.

<a id="entry-b3e066b2317974"></a>

### `alpha_hash_scale`

Тип `float` · Запись `set_alpha_hash_scale` · Чтение `get_alpha_hash_scale` · По умолчанию `1.0`

Масштаб хеширования для Alpha Hash. Рекомендуемые значения между `0` и `2`.

<a id="entry-5e3c75b3561623"></a>

### `alpha_scissor_threshold`

Тип `float` · Запись `set_alpha_scissor_threshold` · Чтение `get_alpha_scissor_threshold` · По умолчанию `0.5`

Порог, при котором альфа-ножницы будут отбрасывать значения.

<a id="entry-0cf5b539fb4199"></a>

### `autowrap_mode`

Тип `int` · Запись `set_autowrap_mode` · Чтение `get_autowrap_mode` · Перечисление `TextServer.AutowrapMode` · По умолчанию `0`

Если установлено значение, отличное от `TextServer.AUTOWRAP_OFF`, текст будет заключен в ограничивающий прямоугольник узла. Если изменить размер узла, он автоматически изменит свою высоту, чтобы показать весь текст.

<a id="entry-ab9339285c0ddd"></a>

### `autowrap_trim_flags`

Тип `int` · Запись `set_autowrap_trim_flags` · Чтение `get_autowrap_trim_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true` · По умолчанию `192`

Флаги обрезки пространства автопереноса. См. `TextServer.BREAK_TRIM_START_EDGE_SPACES` и `TextServer.BREAK_TRIM_END_EDGE_SPACES` для получения дополнительной информации.

<a id="entry-1702be2312f0ca"></a>

### `billboard`

Тип `int` · Запись `set_billboard_mode` · Чтение `get_billboard_mode` · Перечисление `BaseMaterial3D.BillboardMode` · По умолчанию `0`

Режим billboard, используемый для метки.

<a id="entry-97b0a13bdc15ca"></a>

### `cast_shadow`

Тип `int` · Запись `set_cast_shadows_setting` · Чтение `get_cast_shadows_setting` · Переопределяет `GeometryInstance3D` · Перечисление `GeometryInstance3D.ShadowCastingSetting` · По умолчанию `0`

Свойство унаследовано от [GeometryInstance3D](type-GeometryInstance3D.md). Здесь приведено значение для Label3D.

Режим, используемый для отбрасывания теней в данном случае.

<a id="entry-0f6a7c1f27c397"></a>

### `double_sided`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `true`

Если `true`, текст также виден сзади, если `false`, он невидим, если смотреть на него сзади.

<a id="entry-0f77089e44c51d"></a>

### `fixed_size`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `false`

Если `true`, label отображается при одинаковом размере независимо от расстояния. Размер метки на экране такой же, как если бы камера была `1.0` вдали от происхождения метки, независимо от фактического расстояния от камеры. Поле вида [Camera3D](type-Camera3D.md) (или `Camera3D.size`, когда в режиме orthogonal/frustum) все еще влияет на размер, на котором нарисована label.

<a id="entry-2d84a3a9ce5a47"></a>

### `font`

Тип `Font` · Запись `set_font` · Чтение `get_font`

Конфигурация шрифта, используемая для отображения текста.

<a id="entry-3484ccec4da677"></a>

### `font_size`

Тип `int` · Запись `set_font_size` · Чтение `get_font_size` · По умолчанию `32`

Размер шрифта текста [Label3D](type-Label3D.md)-ов. Чтобы шрифт выглядел более детализированным при близком рассмотрении, увеличьте `font_size` и одновременно уменьшите `pixel_size`.
Более высокие размеры шрифта требуют больше времени для отрисовки новых символов, что может привести к подтормаживанию во время игры.

<a id="entry-a182113dc8ac11"></a>

### `gi_mode`

Тип `int` · Запись `set_gi_mode` · Чтение `get_gi_mode` · Переопределяет `GeometryInstance3D` · Перечисление `GeometryInstance3D.GIMode` · По умолчанию `0`

Свойство унаследовано от [GeometryInstance3D](type-GeometryInstance3D.md). Здесь приведено значение для Label3D.

Режим глобального освещения для использования во всей геометрии. Чтобы избежать непоследовательных результатов, используйте режим, который соответствует назначению сетки во время игры (статичный/динамичный).
**Примечание:** Режим запекания источников света также повлияет на рендеринг глобального освещения. См. `Light3D.light_bake_mode`.

<a id="entry-e2e9d3268380e2"></a>

### `horizontal_alignment`

Тип `int` · Запись `set_horizontal_alignment` · Чтение `get_horizontal_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `1`

Управляет горизонтальным выравниванием текста. Поддерживает выравнивание по левому краю, по центру, по правому краю и заполнение (также известное как выравнивание по ширине).

<a id="entry-320cca7f3c7f59"></a>

### `justification_flags`

Тип `int` · Запись `set_justification_flags` · Чтение `get_justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true` · По умолчанию `163`

Правила выравнивания заливки линий.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-745b69ab5fe31b"></a>

### `line_spacing`

Тип `float` · Запись `set_line_spacing` · Чтение `get_line_spacing` · По умолчанию `0.0`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-0504083c2bc9ba"></a>

### `modulate`

Тип `Color` · Запись `set_modulate` · Чтение `get_modulate` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Текст [Color](type-Color.md) [Label3D](type-Label3D.md).

<a id="entry-a3ea394c5ef3bf"></a>

### `no_depth_test`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `false`

Если `true`, проверка глубины отключена, и объект будет отрисован в порядке рендеринга.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение отрисовки текста (в пикселях).

<a id="entry-b0f5b83b5e2a72"></a>

### `outline_modulate`

Тип `Color` · Запись `set_outline_modulate` · Чтение `get_outline_modulate` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста.

<a id="entry-30d23e05763fa4"></a>

### `outline_render_priority`

Тип `int` · Запись `set_outline_render_priority` · Чтение `get_outline_render_priority` · По умолчанию `-1`

Устанавливает приоритет рендеринга для контура текста. Объекты с более высоким приоритетом будут сортироваться перед объектами с более низким приоритетом.
**Примечание:** Это применимо только в том случае, если `alpha_cut` установлен на `ALPHA_CUT_DISABLED` (значение по умолчанию).
**Примечание:** Это применимо только к сортировке прозрачных объектов. Это не повлияет на то, как прозрачные объекты сортируются относительно непрозрачных объектов. Это связано с тем, что непрозрачные объекты не сортируются, в то время как прозрачные объекты сортируются сзади вперед (в зависимости от приоритета).

<a id="entry-049e6709611bf0"></a>

### `outline_size`

Тип `int` · Запись `set_outline_size` · Чтение `get_outline_size` · По умолчанию `12`

Размер обводки текста.

<a id="entry-bd9cae6d4eb17f"></a>

### `pixel_size`

Тип `float` · Запись `set_pixel_size` · Чтение `get_pixel_size` · По умолчанию `0.005`

Размер ширины одного пикселя на этикетке для масштабирования в 3D. Чтобы шрифт выглядел более детализированным при приближении, увеличьте `font_size` и одновременно уменьшите `pixel_size`.

<a id="entry-fa47ca23636eb6"></a>

### `render_priority`

Тип `int` · Запись `set_render_priority` · Чтение `get_render_priority` · По умолчанию `0`

Устанавливает приоритет рендеринга для текста. Объекты с более высоким приоритетом будут сортироваться перед объектами с более низким приоритетом.
**Примечание:** Это применимо только в том случае, если `alpha_cut` установлен на `ALPHA_CUT_DISABLED` (значение по умолчанию).
**Примечание:** Это применимо только к сортировке прозрачных объектов. Это не повлияет на то, как прозрачные объекты сортируются относительно непрозрачных объектов. Это связано с тем, что непрозрачные объекты не сортируются, в то время как прозрачные объекты сортируются сзади вперед (в зависимости от приоритета).

<a id="entry-4757f2d3df29b4"></a>

### `shaded`

Тип `bool` · Запись `set_draw_flag` · Чтение `get_draw_flag` · По умолчанию `false`

Если `true`, [Light3D](type-Light3D.md) в [Environment](type-Environment.md) оказывает влияние на метку.

<a id="entry-7e0bd36a6849d9"></a>

### `structured_text_bidi_override`

Тип `int` · Запись `set_structured_text_bidi_override` · Чтение `get_structured_text_bidi_override` · Перечисление `TextServer.StructuredTextParser` · По умолчанию `0`

Установите переопределение алгоритма BiDi для структурированного текста.

<a id="entry-01c76e8b24592c"></a>

### `structured_text_bidi_override_options`

Тип `Array` · Запись `set_structured_text_bidi_override_options` · Чтение `get_structured_text_bidi_override_options` · По умолчанию `[]`

Установите дополнительные параметры для переопределения BiDi.

<a id="entry-567ed06344a635"></a>

### `text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Текст для отображения на экране.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `TextServer.Direction` · По умолчанию `0`

Направление написания базового текста.

<a id="entry-7c982369afb62a"></a>

### `texture_filter`

Тип `int` · Запись `set_texture_filter` · Чтение `get_texture_filter` · Перечисление `BaseMaterial3D.TextureFilter` · По умолчанию `3`

Флаги фильтра для текстуры.

<a id="entry-d1e6eee36b5fcd"></a>

### `uppercase`

Тип `bool` · Запись `set_uppercase` · Чтение `is_uppercase` · По умолчанию `false`

Если `true`, весь текст отображается в ЗАГЛАВНОМ регистре.

<a id="entry-209b379f36591c"></a>

### `vertical_alignment`

Тип `int` · Запись `set_vertical_alignment` · Чтение `get_vertical_alignment` · Перечисление `VerticalAlignment` · По умолчанию `1`

Управляет вертикальным выравниванием текста. Поддерживает верх, центр и низ.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `float` · Запись `set_width` · Чтение `get_width` · По умолчанию `500.0`

Ширина текста (в пикселях), используемая для автоматического переноса и выравнивания заливки.

## Константы и перечисления

<a id="entry-0c9ce52f64c2d7"></a>

### `FLAG_SHADED`

Значение `0` · Перечисление `DrawFlags`

Если установлено, окружающее освещение влияет на метку.

<a id="entry-cc279f361a5048"></a>

### `FLAG_DOUBLE_SIDED`

Значение `1` · Перечисление `DrawFlags`

Если установлено, текст также виден сзади. Если не установлено, текст не виден при взгляде сзади.

<a id="entry-de305b7cc98985"></a>

### `FLAG_DISABLE_DEPTH_TEST`

Значение `2` · Перечисление `DrawFlags`

Отключает тест глубины, поэтому этот объект рисуется поверх всех остальных. Однако объекты, рисуемые после него в порядке рисования, могут его перекрывать.

<a id="entry-ce3054df7dd608"></a>

### `FLAG_FIXED_SIZE`

Значение `3` · Перечисление `DrawFlags`

Метка масштабируется по глубине, поэтому на экране она всегда отображается одинакового размера.

<a id="entry-cb1d698966d0d3"></a>

### `FLAG_MAX`

Значение `4` · Перечисление `DrawFlags`

Представляет размер перечисления `DrawFlags`.

<a id="entry-d516edb8161e0e"></a>

### `ALPHA_CUT_DISABLED`

Значение `0` · Перечисление `AlphaCutMode`

Этот режим выполняет стандартное альфа-смешивание. Он может отображать полупрозрачные области, но проблемы с сортировкой прозрачности могут быть видны, когда накладываются несколько прозрачных материалов. `GeometryInstance3D.cast_shadow` не имеет никакого эффекта при использовании этого режима прозрачности; [Label3D](type-Label3D.md) никогда не будет отбрасывать тени.

<a id="entry-ee1a2ad230c90a"></a>

### `ALPHA_CUT_DISCARD`

Значение `1` · Перечисление `AlphaCutMode`

Этот режим допускает только полностью прозрачные или полностью непрозрачные пиксели. Резкие края будут видны, если не включена какая-либо форма сглаживания экранного пространства (см. `ProjectSettings.rendering/anti_aliasing/quality/screen_space_aa`). Этот режим также известен как *альфа-тестирование* или *1-битная прозрачность*.
**Примечание:** В этом режиме могут возникнуть проблемы со сглаженными шрифтами и контурами, попробуйте настроить `alpha_scissor_threshold` или использовать шрифт MSDF.
**Примечание:** При использовании текста с перекрывающимися глифами (например, курсивные шрифты) в этом режиме могут возникнуть проблемы с сортировкой прозрачности между основным текстом и контуром.

<a id="entry-c42599b0cc5861"></a>

### `ALPHA_CUT_OPAQUE_PREPASS`

Значение `2` · Перечисление `AlphaCutMode`

Этот режим рисует полностью непрозрачные пиксели в предварительном проходе глубины. Это медленнее, чем `ALPHA_CUT_DISABLED` или `ALPHA_CUT_DISCARD`, но позволяет отображать полупрозрачные области и сглаживать края при использовании правильной сортировки.
**Примечание:** При использовании текста с перекрывающимися глифами (например, курсивные шрифты) в этом режиме могут возникнуть проблемы с сортировкой прозрачности между основным текстом и контуром.

<a id="entry-f6c95e9f29dddb"></a>

### `ALPHA_CUT_HASH`

Значение `3` · Перечисление `AlphaCutMode`

В этом режиме отрисовка отсекает все значения ниже пространственно-детерминированного порога, остальные остаются непрозрачными.

## Дополнительные методы в дампе Windows

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[label_3d.cpp, строка 679](../source/scene/6c5c80baf261e1.html#f11)

Записывает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[label_3d.cpp, строка 690](../source/scene/6c5c80baf261e1.html#f12)

Возвращает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb4aeed2b01838"></a>

### `set_vertical_alignment(alignment: enum::VerticalAlignment) → void`

[label_3d.cpp, строка 694](../source/scene/6c5c80baf261e1.html#f13)

Записывает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34fe9fb4fb9e88"></a>

### `get_vertical_alignment() → enum::VerticalAlignment`

[label_3d.cpp, строка 702](../source/scene/6c5c80baf261e1.html#f14)

Возвращает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-297027da2a69d1"></a>

### `set_modulate(modulate: Color) → void`

[label_3d.cpp, строка 886](../source/scene/6c5c80baf261e1.html#f37)

Записывает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdc3011fb29cbd"></a>

### `get_modulate() → Color`

[label_3d.cpp, строка 893](../source/scene/6c5c80baf261e1.html#f38)

Возвращает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-10446771fdfa86"></a>

### `set_outline_modulate(modulate: Color) → void`

[label_3d.cpp, строка 897](../source/scene/6c5c80baf261e1.html#f39)

Записывает значение свойства `outline_modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd30fa92325e20"></a>

### `get_outline_modulate() → Color`

[label_3d.cpp, строка 904](../source/scene/6c5c80baf261e1.html#f40)

Возвращает значение свойства `outline_modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[label_3d.cpp, строка 664](../source/scene/6c5c80baf261e1.html#f9)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[label_3d.cpp, строка 675](../source/scene/6c5c80baf261e1.html#f10)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df8f764b3c1da7"></a>

### `set_text_direction(direction: enum::TextServer.Direction) → void`

[label_3d.cpp, строка 706](../source/scene/6c5c80baf261e1.html#f15)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ff8512d10b390"></a>

### `get_text_direction() → enum::TextServer.Direction`

[label_3d.cpp, строка 715](../source/scene/6c5c80baf261e1.html#f16)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[label_3d.cpp, строка 719](../source/scene/6c5c80baf261e1.html#f17)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[label_3d.cpp, строка 727](../source/scene/6c5c80baf261e1.html#f18)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[label_3d.cpp, строка 731](../source/scene/6c5c80baf261e1.html#f19)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[label_3d.cpp, строка 739](../source/scene/6c5c80baf261e1.html#f20)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[label_3d.cpp, строка 743](../source/scene/6c5c80baf261e1.html#f21)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[label_3d.cpp, строка 751](../source/scene/6c5c80baf261e1.html#f22)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c88b751fb589e"></a>

### `set_uppercase(enable: bool) → void`

[label_3d.cpp, строка 755](../source/scene/6c5c80baf261e1.html#f23)

Записывает значение свойства `uppercase`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d89822f953848"></a>

### `is_uppercase() → bool`

[label_3d.cpp, строка 763](../source/scene/6c5c80baf261e1.html#f24)

Возвращает значение свойства `uppercase`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06be24a5d7516b"></a>

### `set_render_priority(priority: int) → void`

[label_3d.cpp, строка 767](../source/scene/6c5c80baf261e1.html#f25)

Записывает значение свойства `render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-700631d002b264"></a>

### `get_render_priority() → int`

[label_3d.cpp, строка 775](../source/scene/6c5c80baf261e1.html#f26)

Возвращает значение свойства `render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-46b9456ddd4841"></a>

### `set_outline_render_priority(priority: int) → void`

[label_3d.cpp, строка 779](../source/scene/6c5c80baf261e1.html#f27)

Записывает значение свойства `outline_render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49e074dde2ca0a"></a>

### `get_outline_render_priority() → int`

[label_3d.cpp, строка 787](../source/scene/6c5c80baf261e1.html#f28)

Возвращает значение свойства `outline_render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5e38748a77cb94"></a>

### `set_font(font: Font) → void`

[label_3d.cpp, строка 796](../source/scene/6c5c80baf261e1.html#f30)

Записывает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92058ceab59915"></a>

### `get_font() → Font`

[label_3d.cpp, строка 810](../source/scene/6c5c80baf261e1.html#f31)

Возвращает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6235a78860c62"></a>

### `set_font_size(size: int) → void`

[label_3d.cpp, строка 863](../source/scene/6c5c80baf261e1.html#f33)

Записывает значение свойства `font_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ceb45751e76610"></a>

### `get_font_size() → int`

[label_3d.cpp, строка 871](../source/scene/6c5c80baf261e1.html#f34)

Возвращает значение свойства `font_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e540c4caf1d676"></a>

### `set_outline_size(outline_size: int) → void`

[label_3d.cpp, строка 875](../source/scene/6c5c80baf261e1.html#f35)

Записывает значение свойства `outline_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e01b9c0789b31"></a>

### `get_outline_size() → int`

[label_3d.cpp, строка 882](../source/scene/6c5c80baf261e1.html#f36)

Возвращает значение свойства `outline_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2b34a7cabccc6"></a>

### `set_line_spacing(line_spacing: float) → void`

[label_3d.cpp, строка 978](../source/scene/6c5c80baf261e1.html#f53)

Записывает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7266e48beecbba"></a>

### `get_line_spacing() → float`

[label_3d.cpp, строка 985](../source/scene/6c5c80baf261e1.html#f54)

Возвращает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2438df6398ed0c"></a>

### `set_autowrap_mode(autowrap_mode: enum::TextServer.AutowrapMode) → void`

[label_3d.cpp, строка 908](../source/scene/6c5c80baf261e1.html#f41)

Записывает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-077be92a7e589c"></a>

### `get_autowrap_mode() → enum::TextServer.AutowrapMode`

[label_3d.cpp, строка 916](../source/scene/6c5c80baf261e1.html#f42)

Возвращает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa2b4aac1a3cf4"></a>

### `set_autowrap_trim_flags(autowrap_trim_flags: bitfield::TextServer.LineBreakFlag) → void`

[label_3d.cpp, строка 920](../source/scene/6c5c80baf261e1.html#f43)

Записывает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-188db917ff5e0d"></a>

### `get_autowrap_trim_flags() → bitfield::TextServer.LineBreakFlag`

[label_3d.cpp, строка 928](../source/scene/6c5c80baf261e1.html#f44)

Возвращает значение свойства `autowrap_trim_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8374b5f4e10111"></a>

### `set_justification_flags(justification_flags: bitfield::TextServer.JustificationFlag) → void`

[label_3d.cpp, строка 932](../source/scene/6c5c80baf261e1.html#f45)

Записывает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5f05c17aee137"></a>

### `get_justification_flags() → bitfield::TextServer.JustificationFlag`

[label_3d.cpp, строка 940](../source/scene/6c5c80baf261e1.html#f46)

Возвращает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d363c3d6a914ec"></a>

### `set_width(width: float) → void`

[label_3d.cpp, строка 944](../source/scene/6c5c80baf261e1.html#f47)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d5e533722fa77"></a>

### `get_width() → float`

[label_3d.cpp, строка 952](../source/scene/6c5c80baf261e1.html#f48)

Возвращает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d7b8bfd59f1f97"></a>

### `set_pixel_size(pixel_size: float) → void`

[label_3d.cpp, строка 956](../source/scene/6c5c80baf261e1.html#f49)

Записывает значение свойства `pixel_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83626ba90cc3f9"></a>

### `get_pixel_size() → float`

[label_3d.cpp, строка 963](../source/scene/6c5c80baf261e1.html#f50)

Возвращает значение свойства `pixel_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[label_3d.cpp, строка 967](../source/scene/6c5c80baf261e1.html#f51)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[label_3d.cpp, строка 974](../source/scene/6c5c80baf261e1.html#f52)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-49a657ec9d1703"></a>

### `set_billboard_mode(mode: enum::BaseMaterial3D.BillboardMode) → void`

[label_3d.cpp, строка 1002](../source/scene/6c5c80baf261e1.html#f57)

Записывает значение свойства `billboard`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d903c9f7cfec5"></a>

### `get_billboard_mode() → enum::BaseMaterial3D.BillboardMode`

[label_3d.cpp, строка 1010](../source/scene/6c5c80baf261e1.html#f58)

Возвращает значение свойства `billboard`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4740988b14698f"></a>

### `set_alpha_cut_mode(mode: enum::Label3D.AlphaCutMode) → void`

[label_3d.cpp, строка 1014](../source/scene/6c5c80baf261e1.html#f59)

Записывает значение свойства `alpha_cut`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59ed4dd9aad7dc"></a>

### `get_alpha_cut_mode() → enum::Label3D.AlphaCutMode`

[label_3d.cpp, строка 1034](../source/scene/6c5c80baf261e1.html#f62)

Возвращает значение свойства `alpha_cut`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a829bfd035b864"></a>

### `set_alpha_scissor_threshold(threshold: float) → void`

[label_3d.cpp, строка 1049](../source/scene/6c5c80baf261e1.html#f65)

Записывает значение свойства `alpha_scissor_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d56aa0c0b4c9f9"></a>

### `get_alpha_scissor_threshold() → float`

[label_3d.cpp, строка 1056](../source/scene/6c5c80baf261e1.html#f66)

Возвращает значение свойства `alpha_scissor_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-19bea3c5623ca8"></a>

### `set_alpha_hash_scale(threshold: float) → void`

[label_3d.cpp, строка 1038](../source/scene/6c5c80baf261e1.html#f63)

Записывает значение свойства `alpha_hash_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4350556a7793b"></a>

### `get_alpha_hash_scale() → float`

[label_3d.cpp, строка 1045](../source/scene/6c5c80baf261e1.html#f64)

Возвращает значение свойства `alpha_hash_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0958d0b20e3502"></a>

### `set_alpha_antialiasing(alpha_aa: enum::BaseMaterial3D.AlphaAntiAliasing) → void`

[label_3d.cpp, строка 1060](../source/scene/6c5c80baf261e1.html#f67)

Записывает значение свойства `alpha_antialiasing_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fdc52801a0a3f5"></a>

### `get_alpha_antialiasing() → enum::BaseMaterial3D.AlphaAntiAliasing`

[label_3d.cpp, строка 1067](../source/scene/6c5c80baf261e1.html#f68)

Возвращает значение свойства `alpha_antialiasing_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3a827cfd3f078"></a>

### `set_alpha_antialiasing_edge(edge: float) → void`

[label_3d.cpp, строка 1071](../source/scene/6c5c80baf261e1.html#f69)

Записывает значение свойства `alpha_antialiasing_edge`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e037e1f0565f3d"></a>

### `get_alpha_antialiasing_edge() → float`

[label_3d.cpp, строка 1078](../source/scene/6c5c80baf261e1.html#f70)

Возвращает значение свойства `alpha_antialiasing_edge`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0800759b8f62f"></a>

### `set_texture_filter(mode: enum::BaseMaterial3D.TextureFilter) → void`

[label_3d.cpp, строка 1023](../source/scene/6c5c80baf261e1.html#f60)

Записывает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7107a136c69d88"></a>

### `get_texture_filter() → enum::BaseMaterial3D.TextureFilter`

[label_3d.cpp, строка 1030](../source/scene/6c5c80baf261e1.html#f61)

Возвращает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/label_3d.cpp](../source/scene/6c5c80baf261e1.html)
