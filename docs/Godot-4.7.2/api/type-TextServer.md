# TextServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextServer.xml)

Серверный интерфейс для управления шрифтами и рендеринга текста.

[TextServer](type-TextServer.md) — это API-бэкэнд для управления шрифтами и рендеринга текста.
**Примечание:** Это API низкого уровня, рассмотрите возможность использования вместо него классов [TextLine](type-TextLine.md), [TextParagraph](type-TextParagraph.md) и [Font](type-Font.md).
Это абстрактный класс, поэтому для получения текущего активного экземпляра [TextServer](type-TextServer.md) используйте следующий код:



```gdscript
var ts = TextServerManager.get_primary_interface()
```




```csharp
var ts = TextServerManager.GetPrimaryInterface();
```

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-10745c6963e40a"></a>

### `create_font() → RID`

Создает новый, пустой ресурс записи кэша шрифтов. Чтобы освободить полученный ресурс, используйте метод `free_rid`.

<a id="entry-5464cb34b23265"></a>

### `create_font_linked_variation(font_rid: RID) → RID`

Создает новую вариацию существующего шрифта, которая повторно использует тот же кэш глифов и данные шрифта. Чтобы освободить полученный ресурс, используйте метод `free_rid`.

<a id="entry-279df7abbbd90d"></a>

### `create_shaped_text(direction: int = 0, orientation: int = 0) → RID`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Создает новый буфер для сложного текстового макета с заданными `direction` и `orientation`. Чтобы освободить полученный буфер, используйте метод `free_rid`.
**Примечание:** Направление игнорируется, если сервер не поддерживает функцию `FEATURE_BIDI_LAYOUT` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).
**Примечание:** Ориентация игнорируется, если сервер не поддерживает функцию `FEATURE_VERTICAL_LAYOUT` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).

<a id="entry-37253a3acc41a2"></a>

### `draw_hex_code_box(canvas: RID, size: int, pos: Vector2, index: int, color: Color) → void`

[text_server.cpp, строка 781](../source/servers/9ca9b406833d56.html#f25)

Модификаторы `const`

Рисует поле, отображающее шестнадцатеричный код символа. Используется для замены отсутствующих символов.

<a id="entry-1cf0d0b6722291"></a>

### `font_clear_glyphs(font_rid: RID, size: Vector2i) → void`

Удаляет всю визуализированную информацию о глифах из записи кэша.
**Примечание:** Эта функция не удалит текстуры, связанные с глифами, используйте `font_remove_texture`, чтобы удалить их вручную.

<a id="entry-0214540a18fe15"></a>

### `font_clear_kerning_map(font_rid: RID, size: int) → void`

Удаляет все переопределения кернинга.

<a id="entry-3e1fcadcb4fbf3"></a>

### `font_clear_size_cache(font_rid: RID) → void`

Удаляет все размеры шрифтов из записи кэша.

<a id="entry-1c8d4d5b6c94ed"></a>

### `font_clear_system_fallback_cache() → void`

[text_server.h, строка 327](../source/servers/8fcbce955c7bf6.html#f3)

Освобождает все автоматически загруженные системные шрифты.

<a id="entry-3c1367b07d28bd"></a>

### `font_clear_textures(font_rid: RID, size: Vector2i) → void`

Удаляет все текстуры из записи кэша шрифтов.
**Примечание:** Эта функция не удалит глифы, связанные с текстурой, используйте `font_remove_glyph`, чтобы удалить их вручную.

<a id="entry-f3d6f32f129d6c"></a>

### `font_draw_glyph(font_rid: RID, canvas: RID, size: int, pos: Vector2, index: int, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

Модификаторы `const`

Рисует одиночный глиф на элементе холста в позиции, используя `font_rid` с размером `size`. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
**Примечание:** Индекс глифа зависит от шрифта, используйте индексы глифов, возвращаемые `shaped_text_get_glyphs` или `font_get_glyph_index`.
**Примечание:** Если есть ожидающие отрисовки глифы, вызов этой функции может запустить обновление кэша текстур.

<a id="entry-2473755e12043a"></a>

### `font_draw_glyph_outline(font_rid: RID, canvas: RID, size: int, outline_size: int, pos: Vector2, index: int, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

Модификаторы `const`

Рисует контур одного глифа размером `outline_size` в элементе холста в позиции, используя `font_rid` размером `size`. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
**Примечание:** Индекс глифа зависит от шрифта, используйте индексы глифов, возвращаемые `shaped_text_get_glyphs` или `font_get_glyph_index`.
**Примечание:** Если есть ожидающие отрисовки глифы, вызов этой функции может запустить обновление кэша текстур.

<a id="entry-ea07a3d263ea81"></a>

### `font_get_antialiasing(font_rid: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.FontAntialiasing`

Возвращает режим сглаживания шрифта.

<a id="entry-f9f7a95faa7117"></a>

### `font_get_ascent(font_rid: RID, size: int) → float`

Модификаторы `const`

Возвращает высоту шрифта (количество пикселей над базовой линией).

<a id="entry-cfa0c691c9e0f1"></a>

### `font_get_baseline_offset(font_rid: RID) → float`

Модификаторы `const`

Возвращает дополнительное смещение базовой линии (как долю высоты шрифта).

<a id="entry-83b29854b70da0"></a>

### `font_get_char_from_glyph_index(font_rid: RID, size: int, glyph_index: int) → int`

Модификаторы `const`

Возвращает код символа, связанный с `glyph_index`, или `0`, если `glyph_index` недействителен. См. `font_get_glyph_index`.

<a id="entry-7561eb8c996426"></a>

### `font_get_descent(font_rid: RID, size: int) → float`

Модификаторы `const`

Возвращает спуск шрифта (количество пикселей ниже базовой линии).

<a id="entry-7290edcb9a95e6"></a>

### `font_get_disable_embedded_bitmaps(font_rid: RID) → bool`

Модификаторы `const`

Возвращает значение, отключается ли загрузка встроенного растрового изображения шрифта.

<a id="entry-1f362efa3c8329"></a>

### `font_get_embolden(font_rid: RID) → float`

Модификаторы `const`

Возвращает силу жирности шрифта.

<a id="entry-48c63e2fbbf535"></a>

### `font_get_face_count(font_rid: RID) → int`

Модификаторы `const`

Возвращает количество шрифтов в коллекции TrueType / OpenType.

<a id="entry-6e3e3867ca72e7"></a>

### `font_get_face_index(font_rid: RID) → int`

Модификаторы `const`

Возвращает активный индекс начертания в коллекции TrueType / OpenType.

<a id="entry-b4c4f4e2fc4adc"></a>

### `font_get_fixed_size(font_rid: RID) → int`

Модификаторы `const`

Возвращает фиксированный размер растрового шрифта.

<a id="entry-df09f0a2de3913"></a>

### `font_get_fixed_size_scale_mode(font_rid: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.FixedSizeScaleMode`

Возвращает режим масштабирования растрового шрифта.

<a id="entry-3187af487d18eb"></a>

### `font_get_generate_mipmaps(font_rid: RID) → bool`

Модификаторы `const`

Возвращает `true`, если включена генерация MIP-карты текстуры шрифта.

<a id="entry-8bb4467d524f21"></a>

### `font_get_global_oversampling() → float`

[text_server.h, строка 462](../source/servers/8fcbce955c7bf6.html#f4)

Модификаторы `const`

Этот метод ничего не делает и всегда возвращает `1.0`.

**deprecated** Вместо этого используйте избыточную выборку [Viewport](type-Viewport.md) или аргумент `oversampling` методов `draw_*`.

<a id="entry-2bf66fc1cbe68e"></a>

### `font_get_glyph_advance(font_rid: RID, size: int, glyph: int) → Vector2`

Модификаторы `const`

Возвращает продвижение глифа (смещение следующего глифа).
**Примечание:** Продвижение для контуров глифов такое же, как и базовое продвижение глифа, и не сохраняется.

<a id="entry-32c4cd80faaf62"></a>

### `font_get_glyph_contours(font: RID, size: int, index: int) → Dictionary`

Модификаторы `const`

Возвращает контуры контура глифа в виде [Dictionary](type-Dictionary.md) со следующим содержимым:
`points`         - [PackedVector3Array](type-PackedVector3Array.md), содержащий точки контура. `x` и `y` - координаты точек. `z` - тип точки, использующий значения `ContourPointTag`.
`contours`       - [PackedInt32Array](type-PackedInt32Array.md), содержащий индексы конечных точек каждого контура.
`orientation`    - [bool](type-bool.md), ориентация контура. Если `true`, контуры по часовой стрелке должны быть заполнены.
- Две последовательные точки `CONTOUR_CURVE_TAG_ON` указывают на отрезок линии.
- Одна `CONTOUR_CURVE_TAG_OFF_CONIC` точка между двумя `CONTOUR_CURVE_TAG_ON` точками указывает на одну коническую (квадратичную) дугу Безье.
- Две `CONTOUR_CURVE_TAG_OFF_CUBIC` точки между двумя `CONTOUR_CURVE_TAG_ON` точками указывают на одну кубическую дугу Безье.
- Две последовательные `CONTOUR_CURVE_TAG_OFF_CONIC` точки указывают на две последовательные конические (квадратичные) дуги Безье с виртуальной `CONTOUR_CURVE_TAG_ON` точкой в их середине.
- Каждый контур замкнут. Последняя точка контура использует первую точку контура в качестве своей следующей точки, и наоборот. Первой точкой может быть `CONTOUR_CURVE_TAG_OFF_CONIC` точка.

<a id="entry-52e2597af59769"></a>

### `font_get_glyph_index(font_rid: RID, size: int, char: int, variation_selector: int) → int`

Модификаторы `const`

Возвращает индекс глифа `char`, опционально измененный `variation_selector`. См. `font_get_char_from_glyph_index`.

<a id="entry-fceb42bbed153e"></a>

### `font_get_glyph_list(font_rid: RID, size: Vector2i) → PackedInt32Array`

Модификаторы `const`

Возвращает список отрисованных глифов в записи кэша.

<a id="entry-e107daeb963b86"></a>

### `font_get_glyph_offset(font_rid: RID, size: Vector2i, glyph: int) → Vector2`

Модификаторы `const`

Возвращает смещение глифа от базовой линии.

<a id="entry-1bbd83d1a1da5b"></a>

### `font_get_glyph_size(font_rid: RID, size: Vector2i, glyph: int) → Vector2`

Модификаторы `const`

Возвращает размер глифа.

<a id="entry-0fa5414a95b2cb"></a>

### `font_get_glyph_texture_idx(font_rid: RID, size: Vector2i, glyph: int) → int`

Модификаторы `const`

Возвращает индекс кэшированной текстуры, содержащей глиф.

<a id="entry-36484e997f443d"></a>

### `font_get_glyph_texture_rid(font_rid: RID, size: Vector2i, glyph: int) → RID`

Модификаторы `const`

Возвращает ID ресурса текстуры кэша, содержащей глиф.
**Примечание:** Если есть ожидающие отрисовки глифы, вызов этой функции может запустить обновление кэша текстур.

<a id="entry-1439549c157aba"></a>

### `font_get_glyph_texture_size(font_rid: RID, size: Vector2i, glyph: int) → Vector2`

Модификаторы `const`

Возвращает размер кэшированной текстуры, содержащей глиф.
**Примечание:** Если есть ожидающие отрисовки глифы, вызов этой функции может запустить обновление кэша текстур.

<a id="entry-8ef42ed69f5142"></a>

### `font_get_glyph_uv_rect(font_rid: RID, size: Vector2i, glyph: int) → Rect2`

Модификаторы `const`

Возвращает прямоугольник в кэшированной текстуре, содержащий глиф.

<a id="entry-a151002756e6ed"></a>

### `font_get_hinting(font_rid: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.Hinting`

Возвращает режим хинтинга шрифта. Используется только динамическими шрифтами.

<a id="entry-d846309618dc5b"></a>

### `font_get_keep_rounding_remainders(font_rid: RID) → bool`

Модификаторы `const`

Возвращает поведение округления позиции глифа. Если установлено значение `true`, при выравнивании глифов по границам пикселей остатки округления накапливаются для обеспечения более равномерного распределения глифов. Этот параметр не действует, если включено субпиксельное позиционирование.

<a id="entry-0f3957636a2a9b"></a>

### `font_get_kerning(font_rid: RID, size: int, glyph_pair: Vector2i) → Vector2`

Модификаторы `const`

Возвращает кернинг для пары глифов.

<a id="entry-51ac09d0708095"></a>

### `font_get_kerning_list(font_rid: RID, size: int) → Vector2i[]`

Модификаторы `const`

Возвращает список переопределений кернинга.

<a id="entry-c724582d437ca3"></a>

### `font_get_language_support_override(font_rid: RID, language: String) → bool`

Возвращает `true`, если для `language` включена поддержка переопределения.

<a id="entry-825fc6c493172a"></a>

### `font_get_language_support_overrides(font_rid: RID) → PackedStringArray`

Возвращает список переопределений поддержки языка.

<a id="entry-f6449e157e093e"></a>

### `font_get_msdf_pixel_range(font_rid: RID) → int`

Модификаторы `const`

Возвращает ширину диапазона вокруг фигуры между минимальным и максимальным представимым расстоянием со знаком.

<a id="entry-07a022ba91c352"></a>

### `font_get_msdf_size(font_rid: RID) → int`

Модификаторы `const`

Возвращает размер исходного шрифта, используемый для генерации текстур MSDF.

<a id="entry-071b834615d3c1"></a>

### `font_get_name(font_rid: RID) → String`

Модификаторы `const`

Возвращает имя семейства шрифтов.

<a id="entry-ec9bab5760145b"></a>

### `font_get_opentype_feature_overrides(font_rid: RID) → Dictionary`

Модификаторы `const`

Возвращает переопределение набора функций OpenType шрифта.

<a id="entry-7ab4b8ac8c4bd1"></a>

### `font_get_ot_name_strings(font_rid: RID) → Dictionary`

[text_server.h, строка 289](../source/servers/8fcbce955c7bf6.html#f2)

Модификаторы `const`

Возвращает [Dictionary](type-Dictionary.md) со строками названий шрифтов OpenType (локализованные названия шрифтов, версия, описание, информация о лицензии, пример текста и т. д.).

<a id="entry-499b40d1353011"></a>

### `font_get_oversampling(font_rid: RID) → float`

Модификаторы `const`

Возвращает переопределение коэффициента передискретизации (oversampling). Положительное значение переопределяет коэффициент передискретизации области просмотра, в которой используется этот шрифт. См. `Viewport.oversampling`. Это значение не переопределяет параметр `oversampling` методов `draw_*`. Используется только динамическими шрифтами.

<a id="entry-b443c5624b2fb6"></a>

### `font_get_palette_colors(font_rid: RID, index: int) → PackedColorArray`

Модификаторы `const`

Возвращает массив из предопределенной палитры цветов по индексу `index`. Палитра содержит все цвета, используемые для рендеринга глифов шрифта. Каждая палитра имеет одинаковое количество цветов. Цвета можно переопределить с помощью `font_set_palette_custom_colors`.

<a id="entry-5bf9d15941b3e4"></a>

### `font_get_palette_count(font_rid: RID) → int`

Модификаторы `const`

Возвращает количество предопределенных цветовых палитр. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов.

<a id="entry-61d4fa29b71528"></a>

### `font_get_palette_custom_colors(font_rid: RID) → PackedColorArray`

Модификаторы `const`

Возвращает массив пользовательских цветов для переопределения предопределенной палитры.

<a id="entry-86d22d83bff5c7"></a>

### `font_get_palette_name(font_rid: RID, index: int) → String`

Модификаторы `const`

Возвращает название предопределенной цветовой палитры по адресу `index`. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов.

<a id="entry-1423330cb1d836"></a>

### `font_get_scale(font_rid: RID, size: int) → float`

Модификаторы `const`

Возвращает коэффициент масштабирования цветного растрового шрифта.

<a id="entry-086fdf236afd0d"></a>

### `font_get_script_support_override(font_rid: RID, script: String) → bool`

Возвращает `true`, если для `script` включена поддержка переопределения.

<a id="entry-53baed793deeaf"></a>

### `font_get_script_support_overrides(font_rid: RID) → PackedStringArray`

Возвращает список переопределений поддержки скриптов.

<a id="entry-5a3155f0133add"></a>

### `font_get_size_cache_info(font_rid: RID) → Dictionary[]`

Модификаторы `const`

Возвращает информацию о кэше шрифтов, каждая запись содержит следующие поля: `Vector2i size_px` - размер шрифта в пикселях, `float viewport_oversampling` - коэффициент передискретизации области просмотра, `int glyphs` - количество отрисованных глифов, `int textures` - количество использованных текстур, `int textures_size` - размер данных текстуры в байтах.

<a id="entry-1d84ea7b5d718d"></a>

### `font_get_size_cache_list(font_rid: RID) → Vector2i[]`

Модификаторы `const`

Возвращает список размеров шрифтов в кэше. Каждый размер — [Vector2i](type-Vector2i.md) с размером шрифта и размером контура.

<a id="entry-fb0a3bc7a3dafb"></a>

### `font_get_spacing(font_rid: RID, spacing: int) → int`

Модификаторы `const`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Возвращает интервал для `spacing` в пикселях (не относительно размера шрифта).

<a id="entry-38d2d3654db074"></a>

### `font_get_stretch(font_rid: RID) → int`

Модификаторы `const`

Возвращает величину растяжения шрифта по сравнению с нормальной шириной. Процентное значение между `50%` и `200%`.

<a id="entry-cffe8e1befa23c"></a>

### `font_get_style(font_rid: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.FontStyle`

Возвращает флаги стиля шрифта.

<a id="entry-c21001e6324b0f"></a>

### `font_get_style_name(font_rid: RID) → String`

Модификаторы `const`

Возвращает имя стиля шрифта.

<a id="entry-bcd5d29a735ba6"></a>

### `font_get_subpixel_positioning(font_rid: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.SubpixelPositioning`

Возвращает режим позиционирования субпиксельных глифов шрифта.

<a id="entry-bd6266f925bd9c"></a>

### `font_get_supported_chars(font_rid: RID) → String`

Модификаторы `const`

Возвращает строку, содержащую все символы, доступные в шрифте.

<a id="entry-7631b58d06a29a"></a>

### `font_get_supported_glyphs(font_rid: RID) → PackedInt32Array`

Модификаторы `const`

Возвращает массив, содержащий все индексы глифов в шрифте.

<a id="entry-749fe7a36d5b79"></a>

### `font_get_texture_count(font_rid: RID, size: Vector2i) → int`

Модификаторы `const`

Возвращает количество текстур, используемых записью кэша шрифтов.

<a id="entry-a219939980157e"></a>

### `font_get_texture_image(font_rid: RID, size: Vector2i, texture_index: int) → Image`

Модификаторы `const`

Возвращает данные изображения текстуры кэша шрифта.

<a id="entry-308b2bee092504"></a>

### `font_get_texture_offsets(font_rid: RID, size: Vector2i, texture_index: int) → PackedInt32Array`

Модификаторы `const`

Возвращает массив, содержащий данные упаковки глифов.

<a id="entry-652735ba387474"></a>

### `font_get_transform(font_rid: RID) → Transform2D`

Модификаторы `const`

Возвращает 2D-преобразование, примененное к контурам шрифта.

<a id="entry-3106c720ba095d"></a>

### `font_get_underline_position(font_rid: RID, size: int) → float`

Модификаторы `const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-b5643cd41f619b"></a>

### `font_get_underline_thickness(font_rid: RID, size: int) → float`

Модификаторы `const`

Возвращает толщину подчеркивания в пикселях.

<a id="entry-6316707089908b"></a>

### `font_get_used_palette(font_rid: RID) → int`

Модификаторы `const`

Возвращает используемый индекс палитры.

<a id="entry-8191bda9be3cc7"></a>

### `font_get_variation_coordinates(font_rid: RID) → Dictionary`

Модификаторы `const`

Возвращает координаты вариации для указанной записи кэша шрифта. См. `font_supported_variation_list` для получения дополнительной информации.

<a id="entry-04c515fd3d82a7"></a>

### `font_get_weight(font_rid: RID) → int`

Модификаторы `const`

Возвращает жирность (начертание) шрифта. Значение в диапазоне `100...999`, нормальный шрифт — `400`, жирный шрифт — `700`.

<a id="entry-b566d6f32cbc5d"></a>

### `font_has_char(font_rid: RID, char: int) → bool`

Модификаторы `const`

Возвращает `true`, если в шрифте доступен символ Unicode `char`.

<a id="entry-88a4a9238e4f20"></a>

### `font_is_allow_system_fallback(font_rid: RID) → bool`

Модификаторы `const`

Возвращает `true`, если системные шрифты могут автоматически использоваться в качестве резервных.

<a id="entry-7badd3d399e5fd"></a>

### `font_is_force_autohinter(font_rid: RID) → bool`

Модификаторы `const`

Возвращает `true`, если поддерживается автохинтинг и он предпочтительнее встроенного хинтинга шрифта. Используется только динамическими шрифтами.

<a id="entry-f1a1ddcbb09826"></a>

### `font_is_language_supported(font_rid: RID, language: String) → bool`

Модификаторы `const`

Возвращает `true`, если шрифт поддерживает указанный язык (в виде [кода ISO 639](https://en.wikipedia.org/wiki/ISO_639-1)).

<a id="entry-f50238163453f9"></a>

### `font_is_modulate_color_glyphs(font_rid: RID) → bool`

Модификаторы `const`

Возвращает `true`, если при отрисовке цветных глифов шрифта применяется цветовая модуляция.

<a id="entry-c26dc81e1456db"></a>

### `font_is_multichannel_signed_distance_field(font_rid: RID) → bool`

Модификаторы `const`

Возвращает `true`, если глифы всех размеров визуализируются с использованием одного многоканального знакового поля расстояния, сгенерированного из динамических векторных данных шрифта.

<a id="entry-73589b8751536c"></a>

### `font_is_script_supported(font_rid: RID, script: String) → bool`

Модификаторы `const`

Возвращает `true`, если шрифт поддерживает указанный шрифт (в виде [кода ISO 15924](https://en.wikipedia.org/wiki/ISO_15924)).

<a id="entry-04c1a14dfeb8d3"></a>

### `font_remove_glyph(font_rid: RID, size: Vector2i, glyph: int) → void`

Удаляет указанную визуализированную информацию о глифе из записи кэша.
**Примечание:** Эта функция не удалит текстуры, связанные с глифами, используйте `font_remove_texture`, чтобы удалить их вручную.

<a id="entry-8110fda883ab1e"></a>

### `font_remove_kerning(font_rid: RID, size: int, glyph_pair: Vector2i) → void`

Удаляет переопределение кернинга для пары глифов.

<a id="entry-815c2f18b43951"></a>

### `font_remove_language_support_override(font_rid: RID, language: String) → void`

Удалить переопределение языковой поддержки.

<a id="entry-21b3a134d6779d"></a>

### `font_remove_script_support_override(font_rid: RID, script: String) → void`

Удаляет переопределение поддержки скриптов.

<a id="entry-16add93d0c975c"></a>

### `font_remove_size_cache(font_rid: RID, size: Vector2i) → void`

Удаляет указанный размер шрифта из записи кэша.

<a id="entry-0be3046c505bf3"></a>

### `font_remove_texture(font_rid: RID, size: Vector2i, texture_index: int) → void`

Удаляет указанную текстуру из записи кэша.
**Примечание:** Эта функция не удалит глифы, связанные с текстурой, удалите их вручную, используя `font_remove_glyph`.

<a id="entry-5bcf4716d6f24a"></a>

### `font_render_glyph(font_rid: RID, size: Vector2i, index: int) → void`

Отображает указанный глиф в текстуре кэша шрифта.

<a id="entry-251e5db055a885"></a>

### `font_render_range(font_rid: RID, size: Vector2i, start: int, end: int) → void`

Отображает диапазон символов в текстуру кэша шрифта.

<a id="entry-466b5c7437eea6"></a>

### `font_set_allow_system_fallback(font_rid: RID, allow_system_fallback: bool) → void`

Если задано значение `true`, системные шрифты могут автоматически использоваться в качестве резервных.

<a id="entry-2198562aed9264"></a>

### `font_set_antialiasing(font_rid: RID, antialiasing: int) → void`

Аргумент `antialiasing` · Перечисление `TextServer.FontAntialiasing`

Устанавливает режим сглаживания шрифтов.

<a id="entry-978f0b50dbbc43"></a>

### `font_set_ascent(font_rid: RID, size: int, ascent: float) → void`

Устанавливает высоту шрифта (количество пикселей над базовой линией).

<a id="entry-95e894c4a3e1d9"></a>

### `font_set_baseline_offset(font_rid: RID, baseline_offset: float) → void`

Устанавливает дополнительное смещение базовой линии (как часть высоты шрифта).

<a id="entry-ca8b1239a2aa37"></a>

### `font_set_data(font_rid: RID, data: PackedByteArray) → void`

Устанавливает исходные данные шрифта, например содержимое исходного файла динамического шрифта.

<a id="entry-ff2b73b8d68982"></a>

### `font_set_descent(font_rid: RID, size: int, descent: float) → void`

Устанавливает спуск шрифта (количество пикселей ниже базовой линии).

<a id="entry-4549ffd4f9d0fa"></a>

### `font_set_disable_embedded_bitmaps(font_rid: RID, disable_embedded_bitmaps: bool) → void`

Если задано значение `true`, загрузка встроенного растрового изображения шрифта отключена (только растровые и цветные шрифты игнорируют это свойство).

<a id="entry-e6abc6cb542d3d"></a>

### `font_set_embolden(font_rid: RID, strength: float) → void`

Устанавливает жирность шрифта. Если `strength` не равен нулю, жирность контуров шрифта увеличивается. Отрицательные значения уменьшают толщину контура.

<a id="entry-0b3874a8495c51"></a>

### `font_set_face_index(font_rid: RID, face_index: int) → void`

Устанавливает активный индекс начертания в коллекции TrueType / OpenType.

<a id="entry-82594d7a82730f"></a>

### `font_set_fixed_size(font_rid: RID, fixed_size: int) → void`

Устанавливает фиксированный размер растрового шрифта. Если установлено значение больше нуля, для всех размеров шрифта будет использоваться одна и та же запись кэша.

<a id="entry-2ac680c9fbd564"></a>

### `font_set_fixed_size_scale_mode(font_rid: RID, fixed_size_scale_mode: int) → void`

Аргумент `fixed_size_scale_mode` · Перечисление `TextServer.FixedSizeScaleMode`

Устанавливает режим масштабирования растрового шрифта. Это свойство используется только если `fixed_size` больше нуля.

<a id="entry-1de2547f4411b6"></a>

### `font_set_force_autohinter(font_rid: RID, force_autohinter: bool) → void`

Если установлено значение `true`, автоматическая подсказка имеет приоритет над встроенной подсказкой шрифта.

<a id="entry-000fe94d971e19"></a>

### `font_set_generate_mipmaps(font_rid: RID, generate_mipmaps: bool) → void`

Если установлено значение `true`, генерация MIP-текстуры шрифта включена.

<a id="entry-637c21d488e9cf"></a>

### `font_set_global_oversampling(oversampling: float) → void`

[text_server.h, строка 463](../source/servers/8fcbce955c7bf6.html#f5)

Этот метод ничего не даёт.

**deprecated** Вместо этого используйте избыточную выборку [Viewport](type-Viewport.md) или аргумент `oversampling` методов `draw_*`.

<a id="entry-e17e5709eb921a"></a>

### `font_set_glyph_advance(font_rid: RID, size: int, glyph: int, advance: Vector2) → void`

Устанавливает смещение глифа (смещение следующего глифа).
**Примечание:** Смещение для контуров глифов такое же, как и базовое смещение глифа, и не сохраняется.

<a id="entry-f98379dd0503ab"></a>

### `font_set_glyph_offset(font_rid: RID, size: Vector2i, glyph: int, offset: Vector2) → void`

Устанавливает смещение глифа от базовой линии.

<a id="entry-fb3fdc78554a81"></a>

### `font_set_glyph_size(font_rid: RID, size: Vector2i, glyph: int, gl_size: Vector2) → void`

Устанавливает размер глифа.

<a id="entry-ff4bbb2cf2fc9d"></a>

### `font_set_glyph_texture_idx(font_rid: RID, size: Vector2i, glyph: int, texture_idx: int) → void`

Устанавливает индекс кэшированной текстуры, содержащей глиф.

<a id="entry-22be77c089b3b3"></a>

### `font_set_glyph_uv_rect(font_rid: RID, size: Vector2i, glyph: int, uv_rect: Rect2) → void`

Устанавливает прямоугольник в кэшированной текстуре, содержащей глиф.

<a id="entry-5f6a18034d28a2"></a>

### `font_set_hinting(font_rid: RID, hinting: int) → void`

Аргумент `hinting` · Перечисление `TextServer.Hinting`

Устанавливает режим хинтинга шрифта. Используется только динамическими шрифтами.

<a id="entry-db8427d759d707"></a>

### `font_set_keep_rounding_remainders(font_rid: RID, keep_rounding_remainders: bool) → void`

Задает поведение округления позиции глифа. Если установлено значение `true`, при выравнивании глифов по границам пикселей остатки округления накапливаются для обеспечения более равномерного распределения глифов. Этот параметр не действует, если включено субпиксельное позиционирование.

<a id="entry-349bee2cfffe11"></a>

### `font_set_kerning(font_rid: RID, size: int, glyph_pair: Vector2i, kerning: Vector2) → void`

Устанавливает кернинг для пары глифов.

<a id="entry-78c051210a6082"></a>

### `font_set_language_support_override(font_rid: RID, language: String, supported: bool) → void`

Добавляет переопределение для `font_is_language_supported`.

<a id="entry-c7f22087ef21c1"></a>

### `font_set_modulate_color_glyphs(font_rid: RID, modulate: bool) → void`

Если установлено значение `true`, цветовая модуляция применяется при рисовании цветных глифов, в противном случае она применяется только к монохромным глифам.

<a id="entry-e6405d1b7a525c"></a>

### `font_set_msdf_pixel_range(font_rid: RID, msdf_pixel_range: int) → void`

Устанавливает ширину диапазона вокруг фигуры между минимальным и максимальным представимым знакомым расстоянием.

<a id="entry-086073b8019eff"></a>

### `font_set_msdf_size(font_rid: RID, msdf_size: int) → void`

Устанавливает размер исходного шрифта, используемого для генерации текстур MSDF.

<a id="entry-cb010e05544a84"></a>

### `font_set_multichannel_signed_distance_field(font_rid: RID, msdf: bool) → void`

Если установлено значение `true`, глифы всех размеров визуализируются с использованием одного многоканального знакового поля расстояния, сгенерированного из динамических векторных данных шрифта. Рендеринг MSDF позволяет отображать шрифт с любым коэффициентом масштабирования без размытия и без затрат на ЦП при изменении размера шрифта (поскольку шрифт больше не нужно растеризовать на ЦП). Недостатком является то, что хинтинг шрифтов недоступен в MSDF. Отсутствие хинтингов шрифтов может привести к менее четким и менее читаемым шрифтам при малых размерах.
**Примечание:** Рендеринг шрифтов MSDF некорректно визуализирует глифы с перекрывающимися формами. Перекрывающиеся формы недопустимы в соответствии со стандартом OpenType, но по-прежнему часто встречаются во многих файлах шрифтов, особенно в тех, которые конвертируются Google Fonts. Чтобы избежать проблем с перекрывающимися глифами, рассмотрите возможность загрузки файла шрифта непосредственно из литейного цеха вместо того, чтобы полагаться на Google Fonts.

<a id="entry-17639c778b2f4b"></a>

### `font_set_name(font_rid: RID, name: String) → void`

Задает имя семейства шрифтов.

<a id="entry-9b5623b6e8988d"></a>

### `font_set_opentype_feature_overrides(font_rid: RID, overrides: Dictionary) → void`

Устанавливает переопределение набора функций OpenType шрифта.

<a id="entry-13fb8299f1e5de"></a>

### `font_set_oversampling(font_rid: RID, oversampling: float) → void`

Положительное значение переопределяет коэффициент передискретизации области просмотра, в которой используется этот шрифт. См. `Viewport.oversampling`. Это значение не переопределяет параметр `oversampling` методов `draw_*`. Используется только динамическими шрифтами.

<a id="entry-f773a6eec403e0"></a>

### `font_set_palette_custom_colors(font_rid: RID, colors: PackedColorArray) → void`

Устанавливает массив пользовательских цветов для переопределения предопределенной палитры. Установите пустой массив, чтобы сбросить переопределения. Используйте `Color(0, 0, 0, 0)`, чтобы сохранить предопределенный цвет палитры на конкретной позиции.

<a id="entry-7b5b48a3a13632"></a>

### `font_set_scale(font_rid: RID, size: int, scale: float) → void`

Устанавливает коэффициент масштабирования цветного растрового шрифта.

<a id="entry-b7c527469af5bd"></a>

### `font_set_script_support_override(font_rid: RID, script: String, supported: bool) → void`

Добавляет переопределение для `font_is_script_supported`.

<a id="entry-5225fdddb54d1e"></a>

### `font_set_spacing(font_rid: RID, spacing: int, value: int) → void`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Устанавливает интервал для `spacing` на `value` в пикселях (не относительно размера шрифта).

<a id="entry-909c5d4a5b0761"></a>

### `font_set_stretch(font_rid: RID, weight: int) → void`

Устанавливает величину растяжения шрифта по сравнению с обычной шириной. Процентное значение между `50%` и `200%`.
**Примечание:** Это значение используется только для сопоставления шрифтов и не повлияет на рендеринг шрифтов. Вместо этого используйте `font_set_face_index`, `font_set_variation_coordinates` или `font_set_transform`.

<a id="entry-bb4c74034c2c6a"></a>

### `font_set_style(font_rid: RID, style: int) → void`

Аргумент `style` · Перечисление `TextServer.FontStyle` · Битовая маска `true`

Устанавливает флаги стиля шрифта.
**Примечание:** Это значение используется только для сопоставления шрифтов и не влияет на рендеринг шрифтов. Вместо этого используйте `font_set_face_index`, `font_set_variation_coordinates`, `font_set_embolden` или `font_set_transform`.

<a id="entry-f6343221f82b7f"></a>

### `font_set_style_name(font_rid: RID, name: String) → void`

Задает имя стиля шрифта.

<a id="entry-f0d3d31f58529e"></a>

### `font_set_subpixel_positioning(font_rid: RID, subpixel_positioning: int) → void`

Аргумент `subpixel_positioning` · Перечисление `TextServer.SubpixelPositioning`

Устанавливает режим позиционирования субпиксельных глифов шрифта.

<a id="entry-76ae4ba558ca44"></a>

### `font_set_texture_image(font_rid: RID, size: Vector2i, texture_index: int, image: Image) → void`

Устанавливает данные изображения текстуры кэша шрифта.

<a id="entry-5b3259695b753d"></a>

### `font_set_texture_offsets(font_rid: RID, size: Vector2i, texture_index: int, offset: PackedInt32Array) → void`

Устанавливает массив, содержащий данные упаковки глифов.

<a id="entry-a4eb006043e3d5"></a>

### `font_set_transform(font_rid: RID, transform: Transform2D) → void`

Устанавливает 2D-преобразование, применяемое к контурам шрифта, может использоваться для наклона, переворачивания и поворота глифов.
Например, чтобы имитировать курсивное начертание с помощью наклона, примените следующее преобразование `Transform2D(1.0, slant, 0.0, 1.0, 0.0, 0.0)`.

<a id="entry-722e7f11511b8a"></a>

### `font_set_underline_position(font_rid: RID, size: int, underline_position: float) → void`

Устанавливает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-a98d59bc7010ae"></a>

### `font_set_underline_thickness(font_rid: RID, size: int, underline_thickness: float) → void`

Задает толщину подчеркивания в пикселях.

<a id="entry-e701a555f88060"></a>

### `font_set_used_palette(font_rid: RID, index: int) → void`

Устанавливает используемый индекс палитры.

<a id="entry-aa62ffbbf54e09"></a>

### `font_set_variation_coordinates(font_rid: RID, variation_coordinates: Dictionary) → void`

Устанавливает координаты вариации для указанной записи кэша шрифта. См. `font_supported_variation_list` для получения дополнительной информации.

<a id="entry-a857e788e60383"></a>

### `font_set_weight(font_rid: RID, weight: int) → void`

Устанавливает толщину (жирность) шрифта. Значение в диапазоне `100...999`, нормальная толщина шрифта — `400`, жирная толщина шрифта — `700`.
**Примечание:** Это значение используется только для сопоставления шрифтов и не повлияет на рендеринг шрифта. Вместо этого используйте `font_set_face_index`, `font_set_variation_coordinates` или `font_set_embolden`.

<a id="entry-e03376796041d2"></a>

### `font_supported_feature_list(font_rid: RID) → Dictionary`

Модификаторы `const`

Возвращает словарь поддерживаемых функций OpenType.

<a id="entry-6b1cc62772133a"></a>

### `font_supported_variation_list(font_rid: RID) → Dictionary`

Модификаторы `const`

Возвращает словарь поддерживаемых вариационных координат OpenType.

<a id="entry-e61f8c58b61973"></a>

### `format_number(number: String, language: String = "") → String`

[text_server.cpp, строка 2134](../source/servers/9ca9b406833d56.html#f51)

Модификаторы `const`

Преобразует число из западного арабского языка (0..9) в систему счисления, используемую в указанном `language`.
Если `language` — пустая строка, будет использоваться активная локаль.

**deprecated** Вместо этого используйте `TranslationServer.format_number`.

<a id="entry-32a8063c42b8b4"></a>

### `free_rid(rid: RID) → void`

Освобождает объект, созданный этим [TextServer](type-TextServer.md).

<a id="entry-9d996c3e8753d8"></a>

### `get_features() → int`

Модификаторы `const`

Возвращает функции текстового сервера, см. `Feature`.

<a id="entry-9a423c415b6dca"></a>

### `get_hex_code_box_size(size: int, index: int) → Vector2`

[text_server.cpp, строка 747](../source/servers/9ca9b406833d56.html#f23)

Модификаторы `const`

Возвращает размер заменяющего символа (поле с шестнадцатеричным кодом символа, которое рисуется вместо недопустимых символов).

<a id="entry-9efaa408af96c8"></a>

### `get_name() → String`

Модификаторы `const`

Возвращает имя интерфейса сервера.

<a id="entry-7c218a2bbdcaaf"></a>

### `get_support_data() → PackedByteArray`

Модификаторы `const`

Возвращает базу данных TextServer по умолчанию (например, итераторы и словари прерываний ICU).

<a id="entry-9d32082708f00a"></a>

### `get_support_data_filename() → String`

Модификаторы `const`

Возвращает имя файла базы данных TextServer по умолчанию (например, итераторы и словари прерываний ICU).

<a id="entry-1d5648fc9cedbf"></a>

### `get_support_data_info() → String`

Модификаторы `const`

Возвращает описание базы данных TextServer (например, итераторов и словарей прерываний ICU).

<a id="entry-13d3999c40aee8"></a>

### `has(rid: RID) → bool`

Возвращает `true`, если `rid` является допустимым ресурсом, принадлежащим этому текстовому серверу.

<a id="entry-3dfd8c28d3a75b"></a>

### `has_feature(feature: int) → bool`

Модификаторы `const`

Аргумент `feature` · Перечисление `TextServer.Feature`

Возвращает `true`, если сервер поддерживает функцию.

<a id="entry-9efdba3507ab8e"></a>

### `is_confusable(string: String, dict: PackedStringArray) → int`

[text_server.h, строка 609](../source/servers/8fcbce955c7bf6.html#f8)

Модификаторы `const`

Возвращает индекс первой строки в `dict`, которую визуально можно спутать с `string`, или `-1`, если ничего не найдено.
**Примечание:** Этот метод не обнаруживает невидимые символы, для обнаружения подделки используйте его в сочетании с `spoof_check`.
**Примечание:** Всегда возвращает `-1`, если сервер не поддерживает функцию `FEATURE_UNICODE_SECURITY`.

<a id="entry-1d222fe03251c7"></a>

### `is_locale_right_to_left(locale: String) → bool`

Модификаторы `const`

Возвращает `true`, если язык написания — справа налево.

<a id="entry-047774b8a62c58"></a>

### `is_locale_using_support_data(locale: String) → bool`

[text_server.h, строка 264](../source/servers/8fcbce955c7bf6.html#f1)

Модификаторы `const`

Возвращает `true`, если локаль требует поддержки данных текстового сервера для переноса строк/слов.

<a id="entry-d2c758a0d64423"></a>

### `is_valid_identifier(string: String) → bool`

[text_server.cpp, строка 2384](../source/servers/9ca9b406833d56.html#f58)

Модификаторы `const`

Возвращает `true`, если `string` является допустимым идентификатором.
Если текстовый сервер поддерживает функцию `FEATURE_UNICODE_IDENTIFIERS`, допустимый идентификатор должен:
- Соответствовать форме нормализации C.
- Начинаться с символа Unicode класса XID_Start или `"_"`.
- Может содержать символы Unicode класса XID_Continue в других позициях.
- Использовать только рекомендуемые сценарии UAX #31 (смешанные сценарии разрешены).
Если функция `FEATURE_UNICODE_IDENTIFIERS` не поддерживается, допустимый идентификатор должен:
- Начинаться с символа Unicode класса XID_Start или `"_"`.
- Может содержать символы Unicode класса XID_Continue в других позициях.

<a id="entry-1b652d85d59029"></a>

### `is_valid_letter(unicode: int) → bool`

[text_server.cpp, строка 2388](../source/servers/9ca9b406833d56.html#f59)

Модификаторы `const`

Возвращает `true`, если указанная кодовая точка является допустимой буквой, т. е. принадлежит к категории Unicode «L».

<a id="entry-b46e747ab4b52d"></a>

### `load_support_data(filename: String) → bool`

Загружает необязательную базу данных TextServer (например, итераторы прерываний ICU и словари).
**Примечание:** Эту функцию следует вызывать до использования любых других функций TextServer, в противном случае она не даст никакого эффекта.

<a id="entry-0f252c6abdb435"></a>

### `name_to_tag(name: String) → int`

[text_server.cpp, строка 727](../source/servers/9ca9b406833d56.html#f20)

Модификаторы `const`

Преобразует заданное читаемое имя функции, варианта, шрифта или языка в тег OpenType.

<a id="entry-06f725381a369d"></a>

### `parse_number(number: String, language: String = "") → String`

[text_server.cpp, строка 2139](../source/servers/9ca9b406833d56.html#f52)

Модификаторы `const`

Преобразует `number` из системы счисления, используемой в заданном `language`, в западный арабский язык (0..9).
Если `language` — пустая строка, будет использоваться активная локаль.

**deprecated** Вместо этого используйте `TranslationServer.parse_number`.

<a id="entry-388357c3d11239"></a>

### `parse_structured_text(parser_type: int, args: Array, text: String) → Vector3i[]`

[text_server.cpp, строка 2150](../source/servers/9ca9b406833d56.html#f54)

Модификаторы `const`

Аргумент `parser_type` · Перечисление `TextServer.StructuredTextParser`

Реализация функции переопределения алгоритма BiDi по умолчанию.

<a id="entry-9ae7f9a0463a21"></a>

### `percent_sign(language: String = "") → String`

[text_server.cpp, строка 2144](../source/servers/9ca9b406833d56.html#f53)

Модификаторы `const`

Возвращает знак процента, используемый в заданном языке `language`.
Если `language` — пустая строка, будет использоваться активная локаль.

**deprecated** Вместо этого используйте `TranslationServer.get_percent_sign`.

<a id="entry-75311cbffd53b6"></a>

### `save_support_data(filename: String) → bool`

Модификаторы `const`

Сохраняет необязательную базу данных TextServer (например, итераторы и словари прерываний ICU) в файл.
**Примечание:** Эта функция используется во время экспорта проекта для включения базы данных TextServer.

<a id="entry-f94dad1e6feb7d"></a>

### `shaped_get_run_count(shaped: RID) → int`

Модификаторы `const`

Возвращает количество однородных текстовых фрагментов в буфере.

<a id="entry-4e7cd42989eec0"></a>

### `shaped_get_run_direction(shaped: RID, index: int) → int`

Модификаторы `const`

Перечисление результата `TextServer.Direction`

Возвращает направление выполнения текста `index` (в визуальном порядке).

<a id="entry-ece275310f6a1b"></a>

### `shaped_get_run_font_rid(shaped: RID, index: int) → RID`

Модификаторы `const`

Возвращает RID шрифта текстового потока `index` (в визуальном порядке).

<a id="entry-323c4d66ab520c"></a>

### `shaped_get_run_font_size(shaped: RID, index: int) → int`

Модификаторы `const`

Возвращает размер шрифта текстового фрагмента `index` (в визуальном порядке).

<a id="entry-562aca6b829b20"></a>

### `shaped_get_run_glyph_range(shaped: RID, index: int) → Vector2i`

Модификаторы `const`

Возвращает диапазон глифов для текстового прогона `index` (в визуальном порядке).

<a id="entry-4175c344ec842f"></a>

### `shaped_get_run_language(shaped: RID, index: int) → String`

Модификаторы `const`

Возвращает язык текста `index` (в визуальном порядке).

<a id="entry-a5d6d36d1ca8d0"></a>

### `shaped_get_run_object(shaped: RID, index: int) → Variant`

Модификаторы `const`

Возвращает внедренный объект текстового потока `index` (в визуальном порядке).

<a id="entry-1e68be0c7d694d"></a>

### `shaped_get_run_range(shaped: RID, index: int) → Vector2i`

Модификаторы `const`

Возвращает диапазон исходного текста для текстового прогона `index` (в визуальном порядке).

<a id="entry-90d48914fc144c"></a>

### `shaped_get_run_text(shaped: RID, index: int) → String`

Модификаторы `const`

Возвращает исходный текст текстового прогона `index` (в визуальном порядке).

<a id="entry-ec2007c94045e4"></a>

### `shaped_get_span_count(shaped: RID) → int`

Модификаторы `const`

Возвращает количество текстовых диапазонов, добавленных с помощью `shaped_text_add_string` или `shaped_text_add_object`.

<a id="entry-23ba14617f6ddc"></a>

### `shaped_get_span_embedded_object(shaped: RID, index: int) → Variant`

Модификаторы `const`

Возвращает текстовый встроенный ключ объекта.

<a id="entry-3bdda2daa2e3f3"></a>

### `shaped_get_span_meta(shaped: RID, index: int) → Variant`

Модификаторы `const`

Возвращает метаданные текстового диапазона.

<a id="entry-31ca9b8fc71b3c"></a>

### `shaped_get_span_object(shaped: RID, index: int) → Variant`

Модификаторы `const`

Возвращает встроенный ключ объекта текстового диапазона.

<a id="entry-9334b9771a5548"></a>

### `shaped_get_span_text(shaped: RID, index: int) → String`

Модификаторы `const`

Возвращает исходный текст диапазона текста.

<a id="entry-0c70effb683c63"></a>

### `shaped_get_text(shaped: RID) → String`

Модификаторы `const`

Возвращает исходный текст текстового буфера, включая символы замены объектов.

<a id="entry-7cc15b2c894dec"></a>

### `shaped_set_span_update_font(shaped: RID, index: int, fonts: RID[], size: int, opentype_features: Dictionary = {}) → void`

Изменяет шрифт текстового диапазона, размер шрифта и функции OpenType, не изменяя текст.

<a id="entry-b1516bee46ea09"></a>

### `shaped_text_add_object(shaped: RID, key: Variant, size: Vector2, inline_align: int = 5, length: int = 1, baseline: float = 0.0) → bool`

Аргумент `inline_align` · Перечисление `InlineAlignment`

Добавляет встроенный объект в текстовый буфер, `key` должен быть уникальным. В тексте объект представлен как `length` символов замены объекта.

<a id="entry-a67edb358aa0bb"></a>

### `shaped_text_add_string(shaped: RID, text: String, fonts: RID[], size: int, opentype_features: Dictionary = {}, language: String = "", meta: Variant = null) → bool`

Добавляет текстовый диапазон и шрифт для его отображения в текстовом буфере.

<a id="entry-c286dbc7beb1ed"></a>

### `shaped_text_clear(rid: RID) → void`

Очищает текстовый буфер (удаляет текст и встроенные объекты).

<a id="entry-bcaad90d559430"></a>

### `shaped_text_closest_character_pos(shaped: RID, pos: int) → int`

[text_server.cpp, строка 1721](../source/servers/9ca9b406833d56.html#f42)

Модификаторы `const`

Возвращает позицию составного символа, ближайшую к `pos`.

<a id="entry-c8461a4fbab36b"></a>

### `shaped_text_draw(shaped: RID, canvas: RID, pos: Vector2, clip_l: float = -1, clip_r: float = -1, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_server.cpp, строка 1750](../source/servers/9ca9b406833d56.html#f44)

Модификаторы `const`

Нарисуйте фигурный текст на холсте в заданном месте, используя `color`. `pos` указывает самую левую точку базовой линии (для горизонтального расположения) или самую верхнюю точку базовой линии (для вертикального расположения). Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
`clip_l` и`clip_r` являются смещениями относительно `pos`, направленными вправо при горизонтальном расположении и вниз при вертикальном расположении. Если `clip_l` не отрицателен, глифы, начинающиеся до смещения, обрезаются. Если `clip_r` не является отрицательным, глифы, заканчивающиеся после смещения, обрезаются.

<a id="entry-7f336b6514d133"></a>

### `shaped_text_draw_outline(shaped: RID, canvas: RID, pos: Vector2, clip_l: float = -1, clip_r: float = -1, outline_size: int = 1, color: Color = Color(1, 1, 1, 1), oversampling: float = 0.0) → void`

[text_server.cpp, строка 1847](../source/servers/9ca9b406833d56.html#f45)

Модификаторы `const`

Нарисуйте контур сформированного текста на холсте в заданной позиции, используя `color`. `pos` указывает самую левую точку базовой линии (для горизонтального расположения) или самую верхнюю точку базовой линии (для вертикального расположения). Если `oversampling` больше нуля, он используется как коэффициент передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.
`clip_l` и `clip_r` являются смещениями относительно `pos`, направленными вправо при горизонтальном расположении и вниз при вертикальном расположении. Если `clip_l` не отрицателен, глифы, начинающиеся до смещения, обрезаются. Если `clip_r` не является отрицательным, глифы, заканчивающиеся после смещения, обрезаются.

<a id="entry-ec414978614a71"></a>

### `shaped_text_duplicate(rid: RID) → RID`

Дублирует текстовый буфер заданной формы.

<a id="entry-3ed2e7b551800e"></a>

### `shaped_text_fit_to_width(shaped: RID, width: float, justification_flags: int = 3) → float`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Изменяет ширину текста до указанной ширины, возвращает новую ширину текста.

<a id="entry-f5257c8b9ed205"></a>

### `shaped_text_get_ascent(shaped: RID) → float`

Модификаторы `const`

Возвращает подъем текста (количество пикселей над базовой линией для горизонтальной компоновки или слева от базовой линии для вертикальной).
**Примечание:** Общий подъем может быть выше подъема шрифта, если некоторые глифы смещены от базовой линии.

<a id="entry-e6cf2824955d4a"></a>

### `shaped_text_get_carets(shaped: RID, position: int) → Dictionary`

[text_server.cpp, строка 1254](../source/servers/9ca9b406833d56.html#f30)

Модификаторы `const`

Возвращает формы кареток, соответствующие смещению символа `position` в тексте. Возвращаемая форма каретки — прямоугольник шириной в 1 пиксель.

<a id="entry-71c57f67578f56"></a>

### `shaped_text_get_character_breaks(shaped: RID) → PackedInt32Array`

Модификаторы `const`

Возвращает массив границ составных символов.

<a id="entry-7f5970d9fa860d"></a>

### `shaped_text_get_custom_ellipsis(shaped: RID) → int`

Модификаторы `const`

Возвращает символ многоточия, используемый для обрезки текста.

<a id="entry-ae91eca77bf860"></a>

### `shaped_text_get_custom_punctuation(shaped: RID) → String`

Модификаторы `const`

Возвращает список пользовательских знаков препинания, используемых для разбиения слов. Если задана пустая строка, используются значения по умолчанию сервера.

<a id="entry-44406cb528c45e"></a>

### `shaped_text_get_descent(shaped: RID) → float`

Модификаторы `const`

Возвращает спуск текста (количество пикселей ниже базовой линии для горизонтальной компоновки или справа от базовой линии для вертикальной).
**Примечание:** Общий спуск может быть выше спуска шрифта, если некоторые глифы смещены от базовой линии.

<a id="entry-51774bba8ba13a"></a>

### `shaped_text_get_direction(shaped: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.Direction`

Возвращает направление текста.

<a id="entry-996592e217b35a"></a>

### `shaped_text_get_dominant_direction_in_range(shaped: RID, start: int, end: int) → int`

[text_server.cpp, строка 1425](../source/servers/9ca9b406833d56.html#f32)

Модификаторы `const`

Перечисление результата `TextServer.Direction`

Возвращает доминирующее направление в диапазоне текста.

<a id="entry-728a645d4b3747"></a>

### `shaped_text_get_ellipsis_glyph_count(shaped: RID) → int`

Модификаторы `const`

Возвращает количество глифов в многоточии.

<a id="entry-f5eaf8121e9b03"></a>

### `shaped_text_get_ellipsis_glyphs(shaped: RID) → Dictionary[]`

Модификаторы `const`

Возвращает массив глифов в многоточии.

<a id="entry-72e5a743e32fc0"></a>

### `shaped_text_get_ellipsis_pos(shaped: RID) → int`

Модификаторы `const`

Возвращает положение многоточия.

<a id="entry-7c038082aa7ad4"></a>

### `shaped_text_get_glyph_count(shaped: RID) → int`

Модификаторы `const`

Возвращает количество глифов в буфере.

<a id="entry-6a99cdf548a365"></a>

### `shaped_text_get_glyphs(shaped: RID) → Dictionary[]`

Модификаторы `const`

Возвращает массив глифов в визуальном порядке.

<a id="entry-028a8a672d7773"></a>

### `shaped_text_get_grapheme_bounds(shaped: RID, pos: int) → Vector2`

[text_server.cpp, строка 1653](../source/servers/9ca9b406833d56.html#f37)

Модификаторы `const`

Возвращает границы составного символа как смещения от начала строки.

<a id="entry-97245e9fab0274"></a>

### `shaped_text_get_inferred_direction(shaped: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.Direction`

Возвращает направление текста, выведенное алгоритмом BiDi.

<a id="entry-62b63ebc283b11"></a>

### `shaped_text_get_line_breaks(shaped: RID, width: float, start: int = 0, break_flags: int = 3) → PackedInt32Array`

[text_server.cpp, строка 1034](../source/servers/9ca9b406833d56.html#f28)

Модификаторы `const`

Аргумент `break_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Разбивает текст на строки и возвращает диапазоны символов для каждой строки.

<a id="entry-4f3b72756f34bc"></a>

### `shaped_text_get_line_breaks_adv(shaped: RID, width: PackedFloat32Array, start: int = 0, once: bool = true, break_flags: int = 3) → PackedInt32Array`

[text_server.cpp, строка 840](../source/servers/9ca9b406833d56.html#f27)

Модификаторы `const`

Аргумент `break_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Разбивает текст на строки и столбцы. Возвращает диапазоны символов для каждого сегмента.

<a id="entry-fecdf8eca3d238"></a>

### `shaped_text_get_object_glyph(shaped: RID, key: Variant) → int`

Модификаторы `const`

Возвращает индекс глифа встроенного объекта.

<a id="entry-0ba913a6811302"></a>

### `shaped_text_get_object_range(shaped: RID, key: Variant) → Vector2i`

Модификаторы `const`

Возвращает диапазон символов встроенного объекта.

<a id="entry-057ea02540bb10"></a>

### `shaped_text_get_object_rect(shaped: RID, key: Variant) → Rect2`

Модификаторы `const`

Возвращает ограничивающий прямоугольник встроенного объекта.

<a id="entry-983914f86f6d83"></a>

### `shaped_text_get_objects(shaped: RID) → Array`

Модификаторы `const`

Возвращает массив встроенных объектов.

<a id="entry-0587df893b0877"></a>

### `shaped_text_get_orientation(shaped: RID) → int`

Модификаторы `const`

Перечисление результата `TextServer.Orientation`

Возвращает ориентацию текста.

<a id="entry-9cf9e0f2359432"></a>

### `shaped_text_get_parent(shaped: RID) → RID`

Модификаторы `const`

Возвращает родительский буфер, из которого взята подстрока.

<a id="entry-c3383c703b5580"></a>

### `shaped_text_get_preserve_control(shaped: RID) → bool`

Модификаторы `const`

Возвращает `true`, если текстовый буфер настроен для отображения управляющих символов.

<a id="entry-82f8a24110d560"></a>

### `shaped_text_get_preserve_invalid(shaped: RID) → bool`

Модификаторы `const`

Возвращает `true`, если текстовый буфер настроен на отображение шестнадцатеричных кодов вместо недопустимых символов.
**Примечание:** Если установлено значение `false`, вместо недопустимых символов ничего не отображается.

<a id="entry-b084d891e2fa85"></a>

### `shaped_text_get_range(shaped: RID) → Vector2i`

Модификаторы `const`

Возвращает диапазон символов буфера подстроки в родительском буфере.

<a id="entry-e9da9148f6c456"></a>

### `shaped_text_get_selection(shaped: RID, start: int, end: int) → PackedVector2Array`

[text_server.cpp, строка 1467](../source/servers/9ca9b406833d56.html#f34)

Модификаторы `const`

Возвращает прямоугольники выделения для указанного диапазона символов.

<a id="entry-d4dd93ec14b01d"></a>

### `shaped_text_get_size(shaped: RID) → Vector2`

Модификаторы `const`

Возвращает размер текста.

<a id="entry-75860442304a7c"></a>

### `shaped_text_get_spacing(shaped: RID, spacing: int) → int`

Модификаторы `const`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Возвращает дополнительный интервал, добавленный между глифами или линиями в пикселях.

<a id="entry-824fd385ff1170"></a>

### `shaped_text_get_trim_pos(shaped: RID) → int`

Модификаторы `const`

Возвращает положение обрезки выхода за пределы.

<a id="entry-eafd114e65d6d8"></a>

### `shaped_text_get_underline_position(shaped: RID) → float`

Модификаторы `const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-cfdd0612158ddf"></a>

### `shaped_text_get_underline_thickness(shaped: RID) → float`

Модификаторы `const`

Возвращает толщину подчеркивания.

<a id="entry-efa1f8a1ef0bb7"></a>

### `shaped_text_get_width(shaped: RID) → float`

Модификаторы `const`

Возвращает ширину (для горизонтального расположения) или высоту (для вертикального расположения) текста.

<a id="entry-e15271459d4380"></a>

### `shaped_text_get_word_breaks(shaped: RID, grapheme_flags: int = 264, skip_grapheme_flags: int = 4) → PackedInt32Array`

[text_server.cpp, строка 1221](../source/servers/9ca9b406833d56.html#f29)

Модификаторы `const`

Аргумент `grapheme_flags` · Перечисление `TextServer.GraphemeFlag` · Битовая маска `true`

Аргумент `skip_grapheme_flags` · Перечисление `TextServer.GraphemeFlag` · Битовая маска `true`

Разбивает текст на слова и возвращает массив диапазонов символов. Используйте `grapheme_flags`, чтобы задать, какие символы используются для разбиения.

<a id="entry-f79103c48bfe8a"></a>

### `shaped_text_has_object(shaped: RID, key: Variant) → bool`

Модификаторы `const`

Возвращает `true`, если объект с `key` встроен в этот текстовый буфер заданной формы.

<a id="entry-7d200754dab697"></a>

### `shaped_text_has_visible_chars(shaped: RID) → bool`

[text_server.cpp, строка 825](../source/servers/9ca9b406833d56.html#f26)

Модификаторы `const`

Возвращает `true`, если текстовый буфер содержит какие-либо видимые символы.

<a id="entry-8b7ca88d1fb08f"></a>

### `shaped_text_hit_test_grapheme(shaped: RID, coords: float) → int`

[text_server.cpp, строка 1541](../source/servers/9ca9b406833d56.html#f35)

Модификаторы `const`

Возвращает индекс графемы с указанным смещением пикселей относительно базовой линии или `-1`, если ничего не найдено.

<a id="entry-876c6a3ac694bc"></a>

### `shaped_text_hit_test_position(shaped: RID, coords: float) → int`

[text_server.cpp, строка 1559](../source/servers/9ca9b406833d56.html#f36)

Модификаторы `const`

Возвращает смещение символа каретки на указанное смещение пикселей на базовой линии. Эта функция всегда возвращает допустимую позицию.

<a id="entry-106483a3a04d38"></a>

### `shaped_text_is_ready(shaped: RID) → bool`

Модификаторы `const`

Возвращает `true`, если буфер успешно сформирован.

<a id="entry-901eb53674177c"></a>

### `shaped_text_next_character_pos(shaped: RID, pos: int) → int`

[text_server.cpp, строка 1709](../source/servers/9ca9b406833d56.html#f41)

Модификаторы `const`

Возвращает конечную позицию составного символа, ближайшую к `pos`.

<a id="entry-0ad2b17dd9f9fe"></a>

### `shaped_text_next_grapheme_pos(shaped: RID, pos: int) → int`

[text_server.cpp, строка 1674](../source/servers/9ca9b406833d56.html#f38)

Модификаторы `const`

Возвращает конечную позицию графемы, ближайшую к `pos`.

<a id="entry-271a2bc94db0c2"></a>

### `shaped_text_overrun_trim_to_width(shaped: RID, width: float = 0, overrun_trim_flags: int = 0) → void`

Аргумент `overrun_trim_flags` · Перечисление `TextServer.TextOverrunFlag` · Битовая маска `true`

Обрезает текст, если он превышает заданную ширину.

<a id="entry-38c853bc738466"></a>

### `shaped_text_prev_character_pos(shaped: RID, pos: int) → int`

[text_server.cpp, строка 1697](../source/servers/9ca9b406833d56.html#f40)

Модификаторы `const`

Возвращает начальную позицию составного символа, ближайшую к `pos`.

<a id="entry-185d59b930824a"></a>

### `shaped_text_prev_grapheme_pos(shaped: RID, pos: int) → int`

[text_server.cpp, строка 1685](../source/servers/9ca9b406833d56.html#f39)

Модификаторы `const`

Возвращает начальную позицию графемы, ближайшую к `pos`.

<a id="entry-6c69e77d841d1b"></a>

### `shaped_text_resize_object(shaped: RID, key: Variant, size: Vector2, inline_align: int = 5, baseline: float = 0.0) → bool`

Аргумент `inline_align` · Перечисление `InlineAlignment`

Устанавливает новый размер и выравнивание внедренного объекта.

<a id="entry-b0f2fb13e6dd62"></a>

### `shaped_text_set_bidi_override(shaped: RID, override: Array) → void`

Переопределяет BiDi для структурированного текста.
Диапазоны переопределения должны охватывать весь исходный текст без перекрытий. Алгоритм BiDi будет использоваться для каждого диапазона отдельно.

<a id="entry-3353fbba2e06b3"></a>

### `shaped_text_set_custom_ellipsis(shaped: RID, char: int) → void`

Устанавливает символ многоточия, используемый для обрезки текста.

<a id="entry-d24635599c6e18"></a>

### `shaped_text_set_custom_punctuation(shaped: RID, punct: String) → void`

Задает список пользовательских знаков препинания, используемых для разрыва слов. Если задана пустая строка, используются значения по умолчанию сервера.

<a id="entry-5c6d4ca496a572"></a>

### `shaped_text_set_direction(shaped: RID, direction: int = 0) → void`

Аргумент `direction` · Перечисление `TextServer.Direction`

Устанавливает желаемое направление текста. Если установлено значение `DIRECTION_AUTO`, направление будет определяться на основе содержимого буфера и текущей локали.
**Примечание:** Направление игнорируется, если сервер не поддерживает функцию `FEATURE_BIDI_LAYOUT` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).

<a id="entry-aafb95d1ceb6cc"></a>

### `shaped_text_set_orientation(shaped: RID, orientation: int = 0) → void`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Устанавливает желаемую ориентацию текста.
**Примечание:** Ориентация игнорируется, если сервер не поддерживает функцию `FEATURE_VERTICAL_LAYOUT` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).

<a id="entry-683869b2263e08"></a>

### `shaped_text_set_preserve_control(shaped: RID, enabled: bool) → void`

Если установлено значение `true`, текстовый буфер будет отображать управляющие символы.

<a id="entry-26718ce8303d1f"></a>

### `shaped_text_set_preserve_invalid(shaped: RID, enabled: bool) → void`

Если установлено значение `true`, текстовый буфер будет отображать недопустимые символы в виде шестнадцатеричных кодов, в противном случае ничего не отображается.

<a id="entry-835c9b9a3d2f8f"></a>

### `shaped_text_set_spacing(shaped: RID, spacing: int, value: int) → void`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Устанавливает дополнительный интервал между глифами или линиями в пикселях.

<a id="entry-e001cb1e36c072"></a>

### `shaped_text_shape(shaped: RID) → bool`

Формирует буфер, если он не сформирован. Возвращает `true`, если строка сформирована успешно.
**Примечание:** Нет необходимости вызывать эту функцию вручную, буфер будет сформирован автоматически, как только будут запрошены какие-либо его выходные данные.

<a id="entry-c756625782a5ea"></a>

### `shaped_text_sort_logical(shaped: RID) → Dictionary[]`

Возвращает текстовые глифы в логическом порядке.

<a id="entry-1029b109d9fac1"></a>

### `shaped_text_substr(shaped: RID, start: int, length: int) → RID`

Модификаторы `const`

Возвращает текстовый буфер для подстроки текста в текстовом буфере `shaped` (включая встроенные объекты).

<a id="entry-30099bae3a6eb7"></a>

### `shaped_text_tab_align(shaped: RID, tab_stops: PackedFloat32Array) → float`

Выравнивает сформированный текст по заданным позициям табуляции.

<a id="entry-085b8fdc9c0280"></a>

### `spoof_check(string: String) → bool`

[text_server.h, строка 610](../source/servers/8fcbce955c7bf6.html#f9)

Модификаторы `const`

Возвращает `true`, если `string` скорее всего является попыткой запутать читателя.
**Примечание:** Всегда возвращает `false`, если сервер не поддерживает функцию `FEATURE_UNICODE_SECURITY`.

<a id="entry-ccd72c497fd408"></a>

### `string_get_character_breaks(string: String, language: String = "") → PackedInt32Array`

[text_server.cpp, строка 1739](../source/servers/9ca9b406833d56.html#f43)

Модификаторы `const`

Возвращает массив границ составных символов.


```
var ts = TextServerManager.get_primary_interface()
print(ts.string_get_character_breaks("Test ❤️‍🔥 Test")) # Prints [1, 2, 3, 4, 5, 9, 10, 11, 12, 13, 14]
```

<a id="entry-d72ed8e574a11c"></a>

### `string_get_word_breaks(string: String, language: String = "", chars_per_line: int = 0) → PackedInt32Array`

Модификаторы `const`

Возвращает массив границ разрывов слов. Элементы в возвращаемом массиве являются смещениями начала и конца слов. Поэтому длина массива всегда четная.
Когда `chars_per_line` больше нуля, вместо этого возвращаются границы разрывов строк.


```
var ts = TextServerManager.get_primary_interface()
# Соответствует подстрокам "The", "Godot", "Engine", и "4".
print(ts.string_get_word_breaks("The Godot Engine, 4")) # Prints [0, 3, 4, 9, 10, 16, 18, 19]
# Соответствует подстрокам "The", "Godot", "Engin", и"e, 4".
print(ts.string_get_word_breaks("The Godot Engine, 4", "en", 5)) # Prints [0, 3, 4, 9, 10, 15, 15, 19]
# Соответствует подстрокам "The Godot" и"Engine, 4".
print(ts.string_get_word_breaks("The Godot Engine, 4", "en", 10)) # Prints [0, 9, 10, 19]
```

<a id="entry-4e5cd3c9099c96"></a>

### `string_to_lower(string: String, language: String = "") → String`

Модификаторы `const`

Возвращает строку, преобразованную в `нижний регистр`.
**Примечание:** Регистр зависит от локали и контекста, если сервер поддерживает функцию `FEATURE_CONTEXT_SENSITIVE_CASE_CONVERSION` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).
**Примечание:** Результат может быть длиннее или короче исходного.

<a id="entry-4770a6f0a422c7"></a>

### `string_to_title(string: String, language: String = "") → String`

Модификаторы `const`

Возвращает строку, преобразованную в регистр заголовка `Title Case`.
**Примечание:** Регистр зависит от локали и контекста, если сервер поддерживает функцию `FEATURE_CONTEXT_SENSITIVE_CASE_CONVERSION` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).
**Примечание:** Результат может быть длиннее или короче исходного.

<a id="entry-b8c77d9de7e1a3"></a>

### `string_to_upper(string: String, language: String = "") → String`

Модификаторы `const`

Возвращает строку, преобразованную в `UPPERCASE`.
**Примечание:** Регистр зависит от локали и контекста, если сервер поддерживает функцию `FEATURE_CONTEXT_SENSITIVE_CASE_CONVERSION` (поддерживается [TextServerAdvanced](type-TextServerAdvanced.md)).
**Примечание:** Результат может быть длиннее или короче исходного.

<a id="entry-3af7c8e6a3e56b"></a>

### `strip_diacritics(string: String) → String`

[text_server.cpp, строка 2119](../source/servers/9ca9b406833d56.html#f50)

Модификаторы `const`

Удаляет диакритические знаки из строки.
**Примечание:** Результат может быть длиннее или короче оригинала.

<a id="entry-960667cb016f99"></a>

### `tag_to_name(tag: int) → String`

[text_server.cpp, строка 739](../source/servers/9ca9b406833d56.html#f22)

Модификаторы `const`

Преобразует заданный тег OpenType в читаемое имя элемента, варианта, шрифта или языка.

## Константы и перечисления

<a id="entry-c884a48503476a"></a>

### `FONT_ANTIALIASING_NONE`

Значение `0` · Перечисление `FontAntialiasing`

Глифы шрифта растрируются как 1-битные битовые изображения.

<a id="entry-c1944e91e9c7c5"></a>

### `FONT_ANTIALIASING_GRAY`

Значение `1` · Перечисление `FontAntialiasing`

Глифы шрифта растрируются как 8-битные сглаженные растровые изображения в оттенках серого.

<a id="entry-de616f4375b744"></a>

### `FONT_ANTIALIASING_LCD`

Значение `2` · Перечисление `FontAntialiasing`

Шрифтовые глифы растрируются для ЖК-экранов.
Макет субпикселей ЖК-дисплея определяется значением параметра `ProjectSettings.gui/theme/lcd_subpixel_layout`.
Режим сглаживания субпикселей ЖК-дисплея подходит только для отображения горизонтального немасштабированного текста в 2D.

<a id="entry-85bcde8469a239"></a>

### `FONT_LCD_SUBPIXEL_LAYOUT_NONE`

Значение `0` · Перечисление `FontLCDSubpixelLayout`

Неизвестная или неподдерживаемая компоновка субпикселей, сглаживание субпикселей ЖК-дисплея отключено.

<a id="entry-6d021be593399b"></a>

### `FONT_LCD_SUBPIXEL_LAYOUT_HRGB`

Значение `1` · Перечисление `FontLCDSubpixelLayout`

Горизонтальная компоновка субпикселей RGB.

<a id="entry-8d00e46677d2ef"></a>

### `FONT_LCD_SUBPIXEL_LAYOUT_HBGR`

Значение `2` · Перечисление `FontLCDSubpixelLayout`

Горизонтальная компоновка субпикселей BGR.

<a id="entry-f04b7fdae45ec8"></a>

### `FONT_LCD_SUBPIXEL_LAYOUT_VRGB`

Значение `3` · Перечисление `FontLCDSubpixelLayout`

Вертикальная компоновка субпикселей RGB.

<a id="entry-aa1272591b1379"></a>

### `FONT_LCD_SUBPIXEL_LAYOUT_VBGR`

Значение `4` · Перечисление `FontLCDSubpixelLayout`

Вертикальная компоновка субпикселей BGR.

<a id="entry-85e9cf5a67007f"></a>

### `FONT_LCD_SUBPIXEL_LAYOUT_MAX`

Значение `5` · Перечисление `FontLCDSubpixelLayout`

Представляет размер перечисления `FontLCDSubpixelLayout`.

<a id="entry-c16a966768dc55"></a>

### `DIRECTION_AUTO`

Значение `0` · Перечисление `Direction`

Направление текста определяется на основе содержимого и текущего языка.

<a id="entry-f8aeeb3a419b17"></a>

### `DIRECTION_LTR`

Значение `1` · Перечисление `Direction`

Текст пишется слева направо.

<a id="entry-67ae8c4148082d"></a>

### `DIRECTION_RTL`

Значение `2` · Перечисление `Direction`

Текст пишется справа налево.

<a id="entry-f0eb4fb7c85aca"></a>

### `DIRECTION_INHERITED`

Значение `3` · Перечисление `Direction`

Направление написания текста совпадает с направлением написания базовой строки. Используется только для переопределения BiDi.

<a id="entry-846c774d7b15a6"></a>

### `ORIENTATION_HORIZONTAL`

Значение `0` · Перечисление `Orientation`

Текст написан горизонтально.

<a id="entry-4fba8efb1cbbf8"></a>

### `ORIENTATION_VERTICAL`

Значение `1` · Перечисление `Orientation`

Текст слева направо пишется вертикально сверху вниз.
Текст справа налево пишется вертикально снизу вверх.

<a id="entry-b6ac9b6d26aad6"></a>

### `JUSTIFICATION_NONE`

Значение `0` · Перечисление `JustificationFlag` · Битовая маска `true`

Не выравнивайте текст по ширине.

<a id="entry-8735eef3ee76c7"></a>

### `JUSTIFICATION_KASHIDA`

Значение `1` · Перечисление `JustificationFlag` · Битовая маска `true`

Выравнивание текста по ширине путем добавления и удаления кашида.

<a id="entry-cba208f4a88ed7"></a>

### `JUSTIFICATION_WORD_BOUND`

Значение `2` · Перечисление `JustificationFlag` · Битовая маска `true`

Выровняйте текст по ширине, изменив ширину пробелов между словами.

<a id="entry-d6e90841a9a6c0"></a>

### `JUSTIFICATION_TRIM_EDGE_SPACES`

Значение `4` · Перечисление `JustificationFlag` · Битовая маска `true`

Удалите конечные и начальные пробелы из выровненного текста.

<a id="entry-9ff87aa9f74918"></a>

### `JUSTIFICATION_AFTER_LAST_TAB`

Значение `8` · Перечисление `JustificationFlag` · Битовая маска `true`

Выравнивание следует применять только к части текста после последней табуляции.

<a id="entry-c050488f703154"></a>

### `JUSTIFICATION_CONSTRAIN_ELLIPSIS`

Значение `16` · Перечисление `JustificationFlag` · Битовая маска `true`

Примените выравнивание к обрезанной строке с многоточием.

<a id="entry-de0f1322a9f099"></a>

### `JUSTIFICATION_SKIP_LAST_LINE`

Значение `32` · Перечисление `JustificationFlag` · Битовая маска `true`

Не применяйте выравнивание к последней строке абзаца.

<a id="entry-cabcadc185868e"></a>

### `JUSTIFICATION_SKIP_LAST_LINE_WITH_VISIBLE_CHARS`

Значение `64` · Перечисление `JustificationFlag` · Битовая маска `true`

Не применять выравнивание к последней строке абзаца с видимыми символами (имеет приоритет над `JUSTIFICATION_SKIP_LAST_LINE`).

<a id="entry-35bfda76cc38ed"></a>

### `JUSTIFICATION_DO_NOT_SKIP_SINGLE_LINE`

Значение `128` · Перечисление `JustificationFlag` · Битовая маска `true`

Всегда применяйте выравнивание к абзацам с одной строкой (`JUSTIFICATION_SKIP_LAST_LINE` и `JUSTIFICATION_SKIP_LAST_LINE_WITH_VISIBLE_CHARS` игнорируются).

<a id="entry-a17b7cfbcea762"></a>

### `AUTOWRAP_OFF`

Значение `0` · Перечисление `AutowrapMode`

Автообертывание отключено.

<a id="entry-e0439c51e8fa85"></a>

### `AUTOWRAP_ARBITRARY`

Значение `1` · Перечисление `AutowrapMode`

Оборачивает текст внутри ограничивающего прямоугольника узла, позволяя разрывать строки в произвольных местах, что полезно, когда доступно очень ограниченное пространство.

<a id="entry-18af94d38babc2"></a>

### `AUTOWRAP_WORD`

Значение `2` · Перечисление `AutowrapMode`

Оборачивает текст внутри ограничивающего прямоугольника узла, используя мягкое разделение между словами.

<a id="entry-946d6c7e61d8f5"></a>

### `AUTOWRAP_WORD_SMART`

Значение `3` · Перечисление `AutowrapMode`

Действует аналогично `AUTOWRAP_WORD`, но принудительно разбивает слово, если это отдельное слово не помещается в одну строку.

<a id="entry-8b74daa58a0873"></a>

### `BREAK_NONE`

Значение `0` · Перечисление `LineBreakFlag` · Битовая маска `true`

Не прерывайте линию.

<a id="entry-e1933992655e89"></a>

### `BREAK_MANDATORY`

Значение `1` · Перечисление `LineBreakFlag` · Битовая маска `true`

Разрыв строки выполняется в местах, где присутствуют обязательные символы разрыва строки (например, `"\n"`).

<a id="entry-cedeab44668fc0"></a>

### `BREAK_WORD_BOUND`

Значение `2` · Перечисление `LineBreakFlag` · Битовая маска `true`

Разорвите границу между словами.

<a id="entry-0e5b614a1dea53"></a>

### `BREAK_GRAPHEME_BOUND`

Значение `4` · Перечисление `LineBreakFlag` · Битовая маска `true`

Разорвите линию между любыми не связанными между собой графемами.

<a id="entry-dee7615e78d40d"></a>

### `BREAK_ADAPTIVE`

Значение `8` · Перечисление `LineBreakFlag` · Битовая маска `true`

Следует использовать только в сочетании с `BREAK_WORD_BOUND`, разрывать линию между любыми не связанными между собой графемами, если разрыв между словами невозможен.

<a id="entry-7d0270f054fb26"></a>

### `BREAK_TRIM_EDGE_SPACES`

Значение `16` · Перечисление `LineBreakFlag` · Битовая маска `true`

Удалите краевые пробелы из ломаных отрезков.

**deprecated** Вместо этого используйте `BREAK_TRIM_START_EDGE_SPACES | BREAK_TRIM_END_EDGE_SPACES`.

<a id="entry-cc3a300915a54b"></a>

### `BREAK_TRIM_INDENT`

Значение `32` · Перечисление `LineBreakFlag` · Битовая маска `true`

Вычтите ширину отступа первой строки из ширины всех строк после первой.

<a id="entry-de1317ce1a21fa"></a>

### `BREAK_TRIM_START_EDGE_SPACES`

Значение `64` · Перечисление `LineBreakFlag` · Битовая маска `true`

Удалите пробелы и символы переноса строки из начала сегментов разорванной строки.
Например, после переноса строки второй сегмент следующего текста `test \n next` будет `next` если флаг установлен, и ` next`, если он не установлен.

<a id="entry-37523a745a0ea7"></a>

### `BREAK_TRIM_END_EDGE_SPACES`

Значение `128` · Перечисление `LineBreakFlag` · Битовая маска `true`

Удалите пробелы и символы переноса строки из конца разорванных сегментов строки.
Например, после переноса строки первый сегмент следующего текста `test \n next` будет `test` если флаг установлен, и `test \n`, если он не установлен.

<a id="entry-16b0812abf29d4"></a>

### `VC_CHARS_BEFORE_SHAPING`

Значение `0` · Перечисление `VisibleCharactersBehavior`

Обрезает текст перед формированием. Например, увеличение значения `Label.visible_characters` или `RichTextLabel.visible_characters` визуально идентично вводу текста.
**Примечание:** В этом режиме обрезанный текст вообще не обрабатывается. Он не учитывается при переносе строк и расчетах размера.

<a id="entry-79195a4bf64df2"></a>

### `VC_CHARS_AFTER_SHAPING`

Значение `1` · Перечисление `VisibleCharactersBehavior`

Отображает глифы, сопоставленные с первыми символами `Label.visible_characters` или `RichTextLabel.visible_characters` с начала текста.

<a id="entry-e97c99a517f174"></a>

### `VC_GLYPHS_AUTO`

Значение `2` · Перечисление `VisibleCharactersBehavior`

Отображает глифы `Label.visible_ratio` или `RichTextLabel.visible_ratio`, начиная слева или справа, в зависимости от значения `Control.layout_direction`.

<a id="entry-6146a0b98cfaed"></a>

### `VC_GLYPHS_LTR`

Значение `3` · Перечисление `VisibleCharactersBehavior`

Отображает глифы `Label.visible_ratio` или `RichTextLabel.visible_ratio`, начиная слева.

<a id="entry-c3b586921260d2"></a>

### `VC_GLYPHS_RTL`

Значение `4` · Перечисление `VisibleCharactersBehavior`

Отображает глифы `Label.visible_ratio` или `RichTextLabel.visible_ratio`, начиная справа.

<a id="entry-657f7def194819"></a>

### `OVERRUN_NO_TRIMMING`

Значение `0` · Перечисление `OverrunBehavior`

Обрезка текста не производится.

<a id="entry-6918ecf126cf9a"></a>

### `OVERRUN_TRIM_CHAR`

Значение `1` · Перечисление `OverrunBehavior`

Обрезает текст по символам.

<a id="entry-2f3a4664b124b4"></a>

### `OVERRUN_TRIM_WORD`

Значение `2` · Перечисление `OverrunBehavior`

Обрезает текст по словам.

<a id="entry-921f9bc78adc58"></a>

### `OVERRUN_TRIM_ELLIPSIS`

Значение `3` · Перечисление `OverrunBehavior`

Обрезает текст по символам и добавляет многоточие, чтобы указать, что части скрыты, если обрезанный текст содержит 6 символов или длиннее.

<a id="entry-347dd41954a930"></a>

### `OVERRUN_TRIM_WORD_ELLIPSIS`

Значение `4` · Перечисление `OverrunBehavior`

Обрезает текст по словам и добавляет многоточие, чтобы указать, что части скрыты, если обрезанный текст содержит 6 символов или длиннее.

<a id="entry-39601bae6f0951"></a>

### `OVERRUN_TRIM_ELLIPSIS_FORCE`

Значение `5` · Перечисление `OverrunBehavior`

Обрезает текст по символам и добавляет многоточие, чтобы указать, что части скрыты независимо от длины обрезанного текста.

<a id="entry-b98f286441d368"></a>

### `OVERRUN_TRIM_WORD_ELLIPSIS_FORCE`

Значение `6` · Перечисление `OverrunBehavior`

Обрезает текст по словам и добавляет многоточие, чтобы указать, что части скрыты независимо от длины обрезанного текста.

<a id="entry-6bccc8b0229f5d"></a>

### `OVERRUN_NO_TRIM`

Значение `0` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Обрезка не производится.

<a id="entry-99fb5a3314827e"></a>

### `OVERRUN_TRIM`

Значение `1` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Обрезает текст, если он превышает заданную ширину.

<a id="entry-35c2990fbb5467"></a>

### `OVERRUN_TRIM_WORD_ONLY`

Значение `2` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Обрезает текст по словам, а не по графемам.

<a id="entry-518049ed98d195"></a>

### `OVERRUN_ADD_ELLIPSIS`

Значение `4` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Определяет, следует ли добавлять многоточие в конце текста.

<a id="entry-9bfbff55ea5875"></a>

### `OVERRUN_ENFORCE_ELLIPSIS`

Значение `8` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Определяет, является ли многоточие в конце текста обязательным и не может быть скрыто.

<a id="entry-c3d86a396833f7"></a>

### `OVERRUN_JUSTIFICATION_AWARE`

Значение `16` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Учитывает выравнивание текста перед попыткой его обрезки (см. `JustificationFlag`).

<a id="entry-1805d8f53e8c7e"></a>

### `OVERRUN_SHORT_STRING_ELLIPSIS`

Значение `32` · Перечисление `TextOverrunFlag` · Битовая маска `true`

Определяет, следует ли добавлять многоточие независимо от длины строки; в противном случае оно добавляется только в том случае, если строка состоит из 6 символов или более.

<a id="entry-41399bbd6fd9ee"></a>

### `GRAPHEME_IS_VALID`

Значение `1` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема поддерживается шрифтом и может быть нарисована.

<a id="entry-86ae84169dc0ac"></a>

### `GRAPHEME_IS_RTL`

Значение `2` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема является частью текста, идущего справа налево или снизу вверх.

<a id="entry-9bed136833c63b"></a>

### `GRAPHEME_IS_VIRTUAL`

Значение `4` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема не является частью исходного текста, она была добавлена в процессе выравнивания.

<a id="entry-6fc147c45e65c5"></a>

### `GRAPHEME_IS_SPACE`

Значение `8` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема - пробел.

<a id="entry-8a79b85585222d"></a>

### `GRAPHEME_IS_BREAK_HARD`

Значение `16` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема является обязательной точкой останова (например, `"\n"`).

<a id="entry-5f56681bdbb077"></a>

### `GRAPHEME_IS_BREAK_SOFT`

Значение `32` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема — необязательная точка разрыва (например, пробел).

<a id="entry-23e5c2703999d7"></a>

### `GRAPHEME_IS_TAB`

Значение `64` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема — символ табуляции.

<a id="entry-571c4a6c41aea2"></a>

### `GRAPHEME_IS_ELONGATION`

Значение `128` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема - кашида.

<a id="entry-ef7b38578bc174"></a>

### `GRAPHEME_IS_PUNCTUATION`

Значение `256` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема — знак препинания.

<a id="entry-629c8b496cf2f0"></a>

### `GRAPHEME_IS_UNDERSCORE`

Значение `512` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема — символ подчеркивания.

<a id="entry-70fe1b43340a52"></a>

### `GRAPHEME_IS_CONNECTED`

Значение `1024` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема связана с предыдущей графемой. Разрыв строки перед этой графемой небезопасен.

<a id="entry-61f320a0e04ae2"></a>

### `GRAPHEME_IS_SAFE_TO_INSERT_TATWEEL`

Значение `2048` · Перечисление `GraphemeFlag` · Битовая маска `true`

Для удлинения можно безопасно вставить перед этой графемой U+0640.

<a id="entry-f40f1368feafb0"></a>

### `GRAPHEME_IS_EMBEDDED_OBJECT`

Значение `4096` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема — это символ, заменяющий встроенный объект.

<a id="entry-5ab694c3b8bc9d"></a>

### `GRAPHEME_IS_SOFT_HYPHEN`

Значение `8192` · Перечисление `GraphemeFlag` · Битовая маска `true`

Графема — мягкий дефис.

<a id="entry-3f491754e6d904"></a>

### `HINTING_NONE`

Значение `0` · Перечисление `Hinting`

Отключить сглаживание шрифтов (более плавно, но менее четко).

<a id="entry-9b083cf0418e03"></a>

### `HINTING_LIGHT`

Значение `1` · Перечисление `Hinting`

Используйте режим легкого сглаживания шрифта.

<a id="entry-1e0d077f67decc"></a>

### `HINTING_NORMAL`

Значение `2` · Перечисление `Hinting`

Используйте режим хинтинга (сглаживания) шрифта по умолчанию (более четкий, но менее плавный).
**Примечание:** Этот режим хинтинга изменяет как горизонтальные, так и вертикальные метрики глифов. При применении к моноширинному шрифту некоторые глифы могут иметь разную ширину.

<a id="entry-aaf257e63832d2"></a>

### `SUBPIXEL_POSITIONING_DISABLED`

Значение `0` · Перечисление `SubpixelPositioning`

Горизонтальное положение глифа округляется до целого размера пикселя, каждый глиф растрируется один раз.

<a id="entry-47f7d0b505bf0c"></a>

### `SUBPIXEL_POSITIONING_AUTO`

Значение `1` · Перечисление `SubpixelPositioning`

Горизонтальное положение глифа округляется в зависимости от размера шрифта.
- До четверти размера пикселя, если размер шрифта меньше или равен `SUBPIXEL_POSITIONING_ONE_QUARTER_MAX_SIZE`.
- До половины размера пикселя, если размер шрифта меньше или равен `SUBPIXEL_POSITIONING_ONE_HALF_MAX_SIZE`.
- До целого размера пикселя для более крупных шрифтов.

<a id="entry-7ed1ee34f0b59f"></a>

### `SUBPIXEL_POSITIONING_ONE_HALF`

Значение `2` · Перечисление `SubpixelPositioning`

Горизонтальное положение глифа округляется до половины размера пикселя, каждый глиф растрируется до двух раз.

<a id="entry-5fb4e4aa385272"></a>

### `SUBPIXEL_POSITIONING_ONE_QUARTER`

Значение `3` · Перечисление `SubpixelPositioning`

Горизонтальное положение глифа округляется до четверти размера пикселя, каждый глиф растрируется до четырех раз.

<a id="entry-5c2d6eadc5cb7e"></a>

### `SUBPIXEL_POSITIONING_ONE_HALF_MAX_SIZE`

Значение `20` · Перечисление `SubpixelPositioning`

Максимальный размер шрифта, при котором будет использоваться субпиксельное позиционирование «половина пикселя» в режиме `SUBPIXEL_POSITIONING_AUTO`.

<a id="entry-7f1ee2b9f40132"></a>

### `SUBPIXEL_POSITIONING_ONE_QUARTER_MAX_SIZE`

Значение `16` · Перечисление `SubpixelPositioning`

Максимальный размер шрифта, при котором будет использоваться субпиксельное позиционирование «одна четверть пикселя» в режиме `SUBPIXEL_POSITIONING_AUTO`.

<a id="entry-4fd8727078e01e"></a>

### `FEATURE_SIMPLE_LAYOUT`

Значение `1` · Перечисление `Feature`

TextServer поддерживает простые текстовые макеты.

<a id="entry-6f05dad002ceba"></a>

### `FEATURE_BIDI_LAYOUT`

Значение `2` · Перечисление `Feature`

TextServer поддерживает двунаправленную текстовую раскладку.

<a id="entry-dd5e9291cb90f6"></a>

### `FEATURE_VERTICAL_LAYOUT`

Значение `4` · Перечисление `Feature`

TextServer поддерживает вертикальную компоновку.

<a id="entry-08e2e5f3372896"></a>

### `FEATURE_SHAPING`

Значение `8` · Перечисление `Feature`

TextServer поддерживает сложное формирование текста.

<a id="entry-f420e8c64c4ebe"></a>

### `FEATURE_KASHIDA_JUSTIFICATION`

Значение `16` · Перечисление `Feature`

TextServer поддерживает выравнивание с использованием кашид.

<a id="entry-d2fa47a0eb5675"></a>

### `FEATURE_BREAK_ITERATORS`

Значение `32` · Перечисление `Feature`

TextServer поддерживает сложные правила переноса строк/слов (например, на основе словаря).

<a id="entry-99fe36d6c17081"></a>

### `FEATURE_FONT_BITMAP`

Значение `64` · Перечисление `Feature`

TextServer поддерживает загрузку растровых шрифтов.

<a id="entry-fc32873ca90ba9"></a>

### `FEATURE_FONT_DYNAMIC`

Значение `128` · Перечисление `Feature`

TextServer поддерживает загрузку динамических шрифтов (TrueType, OpeType и т. д.).

<a id="entry-7b7b62d8ee8c3e"></a>

### `FEATURE_FONT_MSDF`

Значение `256` · Перечисление `Feature`

TextServer поддерживает многоканальную динамическую визуализацию шрифтов со знаком и расстоянием.

<a id="entry-338a8114e4a467"></a>

### `FEATURE_FONT_SYSTEM`

Значение `512` · Перечисление `Feature`

TextServer поддерживает загрузку системных шрифтов.

<a id="entry-d544239b205e7e"></a>

### `FEATURE_FONT_VARIABLE`

Значение `1024` · Перечисление `Feature`

TextServer поддерживает переменные шрифты.

<a id="entry-54f19acc8a4008"></a>

### `FEATURE_CONTEXT_SENSITIVE_CASE_CONVERSION`

Значение `2048` · Перечисление `Feature`

TextServer поддерживает преобразование регистра, зависящее от локали и контекста.

<a id="entry-50f4590a4a9110"></a>

### `FEATURE_USE_SUPPORT_DATA`

Значение `4096` · Перечисление `Feature`

Для некоторых функций TextServer требуется внешний файл данных, см. `load_support_data`.

<a id="entry-20ac873f6d54f4"></a>

### `FEATURE_UNICODE_IDENTIFIERS`

Значение `8192` · Перечисление `Feature`

TextServer поддерживает проверку идентификатора UAX #31, см. `is_valid_identifier`.

<a id="entry-75ed9226807429"></a>

### `FEATURE_UNICODE_SECURITY`

Значение `16384` · Перечисление `Feature`

TextServer поддерживает функции обнаружения подделок на основе [Технического отчета Unicode № 36](https://unicode.org/reports/tr36/) и [Технического стандарта Unicode № 39](https://unicode.org/reports/tr39/).

<a id="entry-e6227ff26ac162"></a>

### `CONTOUR_CURVE_TAG_ON`

Значение `1` · Перечисление `ContourPointTag`

Точка контура находится на кривой.

<a id="entry-e98a90fd5d6493"></a>

### `CONTOUR_CURVE_TAG_OFF_CONIC`

Значение `0` · Перечисление `ContourPointTag`

Точка контура не находится на кривой, но служит контрольной точкой для конической (квадратичной) дуги Безье (Bézier arc).

<a id="entry-23010dfe2947ac"></a>

### `CONTOUR_CURVE_TAG_OFF_CUBIC`

Значение `2` · Перечисление `ContourPointTag`

Точка контура не находится на кривой, но служит контрольной точкой для кубической дуги Безье (Bézier arc).

<a id="entry-19b3270a4d9425"></a>

### `SPACING_GLYPH`

Значение `0` · Перечисление `SpacingType`

Интервал между каждым глифом.

<a id="entry-f767b04468b2a5"></a>

### `SPACING_SPACE`

Значение `1` · Перечисление `SpacingType`

Интервал для символа пробела.

<a id="entry-8ea2f2f842f6d4"></a>

### `SPACING_TOP`

Значение `2` · Перечисление `SpacingType`

Интервал в верхней части строки.

<a id="entry-ff6ca1b6b4cceb"></a>

### `SPACING_BOTTOM`

Значение `3` · Перечисление `SpacingType`

Интервал в нижней части строки.

<a id="entry-5912703ab0e2ee"></a>

### `SPACING_MAX`

Значение `4` · Перечисление `SpacingType`

Представляет размер перечисления `SpacingType`.

<a id="entry-61db2bb4115e22"></a>

### `FONT_BOLD`

Значение `1` · Перечисление `FontStyle` · Битовая маска `true`

Жирный шрифт.

<a id="entry-f63663f295b0ad"></a>

### `FONT_ITALIC`

Значение `2` · Перечисление `FontStyle` · Битовая маска `true`

Шрифт курсивный или наклонный.

<a id="entry-24033a16bcf45b"></a>

### `FONT_FIXED_WIDTH`

Значение `4` · Перечисление `FontStyle` · Битовая маска `true`

Шрифт имеет символы фиксированной ширины (также известные как моноширинные).

<a id="entry-c47f7576d657a4"></a>

### `STRUCTURED_TEXT_DEFAULT`

Значение `0` · Перечисление `StructuredTextParser`

Использовать алгоритм Unicode BiDi по умолчанию.

<a id="entry-6f7dffabf00d86"></a>

### `STRUCTURED_TEXT_URI`

Значение `1` · Перечисление `StructuredTextParser`

Переопределение BiDi для URI.

<a id="entry-33af9a98e8cceb"></a>

### `STRUCTURED_TEXT_FILE`

Значение `2` · Перечисление `StructuredTextParser`

Переопределение пути к файлу BiDi.

<a id="entry-64280c7466b206"></a>

### `STRUCTURED_TEXT_EMAIL`

Значение `3` · Перечисление `StructuredTextParser`

Переопределение BiDi для электронной почты.

<a id="entry-01f4462da92672"></a>

### `STRUCTURED_TEXT_LIST`

Значение `4` · Перечисление `StructuredTextParser`

Переопределение BiDi для списков. Параметры структурированного текста: разделитель списков [String](type-String.md).

<a id="entry-7da973789c3b11"></a>

### `STRUCTURED_TEXT_GDSCRIPT`

Значение `5` · Перечисление `StructuredTextParser`

Переопределение BiDi для GDScript.

<a id="entry-468b29b5e912c6"></a>

### `STRUCTURED_TEXT_CUSTOM`

Значение `6` · Перечисление `StructuredTextParser`

Функция переопределения BiDi структурированного текста, определяемая пользователем.

<a id="entry-f31810e2bd9c1f"></a>

### `FIXED_SIZE_SCALE_DISABLE`

Значение `0` · Перечисление `FixedSizeScaleMode`

Растровый шрифт не масштабируется.

<a id="entry-2c60dee2f5edbe"></a>

### `FIXED_SIZE_SCALE_INTEGER_ONLY`

Значение `1` · Перечисление `FixedSizeScaleMode`

Растровый шрифт масштабируется до ближайшего целого кратного фиксированного размера шрифта. Это рекомендуемый вариант для шрифтов пиксельной графики.

<a id="entry-1380b730fb1201"></a>

### `FIXED_SIZE_SCALE_ENABLED`

Значение `2` · Перечисление `FixedSizeScaleMode`

Растровый шрифт масштабируется до произвольного (дробного) размера. Это рекомендуемый вариант для шрифтов, не относящихся к пиксельной графике.

## Реализация в исходниках

- [servers/text/text_server.compat.inc](../source/servers/9693f52eea581b.html)
- [servers/text/text_server.cpp](../source/servers/9ca9b406833d56.html)
- [servers/text/text_server.h](../source/servers/8fcbce955c7bf6.html)
