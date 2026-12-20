# TextMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextMesh.xml)

Создает [PrimitiveMesh](type-PrimitiveMesh.md) из текста.

Сгенерируйте [PrimitiveMesh](type-PrimitiveMesh.md) из текста.
TextMesh можно сгенерировать только при использовании динамических шрифтов с векторными контурами глифов. Растровые шрифты (включая растровые данные в контейнерах TrueType/OpenType, например, цветные шрифты эмодзи) не поддерживаются.
UV-развёртка состоит из четырёх горизонтальных полос, расположенных сверху вниз: 40% высоты для лицевой стороны, 40% для обратной стороны, 10% для внешних и 10% для внутренних сторон.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D text](../manual/tutorials/3d/3d_text.html)

## Свойства

<a id="entry-0cf5b539fb4199"></a>

### `autowrap_mode`

Тип `int` · Запись `set_autowrap_mode` · Чтение `get_autowrap_mode` · Перечисление `TextServer.AutowrapMode` · По умолчанию `0`

Если установлено значение, отличное от `TextServer.AUTOWRAP_OFF`, текст будет заключен в ограничивающий прямоугольник узла. Если изменить размер узла, он автоматически изменит свою высоту, чтобы показать весь текст.

<a id="entry-683f30b76abd4a"></a>

### `curve_step`

Тип `float` · Запись `set_curve_step` · Чтение `get_curve_step` · По умолчанию `0.5`

Шаг (в пикселях) используется для аппроксимации кривых Безье. Меньшие значения приводят к более плавным кривым, но их генерация и отрисовка занимают больше времени. Рекомендуется корректировать этот параметр в зависимости от размера шрифта и типичного расстояния просмотра.
**Примечание:** Изменение этого свойства приведет к перегенерации сетки, что является медленной операцией, особенно при больших размерах шрифта и длинных текстах.

<a id="entry-d550a7dbb4c59a"></a>

### `depth`

Тип `float` · Запись `set_depth` · Чтение `get_depth` · По умолчанию `0.05`

Если задано значение `0.0` для сетки только для передней поверхности, генерируется глубина, а UV-разметка изменяется для использования полной текстуры только для передней поверхности.

<a id="entry-2d84a3a9ce5a47"></a>

### `font`

Тип `Font` · Запись `set_font` · Чтение `get_font`

Конфигурация шрифта, используемая для отображения текста.

<a id="entry-3484ccec4da677"></a>

### `font_size`

Тип `int` · Запись `set_font_size` · Чтение `get_font_size` · По умолчанию `16`

Размер шрифта текста в [TextMesh](type-TextMesh.md). Это свойство работает в тандеме с `pixel_size`. Более высокие значения приведут к более детализированному шрифту, независимо от `curve_step` и `pixel_size`. Рекомендуется поддерживать это значение ниже 63 (включительно) для хорошей производительности и регулировать `pixel_size` по мере необходимости для увеличения размера текста.
**Примечание:** Изменение этого свойства приведет к перегенерации сетки, что является медленной операцией, особенно при больших размерах шрифта и длинных текстах. Для эффективного изменения размера текста в реальном времени вместо этого измените `Node3D.scale` узла.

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

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение при отрисовке текста (в пикселях).
**Примечание:** Изменение этого свойства приведет к перегенерации сетки, что является медленной операцией. Для эффективного изменения положения текста в реальном времени вместо этого измените `Node3D.position` узла.

<a id="entry-bd9cae6d4eb17f"></a>

### `pixel_size`

Тип `float` · Запись `set_pixel_size` · Чтение `get_pixel_size` · По умолчанию `0.01`

Размер текста, равный ширине одного пикселя, используется для его масштабирования в 3D. Это свойство работает совместно с `font_size`.
**Примечание:** Изменение этого свойства приведет к перегенерации сетки, что является медленной операцией, особенно при больших размерах шрифта и длинных текстах. Для эффективного изменения размера текста в реальном времени вместо этого измените `Node3D.scale` узла.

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

Текст для генерации сетки.
**Примечание:** Поскольку он является [Resource](type-Resource.md), он не следует правилам `Node.auto_translate_mode`. Если требуется отключить перевод, это следует сделать вручную с помощью `Object.set_message_translation`.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `TextServer.Direction` · По умолчанию `0`

Направление написания базового текста.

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

Ширина текста (в пикселях), используемая для выравнивания заливки.

## Дополнительные методы в дампе Windows

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[primitive_meshes.cpp, строка 3717](../source/scene/aec27ee2e9fa85.html#f182)

Записывает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[primitive_meshes.cpp, строка 3728](../source/scene/aec27ee2e9fa85.html#f183)

Возвращает значение свойства `horizontal_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb4aeed2b01838"></a>

### `set_vertical_alignment(alignment: enum::VerticalAlignment) → void`

[primitive_meshes.cpp, строка 3732](../source/scene/aec27ee2e9fa85.html#f184)

Записывает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34fe9fb4fb9e88"></a>

### `get_vertical_alignment() → enum::VerticalAlignment`

[primitive_meshes.cpp, строка 3740](../source/scene/aec27ee2e9fa85.html#f185)

Возвращает значение свойства `vertical_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[primitive_meshes.cpp, строка 3744](../source/scene/aec27ee2e9fa85.html#f186)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[primitive_meshes.cpp, строка 3753](../source/scene/aec27ee2e9fa85.html#f187)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5e38748a77cb94"></a>

### `set_font(font: Font) → void`

[primitive_meshes.cpp, строка 3763](../source/scene/aec27ee2e9fa85.html#f189)

Записывает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92058ceab59915"></a>

### `get_font() → Font`

[primitive_meshes.cpp, строка 3780](../source/scene/aec27ee2e9fa85.html#f190)

Возвращает значение свойства `font`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3225b38da104c9"></a>

### `set_font_size(font_size: int) → void`

[primitive_meshes.cpp, строка 3816](../source/scene/aec27ee2e9fa85.html#f192)

Записывает значение свойства `font_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ceb45751e76610"></a>

### `get_font_size() → int`

[primitive_meshes.cpp, строка 3825](../source/scene/aec27ee2e9fa85.html#f193)

Возвращает значение свойства `font_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2b34a7cabccc6"></a>

### `set_line_spacing(line_spacing: float) → void`

[primitive_meshes.cpp, строка 3829](../source/scene/aec27ee2e9fa85.html#f194)

Записывает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7266e48beecbba"></a>

### `get_line_spacing() → float`

[primitive_meshes.cpp, строка 3836](../source/scene/aec27ee2e9fa85.html#f195)

Возвращает значение свойства `line_spacing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2438df6398ed0c"></a>

### `set_autowrap_mode(autowrap_mode: enum::TextServer.AutowrapMode) → void`

[primitive_meshes.cpp, строка 3840](../source/scene/aec27ee2e9fa85.html#f196)

Записывает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-077be92a7e589c"></a>

### `get_autowrap_mode() → enum::TextServer.AutowrapMode`

[primitive_meshes.cpp, строка 3848](../source/scene/aec27ee2e9fa85.html#f197)

Возвращает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8374b5f4e10111"></a>

### `set_justification_flags(justification_flags: bitfield::TextServer.JustificationFlag) → void`

[primitive_meshes.cpp, строка 3852](../source/scene/aec27ee2e9fa85.html#f198)

Записывает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f5f05c17aee137"></a>

### `get_justification_flags() → bitfield::TextServer.JustificationFlag`

[primitive_meshes.cpp, строка 3860](../source/scene/aec27ee2e9fa85.html#f199)

Возвращает значение свойства `justification_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cfb13ccb39a5ce"></a>

### `set_depth(depth: float) → void`

[primitive_meshes.cpp, строка 3864](../source/scene/aec27ee2e9fa85.html#f200)

Записывает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d897ae4e14dcba"></a>

### `get_depth() → float`

[primitive_meshes.cpp, строка 3871](../source/scene/aec27ee2e9fa85.html#f201)

Возвращает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d363c3d6a914ec"></a>

### `set_width(width: float) → void`

[primitive_meshes.cpp, строка 3875](../source/scene/aec27ee2e9fa85.html#f202)

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d5e533722fa77"></a>

### `get_width() → float`

[primitive_meshes.cpp, строка 3883](../source/scene/aec27ee2e9fa85.html#f203)

Возвращает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d7b8bfd59f1f97"></a>

### `set_pixel_size(pixel_size: float) → void`

[primitive_meshes.cpp, строка 3887](../source/scene/aec27ee2e9fa85.html#f204)

Записывает значение свойства `pixel_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-83626ba90cc3f9"></a>

### `get_pixel_size() → float`

[primitive_meshes.cpp, строка 3895](../source/scene/aec27ee2e9fa85.html#f205)

Возвращает значение свойства `pixel_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[primitive_meshes.cpp, строка 3899](../source/scene/aec27ee2e9fa85.html#f206)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[primitive_meshes.cpp, строка 3906](../source/scene/aec27ee2e9fa85.html#f207)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f31f73eee09344"></a>

### `set_curve_step(curve_step: float) → void`

[primitive_meshes.cpp, строка 3910](../source/scene/aec27ee2e9fa85.html#f208)

Записывает значение свойства `curve_step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-66ea5d3d4bfbe9"></a>

### `get_curve_step() → float`

[primitive_meshes.cpp, строка 3918](../source/scene/aec27ee2e9fa85.html#f209)

Возвращает значение свойства `curve_step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df8f764b3c1da7"></a>

### `set_text_direction(direction: enum::TextServer.Direction) → void`

[primitive_meshes.cpp, строка 3922](../source/scene/aec27ee2e9fa85.html#f210)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ff8512d10b390"></a>

### `get_text_direction() → enum::TextServer.Direction`

[primitive_meshes.cpp, строка 3931](../source/scene/aec27ee2e9fa85.html#f211)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[primitive_meshes.cpp, строка 3935](../source/scene/aec27ee2e9fa85.html#f212)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[primitive_meshes.cpp, строка 3943](../source/scene/aec27ee2e9fa85.html#f213)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[primitive_meshes.cpp, строка 3947](../source/scene/aec27ee2e9fa85.html#f214)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[primitive_meshes.cpp, строка 3955](../source/scene/aec27ee2e9fa85.html#f215)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[primitive_meshes.cpp, строка 3959](../source/scene/aec27ee2e9fa85.html#f216)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[primitive_meshes.cpp, строка 3967](../source/scene/aec27ee2e9fa85.html#f217)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c88b751fb589e"></a>

### `set_uppercase(enable: bool) → void`

[primitive_meshes.cpp, строка 3971](../source/scene/aec27ee2e9fa85.html#f218)

Записывает значение свойства `uppercase`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d89822f953848"></a>

### `is_uppercase() → bool`

[primitive_meshes.cpp, строка 3979](../source/scene/aec27ee2e9fa85.html#f219)

Возвращает значение свойства `uppercase`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
