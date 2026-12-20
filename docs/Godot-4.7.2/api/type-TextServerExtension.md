# TextServerExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextServer](type-TextServer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextServerExtension.xml)

Базовый класс для пользовательских реализаций [TextServer](type-TextServer.md) (плагинов).

Внешние реализации [TextServer](type-TextServer.md) должны наследоваться от этого класса.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4e09f826a2c3a8"></a>

### `_cleanup() → void`

Модификаторы `virtual`

Этот метод вызывается до отмены регистрации текстового сервера.

<a id="entry-663de91ed1dab4"></a>

### `_create_font() → RID`

Модификаторы `virtual required`

Создает новый, пустой ресурс записи кэша шрифтов.

<a id="entry-1378b1ba183bfd"></a>

### `_create_font_linked_variation(font_rid: RID) → RID`

Модификаторы `virtual`

Необязательно, реализуйте, если шрифт поддерживает дополнительный интервал или смещение базовой линии.
Создает новую вариацию существующего шрифта, которая повторно использует тот же кэш глифов и данные шрифта.

<a id="entry-2200a73ddd2757"></a>

### `_create_shaped_text(direction: int, orientation: int) → RID`

Модификаторы `virtual required`

Аргумент `direction` · Перечисление `TextServer.Direction`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Создает новый буфер для сложной текстовой компоновки с заданными `direction` и `orientation`.

<a id="entry-2021fb177c711f"></a>

### `_draw_hex_code_box(canvas: RID, size: int, pos: Vector2, index: int, color: Color) → void`

Модификаторы `virtual const`

Рисует поле, отображающее шестнадцатеричный код символа.

<a id="entry-614893e9016fd8"></a>

### `_font_clear_glyphs(font_rid: RID, size: Vector2i) → void`

Модификаторы `virtual required`

Удаляет всю визуализированную информацию о глифах из записи кэша.

<a id="entry-f7074d6fef014f"></a>

### `_font_clear_kerning_map(font_rid: RID, size: int) → void`

Модификаторы `virtual`

Удаляет все переопределения кернинга.

<a id="entry-67bdf2433b0173"></a>

### `_font_clear_size_cache(font_rid: RID) → void`

Модификаторы `virtual required`

Удаляет все размеры шрифтов из записи кэша.

<a id="entry-9e6a4a580a87a7"></a>

### `_font_clear_system_fallback_cache() → void`

Модификаторы `virtual`

Освобождает все автоматически загруженные системные шрифты.

<a id="entry-9f5eedc63ccf82"></a>

### `_font_clear_textures(font_rid: RID, size: Vector2i) → void`

Модификаторы `virtual required`

Удаляет все текстуры из записи кэша шрифтов.

<a id="entry-ae06daf5a1f533"></a>

### `_font_draw_glyph(font_rid: RID, canvas: RID, size: int, pos: Vector2, index: int, color: Color, oversampling: float) → void`

Модификаторы `virtual required const`

Рисует одиночный глиф на элементе холста в позиции, используя `font_rid` с размером `size`. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-1376fcffee6fec"></a>

### `_font_draw_glyph_outline(font_rid: RID, canvas: RID, size: int, outline_size: int, pos: Vector2, index: int, color: Color, oversampling: float) → void`

Модификаторы `virtual required const`

Рисует контур одного глифа размером `outline_size` в элементе холста в позиции, используя `font_rid` размером `size`. Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-1dfa9ddcd99852"></a>

### `_font_get_antialiasing(font_rid: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.FontAntialiasing`

Возвращает режим сглаживания шрифта.

<a id="entry-159db8c4ccb79f"></a>

### `_font_get_ascent(font_rid: RID, size: int) → float`

Модификаторы `virtual required const`

Возвращает высоту шрифта (количество пикселей над базовой линией).

<a id="entry-661532dd5089a8"></a>

### `_font_get_baseline_offset(font_rid: RID) → float`

Модификаторы `virtual const`

Возвращает дополнительное смещение базовой линии (как долю высоты шрифта).

<a id="entry-86d7b90375b433"></a>

### `_font_get_char_from_glyph_index(font_rid: RID, size: int, glyph_index: int) → int`

Модификаторы `virtual required const`

Возвращает код символа, связанный с `glyph_index`, или `0`, если `glyph_index` недействителен.

<a id="entry-6b0e3d16f95d12"></a>

### `_font_get_descent(font_rid: RID, size: int) → float`

Модификаторы `virtual required const`

Возвращает спуск шрифта (количество пикселей ниже базовой линии).

<a id="entry-3a5a09e2b1c206"></a>

### `_font_get_disable_embedded_bitmaps(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает значение, отключается ли загрузка встроенного растрового изображения шрифта.

<a id="entry-bab4c5ba11dcf8"></a>

### `_font_get_embolden(font_rid: RID) → float`

Модификаторы `virtual const`

Возвращает силу жирности шрифта.

<a id="entry-5d781fea577464"></a>

### `_font_get_face_count(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает количество шрифтов в коллекции TrueType / OpenType.

<a id="entry-c6daeeb3d23e40"></a>

### `_font_get_face_index(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает активный индекс начертания в коллекции TrueType / OpenType.

<a id="entry-499973fff551ca"></a>

### `_font_get_fixed_size(font_rid: RID) → int`

Модификаторы `virtual required const`

Возвращает фиксированный размер растрового шрифта.

<a id="entry-769688a5dd5252"></a>

### `_font_get_fixed_size_scale_mode(font_rid: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `TextServer.FixedSizeScaleMode`

Возвращает режим масштабирования растрового шрифта.

<a id="entry-28dd69640c2203"></a>

### `_font_get_generate_mipmaps(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если включена генерация MIP-карты текстуры шрифта.

<a id="entry-a86b2f9b985052"></a>

### `_font_get_global_oversampling() → float`

Модификаторы `virtual const`

Возвращает коэффициент избыточной выборки шрифта, общий для всех шрифтов в TextServer.

<a id="entry-93bd8a056cbda6"></a>

### `_font_get_glyph_advance(font_rid: RID, size: int, glyph: int) → Vector2`

Модификаторы `virtual required const`

Возвращает перемещение глифа (смещение до следующего глифа).

<a id="entry-54a259858c263e"></a>

### `_font_get_glyph_contours(font_rid: RID, size: int, index: int) → Dictionary`

Модификаторы `virtual const`

Возвращает контуры глифа.

<a id="entry-fdc0e5efee6351"></a>

### `_font_get_glyph_index(font_rid: RID, size: int, char: int, variation_selector: int) → int`

Модификаторы `virtual required const`

Возвращает индекс глифа `char`, при необходимости измененный `variation_selector`.

<a id="entry-32d61f68ff1699"></a>

### `_font_get_glyph_list(font_rid: RID, size: Vector2i) → PackedInt32Array`

Модификаторы `virtual required const`

Возвращает список отрисованных глифов в записи кэша.

<a id="entry-012a34e907da7f"></a>

### `_font_get_glyph_offset(font_rid: RID, size: Vector2i, glyph: int) → Vector2`

Модификаторы `virtual required const`

Возвращает смещение глифа от базовой линии.

<a id="entry-004ad1998bd0d0"></a>

### `_font_get_glyph_size(font_rid: RID, size: Vector2i, glyph: int) → Vector2`

Модификаторы `virtual required const`

Возвращает размер глифа.

<a id="entry-9a564a49e146e0"></a>

### `_font_get_glyph_texture_idx(font_rid: RID, size: Vector2i, glyph: int) → int`

Модификаторы `virtual required const`

Возвращает индекс кэшированной текстуры, содержащей глиф.

<a id="entry-f03fe869704e86"></a>

### `_font_get_glyph_texture_rid(font_rid: RID, size: Vector2i, glyph: int) → RID`

Модификаторы `virtual required const`

Возвращает ID идентификатор ресурса кэшированной текстуры, содержащей глиф.

<a id="entry-86244df6b85f5c"></a>

### `_font_get_glyph_texture_size(font_rid: RID, size: Vector2i, glyph: int) → Vector2`

Модификаторы `virtual required const`

Возвращает размер кэшированной текстуры, содержащей глиф.

<a id="entry-a9a5dd41cae280"></a>

### `_font_get_glyph_uv_rect(font_rid: RID, size: Vector2i, glyph: int) → Rect2`

Модификаторы `virtual required const`

Возвращает прямоугольник в кэшированной текстуре, содержащий глиф.

<a id="entry-eca7f2fe1b4a26"></a>

### `_font_get_hinting(font_rid: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.Hinting`

Возвращает режим хинтинга шрифта. Используется только динамическими шрифтами.

<a id="entry-69f9ca36e9d2e7"></a>

### `_font_get_keep_rounding_remainders(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает поведение округления позиции глифа. Если установлено значение `true`, при выравнивании глифов по границам пикселей остатки округления накапливаются для обеспечения более равномерного распределения глифов. Этот параметр не действует, если включено субпиксельное позиционирование.

<a id="entry-02e9e966868edf"></a>

### `_font_get_kerning(font_rid: RID, size: int, glyph_pair: Vector2i) → Vector2`

Модификаторы `virtual const`

Возвращает кернинг для пары глифов.

<a id="entry-4be7a4365ca487"></a>

### `_font_get_kerning_list(font_rid: RID, size: int) → Vector2i[]`

Модификаторы `virtual const`

Возвращает список переопределений кернинга.

<a id="entry-51aa4ff05edf57"></a>

### `_font_get_language_support_override(font_rid: RID, language: String) → bool`

Модификаторы `virtual`

Возвращает `true`, если для `language` включена поддержка переопределения.

<a id="entry-49f81efb6d3850"></a>

### `_font_get_language_support_overrides(font_rid: RID) → PackedStringArray`

Модификаторы `virtual`

Возвращает список переопределений поддержки языка.

<a id="entry-a3659948d66059"></a>

### `_font_get_msdf_pixel_range(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает ширину диапазона вокруг фигуры между минимальным и максимальным представимым расстоянием со знаком.

<a id="entry-95e5e491e8cf36"></a>

### `_font_get_msdf_size(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает размер исходного шрифта, используемый для генерации текстур MSDF.

<a id="entry-a54f7181731462"></a>

### `_font_get_name(font_rid: RID) → String`

Модификаторы `virtual const`

Возвращает имя семейства шрифтов.

<a id="entry-c4405507a00c1d"></a>

### `_font_get_opentype_feature_overrides(font_rid: RID) → Dictionary`

Модификаторы `virtual const`

Возвращает переопределение набора функций OpenType шрифта.

<a id="entry-5cbe972d5ba5fa"></a>

### `_font_get_ot_name_strings(font_rid: RID) → Dictionary`

Модификаторы `virtual const`

Возвращает [Dictionary](type-Dictionary.md) со строками названий шрифтов OpenType (локализованные названия шрифтов, версия, описание, информация о лицензии, пример текста и т. д.).

<a id="entry-d7c1f72000c74f"></a>

### `_font_get_oversampling(font_rid: RID) → float`

Модификаторы `virtual const`

Возвращает переопределение коэффициента передискретизации (oversampling). Положительное значение переопределяет коэффициент передискретизации области просмотра, в которой используется этот шрифт. См. `Viewport.oversampling`. Это значение не переопределяет параметр `oversampling` методов `draw_*`. Используется только динамическими шрифтами.

<a id="entry-ea1b42382ec6fa"></a>

### `_font_get_palette_colors(font_rid: RID, index: int) → PackedColorArray`

Модификаторы `virtual const`

Возвращает массив из предопределенной палитры цветов по индексу `index`. Палитра содержит все цвета, используемые для рендеринга глифов шрифта. Каждая палитра имеет одинаковое количество цветов. Цвета можно переопределить с помощью `_font_set_palette_custom_colors`.

<a id="entry-8827094d6ed148"></a>

### `_font_get_palette_count(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает количество предопределенных цветовых палитр. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов.

<a id="entry-216109349e743c"></a>

### `_font_get_palette_custom_colors(font_rid: RID) → PackedColorArray`

Модификаторы `virtual const`

Возвращает массив пользовательских цветов для переопределения предопределенной палитры.

<a id="entry-e8dc0f8a0aef7a"></a>

### `_font_get_palette_name(font_rid: RID, index: int) → String`

Модификаторы `virtual const`

Возвращает название предопределенной цветовой палитры по адресу `index`. Палитра содержит все цвета, используемые для отображения глифов шрифта. Каждая палитра содержит одинаковое количество цветов.

<a id="entry-dc3cf4cbf24369"></a>

### `_font_get_scale(font_rid: RID, size: int) → float`

Модификаторы `virtual required const`

Возвращает коэффициент масштабирования цветного растрового шрифта.

<a id="entry-07f6d82ce51f30"></a>

### `_font_get_script_support_override(font_rid: RID, script: String) → bool`

Модификаторы `virtual`

Возвращает `true`, если для `script` включена поддержка переопределения.

<a id="entry-46ff9f18fa63ae"></a>

### `_font_get_script_support_overrides(font_rid: RID) → PackedStringArray`

Модификаторы `virtual`

Возвращает список переопределений поддержки скриптов.

<a id="entry-f644b6170edfd6"></a>

### `_font_get_size_cache_info(font_rid: RID) → Dictionary[]`

Модификаторы `virtual const`

Возвращает информацию о кэше шрифтов, каждая запись содержит следующие поля: `Vector2i size_px` - размер шрифта в пикселях, `float viewport_oversampling` - коэффициент передискретизации области просмотра, `int glyphs` - количество отрисованных глифов, `int textures` - количество использованных текстур, `int textures_size` - размер данных текстуры в байтах.

<a id="entry-97c1edfc853dc5"></a>

### `_font_get_size_cache_list(font_rid: RID) → Vector2i[]`

Модификаторы `virtual required const`

Возвращает список размеров шрифтов в кэше. Каждый размер — [Vector2i](type-Vector2i.md) с размером шрифта и размером контура.

<a id="entry-373348cefef47f"></a>

### `_font_get_spacing(font_rid: RID, spacing: int) → int`

Модификаторы `virtual const`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Возвращает интервал для `spacing` в пикселях (не относительно размера шрифта).

<a id="entry-b48fb639ba9c42"></a>

### `_font_get_stretch(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает величину растяжения шрифта по сравнению с нормальной шириной. Процентное значение между `50%` и `200%`.

<a id="entry-82ede14e8866c0"></a>

### `_font_get_style(font_rid: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.FontStyle`

Возвращает флаги стиля шрифта.

<a id="entry-92610a3e5241f1"></a>

### `_font_get_style_name(font_rid: RID) → String`

Модификаторы `virtual const`

Возвращает имя стиля шрифта.

<a id="entry-740d8ea48df860"></a>

### `_font_get_subpixel_positioning(font_rid: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.SubpixelPositioning`

Возвращает режим позиционирования субпиксельных глифов шрифта.

<a id="entry-dd941ba73a6266"></a>

### `_font_get_supported_chars(font_rid: RID) → String`

Модификаторы `virtual required const`

Возвращает строку, содержащую все символы, доступные в шрифте.

<a id="entry-ebddf68348585b"></a>

### `_font_get_supported_glyphs(font_rid: RID) → PackedInt32Array`

Модификаторы `virtual required const`

Возвращает массив, содержащий все индексы глифов в шрифте.

<a id="entry-791ea94f4bb4d3"></a>

### `_font_get_texture_count(font_rid: RID, size: Vector2i) → int`

Модификаторы `virtual required const`

Возвращает количество текстур, используемых записью кэша шрифтов.

<a id="entry-76684e6d702ca4"></a>

### `_font_get_texture_image(font_rid: RID, size: Vector2i, texture_index: int) → Image`

Модификаторы `virtual required const`

Возвращает данные изображения текстуры кэша шрифта.

<a id="entry-0021729a78224c"></a>

### `_font_get_texture_offsets(font_rid: RID, size: Vector2i, texture_index: int) → PackedInt32Array`

Модификаторы `virtual const`

Возвращает массив, содержащий данные упаковки глифов.

<a id="entry-4fa938f004f4b5"></a>

### `_font_get_transform(font_rid: RID) → Transform2D`

Модификаторы `virtual const`

Возвращает 2D-преобразование, примененное к контурам шрифта.

<a id="entry-af8da014da6a6b"></a>

### `_font_get_underline_position(font_rid: RID, size: int) → float`

Модификаторы `virtual required const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-71f870193bd6a8"></a>

### `_font_get_underline_thickness(font_rid: RID, size: int) → float`

Модификаторы `virtual required const`

Возвращает толщину подчеркивания в пикселях.

<a id="entry-5dcdff182c626d"></a>

### `_font_get_used_palette(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает используемый индекс палитры.

<a id="entry-9e980d42fbd6a2"></a>

### `_font_get_variation_coordinates(font_rid: RID) → Dictionary`

Модификаторы `virtual const`

Возвращает координаты варианта для указанной записи кэша шрифта.

<a id="entry-8605884652fd9c"></a>

### `_font_get_weight(font_rid: RID) → int`

Модификаторы `virtual const`

Возвращает жирность (начертание) шрифта. Значение в диапазоне `100...999`, нормальный шрифт — `400`, жирный шрифт — `700`.

<a id="entry-d05c57f2658c23"></a>

### `_font_has_char(font_rid: RID, char: int) → bool`

Модификаторы `virtual required const`

Возвращает `true`, если в шрифте доступен символ Unicode `char`.

<a id="entry-075a6d5a44d649"></a>

### `_font_is_allow_system_fallback(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если системные шрифты могут автоматически использоваться в качестве резервных.

<a id="entry-c1e51421c7e2bf"></a>

### `_font_is_force_autohinter(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если автохинтинг поддерживается и предпочтительнее встроенного в шрифт хинтинга.

<a id="entry-32212fbcab4507"></a>

### `_font_is_language_supported(font_rid: RID, language: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если шрифт поддерживает указанный язык (в виде [кода ISO 639](https://en.wikipedia.org/wiki/ISO_639-1)).

<a id="entry-b16db6fd9db779"></a>

### `_font_is_modulate_color_glyphs(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если при отрисовке цветных глифов шрифта применяется цветовая модуляция.

<a id="entry-3e38d99dc8a318"></a>

### `_font_is_multichannel_signed_distance_field(font_rid: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если глифы всех размеров визуализируются с использованием одного многоканального знакового поля расстояния, сгенерированного из динамических векторных данных шрифта.

<a id="entry-70e1c4a6c8204f"></a>

### `_font_is_script_supported(font_rid: RID, script: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если шрифт поддерживает указанный шрифт (в виде [кода ISO 15924](https://en.wikipedia.org/wiki/ISO_15924)).

<a id="entry-de1ccb2bb54d64"></a>

### `_font_remove_glyph(font_rid: RID, size: Vector2i, glyph: int) → void`

Модификаторы `virtual required`

Удаляет указанную визуализированную информацию о глифе из записи кэша.

<a id="entry-1d8d1ccad02bd5"></a>

### `_font_remove_kerning(font_rid: RID, size: int, glyph_pair: Vector2i) → void`

Модификаторы `virtual`

Удаляет переопределение кернинга для пары глифов.

<a id="entry-4ff2dbc2c50881"></a>

### `_font_remove_language_support_override(font_rid: RID, language: String) → void`

Модификаторы `virtual`

Удалить переопределение языковой поддержки.

<a id="entry-f8a2e697af4bbc"></a>

### `_font_remove_script_support_override(font_rid: RID, script: String) → void`

Модификаторы `virtual`

Удаляет переопределение поддержки скриптов.

<a id="entry-f1386da9d10978"></a>

### `_font_remove_size_cache(font_rid: RID, size: Vector2i) → void`

Модификаторы `virtual required`

Удаляет указанный размер шрифта из записи кэша.

<a id="entry-18e7530234b0e3"></a>

### `_font_remove_texture(font_rid: RID, size: Vector2i, texture_index: int) → void`

Модификаторы `virtual required`

Удаляет указанную текстуру из записи кэша.

<a id="entry-6c352561520a2e"></a>

### `_font_render_glyph(font_rid: RID, size: Vector2i, index: int) → void`

Модификаторы `virtual`

Отображает указанный глиф в текстуре кэша шрифта.

<a id="entry-65619485202ee2"></a>

### `_font_render_range(font_rid: RID, size: Vector2i, start: int, end: int) → void`

Модификаторы `virtual`

Отображает диапазон символов в текстуру кэша шрифта.

<a id="entry-332888eff02a3f"></a>

### `_font_set_allow_system_fallback(font_rid: RID, allow_system_fallback: bool) → void`

Модификаторы `virtual`

Если задано значение `true`, системные шрифты могут автоматически использоваться в качестве резервных.

<a id="entry-042e0893ecbe87"></a>

### `_font_set_antialiasing(font_rid: RID, antialiasing: int) → void`

Модификаторы `virtual`

Аргумент `antialiasing` · Перечисление `TextServer.FontAntialiasing`

Устанавливает режим сглаживания шрифтов.

<a id="entry-bd7d725fe8cddc"></a>

### `_font_set_ascent(font_rid: RID, size: int, ascent: float) → void`

Модификаторы `virtual required`

Устанавливает высоту шрифта (количество пикселей над базовой линией).

<a id="entry-9244ca2184e76b"></a>

### `_font_set_baseline_offset(font_rid: RID, baseline_offset: float) → void`

Модификаторы `virtual`

Устанавливает дополнительное смещение базовой линии (как часть высоты шрифта).

<a id="entry-b365332589ed1e"></a>

### `_font_set_data(font_rid: RID, data: PackedByteArray) → void`

Модификаторы `virtual`

Устанавливает исходные данные шрифта, например содержимое исходного файла динамического шрифта.

<a id="entry-f0617b3cf036e4"></a>

### `_font_set_data_ptr(font_rid: RID, data_ptr: const uint8_t*, data_size: int) → void`

Модификаторы `virtual`

Устанавливает указатель на исходные данные шрифта, например, содержимое исходного файла динамического шрифта.

<a id="entry-fd0880dc5302ba"></a>

### `_font_set_descent(font_rid: RID, size: int, descent: float) → void`

Модификаторы `virtual required`

Устанавливает спуск шрифта (количество пикселей ниже базовой линии).

<a id="entry-b0ce60f9105474"></a>

### `_font_set_disable_embedded_bitmaps(font_rid: RID, disable_embedded_bitmaps: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, загрузка встроенного растрового изображения шрифта отключена.

<a id="entry-a9b26f1dcd9ca9"></a>

### `_font_set_embolden(font_rid: RID, strength: float) → void`

Модификаторы `virtual`

Устанавливает жирность шрифта. Если `strength` не равен нулю, жирность контуров шрифта увеличивается. Отрицательные значения уменьшают толщину контура.

<a id="entry-f4bea5c7ca26cc"></a>

### `_font_set_face_index(font_rid: RID, face_index: int) → void`

Модификаторы `virtual`

Устанавливает активный индекс начертания в коллекции TrueType / OpenType.

<a id="entry-4b99148e9b9af6"></a>

### `_font_set_fixed_size(font_rid: RID, fixed_size: int) → void`

Модификаторы `virtual required`

Устанавливает фиксированный размер растрового шрифта. Если установлено значение больше нуля, для всех размеров шрифта будет использоваться одна и та же запись кэша.

<a id="entry-7045cccdf7dc27"></a>

### `_font_set_fixed_size_scale_mode(font_rid: RID, fixed_size_scale_mode: int) → void`

Модификаторы `virtual required`

Аргумент `fixed_size_scale_mode` · Перечисление `TextServer.FixedSizeScaleMode`

Устанавливает режим масштабирования растрового шрифта. Это свойство используется только если `fixed_size` больше нуля.

<a id="entry-822848403db170"></a>

### `_font_set_force_autohinter(font_rid: RID, force_autohinter: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, автоматическая подсказка имеет приоритет над встроенной подсказкой шрифта.

<a id="entry-d5b50bd14b6ea3"></a>

### `_font_set_generate_mipmaps(font_rid: RID, generate_mipmaps: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, генерация MIP-текстуры шрифта включена.

<a id="entry-b066d40847e940"></a>

### `_font_set_global_oversampling(oversampling: float) → void`

Модификаторы `virtual`

Устанавливает коэффициент передискретизации, общий для всех шрифтов в TextServer.

<a id="entry-b3aacee85b1783"></a>

### `_font_set_glyph_advance(font_rid: RID, size: int, glyph: int, advance: Vector2) → void`

Модификаторы `virtual required`

Устанавливает смещение глифа (смещение до следующего глифа).

<a id="entry-3e7c087b7d7341"></a>

### `_font_set_glyph_offset(font_rid: RID, size: Vector2i, glyph: int, offset: Vector2) → void`

Модификаторы `virtual required`

Устанавливает смещение глифа от базовой линии.

<a id="entry-6f026eade63753"></a>

### `_font_set_glyph_size(font_rid: RID, size: Vector2i, glyph: int, gl_size: Vector2) → void`

Модификаторы `virtual required`

Устанавливает размер глифа.

<a id="entry-581fac78c250fa"></a>

### `_font_set_glyph_texture_idx(font_rid: RID, size: Vector2i, glyph: int, texture_idx: int) → void`

Модификаторы `virtual required`

Устанавливает индекс кэшированной текстуры, содержащей глиф.

<a id="entry-89427dc6612d14"></a>

### `_font_set_glyph_uv_rect(font_rid: RID, size: Vector2i, glyph: int, uv_rect: Rect2) → void`

Модификаторы `virtual required`

Устанавливает прямоугольник в кэшированной текстуре, содержащей глиф.

<a id="entry-e02a3c0683a217"></a>

### `_font_set_hinting(font_rid: RID, hinting: int) → void`

Модификаторы `virtual`

Аргумент `hinting` · Перечисление `TextServer.Hinting`

Устанавливает режим хинтинга шрифта. Используется только динамическими шрифтами.

<a id="entry-16f43d40e34201"></a>

### `_font_set_keep_rounding_remainders(font_rid: RID, keep_rounding_remainders: bool) → void`

Модификаторы `virtual`

Задает поведение округления позиции глифа. Если установлено значение `true`, при выравнивании глифов по границам пикселей остатки округления накапливаются для обеспечения более равномерного распределения глифов. Этот параметр не действует, если включено субпиксельное позиционирование.

<a id="entry-c17f1f7f2baf0e"></a>

### `_font_set_kerning(font_rid: RID, size: int, glyph_pair: Vector2i, kerning: Vector2) → void`

Модификаторы `virtual`

Устанавливает кернинг для пары глифов.

<a id="entry-4eaa8fab8e7a08"></a>

### `_font_set_language_support_override(font_rid: RID, language: String, supported: bool) → void`

Модификаторы `virtual`

Добавляет переопределение для `_font_is_language_supported`.

<a id="entry-6917995646056a"></a>

### `_font_set_modulate_color_glyphs(font_rid: RID, modulate: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, цветовая модуляция применяется при рисовании цветных глифов, в противном случае она применяется только к монохромным глифам.

<a id="entry-a04be503bc7390"></a>

### `_font_set_msdf_pixel_range(font_rid: RID, msdf_pixel_range: int) → void`

Модификаторы `virtual`

Устанавливает ширину диапазона вокруг фигуры между минимальным и максимальным представимым знакомым расстоянием.

<a id="entry-7b9ac62776fa02"></a>

### `_font_set_msdf_size(font_rid: RID, msdf_size: int) → void`

Модификаторы `virtual`

Устанавливает размер исходного шрифта, используемого для генерации текстур MSDF.

<a id="entry-61d203846d971e"></a>

### `_font_set_multichannel_signed_distance_field(font_rid: RID, msdf: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, глифы всех размеров визуализируются с использованием одного многоканального знакового поля расстояния, сгенерированного из динамических векторных данных шрифта. Рендеринг MSDF позволяет отображать шрифт с любым коэффициентом масштабирования без размытия и без затрат ресурсов CPU при изменении размера шрифта (поскольку шрифт больше не нужно растеризовать на CPU). Недостатком является то, что хинтинг шрифтов недоступен в MSDF. Отсутствие хинтингов в шрифтах может привести к менее четким и менее читаемым шрифтам при малых размерах.

<a id="entry-38aa6554ff42cb"></a>

### `_font_set_name(font_rid: RID, name: String) → void`

Модификаторы `virtual`

Задает имя семейства шрифтов.

<a id="entry-454665066f566e"></a>

### `_font_set_opentype_feature_overrides(font_rid: RID, overrides: Dictionary) → void`

Модификаторы `virtual`

Устанавливает переопределение набора функций OpenType шрифта.

<a id="entry-031725f23e87dc"></a>

### `_font_set_oversampling(font_rid: RID, oversampling: float) → void`

Модификаторы `virtual`

Положительное значение переопределяет коэффициент передискретизации области просмотра, в которой используется этот шрифт. См. `Viewport.oversampling`. Это значение не переопределяет параметр `oversampling` методов `draw_*`. Используется только динамическими шрифтами.

<a id="entry-b6496979653ed3"></a>

### `_font_set_palette_custom_colors(font_rid: RID, colors: PackedColorArray) → void`

Модификаторы `virtual`

Устанавливает массив пользовательских цветов для переопределения предопределенной палитры. Установите пустой массив, чтобы сбросить переопределения. Используйте `Color(0, 0, 0, 0)`, чтобы сохранить предопределенный цвет палитры на конкретной позиции.

<a id="entry-300ea36a1ff5ab"></a>

### `_font_set_scale(font_rid: RID, size: int, scale: float) → void`

Модификаторы `virtual required`

Устанавливает коэффициент масштабирования цветного растрового шрифта.

<a id="entry-636bb260ba6c37"></a>

### `_font_set_script_support_override(font_rid: RID, script: String, supported: bool) → void`

Модификаторы `virtual`

Добавляет переопределение для `_font_is_script_supported`.

<a id="entry-17b6fd2aafcbe5"></a>

### `_font_set_spacing(font_rid: RID, spacing: int, value: int) → void`

Модификаторы `virtual`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Устанавливает интервал для `spacing` на `value` в пикселях (не относительно размера шрифта).

<a id="entry-4beeec028af7b3"></a>

### `_font_set_stretch(font_rid: RID, stretch: int) → void`

Модификаторы `virtual`

Устанавливает величину растяжения шрифта по сравнению с нормальной шириной. Процентное значение между `50%` и `200%`.

<a id="entry-79b24285836f8e"></a>

### `_font_set_style(font_rid: RID, style: int) → void`

Модификаторы `virtual`

Аргумент `style` · Перечисление `TextServer.FontStyle` · Битовая маска `true`

Устанавливает флаги стиля шрифта.

<a id="entry-ab739f9de32fb6"></a>

### `_font_set_style_name(font_rid: RID, name_style: String) → void`

Модификаторы `virtual`

Задает имя стиля шрифта.

<a id="entry-08e565ffc49623"></a>

### `_font_set_subpixel_positioning(font_rid: RID, subpixel_positioning: int) → void`

Модификаторы `virtual`

Аргумент `subpixel_positioning` · Перечисление `TextServer.SubpixelPositioning`

Устанавливает режим позиционирования субпиксельных глифов шрифта.

<a id="entry-f140fa9d69335c"></a>

### `_font_set_texture_image(font_rid: RID, size: Vector2i, texture_index: int, image: Image) → void`

Модификаторы `virtual required`

Устанавливает данные изображения текстуры кэша шрифта.

<a id="entry-72ae6a5433adda"></a>

### `_font_set_texture_offsets(font_rid: RID, size: Vector2i, texture_index: int, offset: PackedInt32Array) → void`

Модификаторы `virtual`

Устанавливает массив, содержащий данные упаковки глифов.

<a id="entry-7cfb7e797e270f"></a>

### `_font_set_transform(font_rid: RID, transform: Transform2D) → void`

Модификаторы `virtual`

Задает 2D-преобразование, применяемое к контурам шрифта, может использоваться для наклона, переворачивания и поворота глифов.

<a id="entry-862ccc10ebc93e"></a>

### `_font_set_underline_position(font_rid: RID, size: int, underline_position: float) → void`

Модификаторы `virtual required`

Устанавливает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-0798bf5d011a8b"></a>

### `_font_set_underline_thickness(font_rid: RID, size: int, underline_thickness: float) → void`

Модификаторы `virtual required`

Задает толщину подчеркивания в пикселях.

<a id="entry-51e553f8365209"></a>

### `_font_set_used_palette(font_rid: RID, index: int) → void`

Модификаторы `virtual`

Устанавливает используемый индекс палитры.

<a id="entry-336265827e6208"></a>

### `_font_set_variation_coordinates(font_rid: RID, variation_coordinates: Dictionary) → void`

Модификаторы `virtual`

Устанавливает координаты вариации для указанной записи кэша шрифта.

<a id="entry-dc153058fa6dae"></a>

### `_font_set_weight(font_rid: RID, weight: int) → void`

Модификаторы `virtual`

Устанавливает толщину (жирность) шрифта. Значение в диапазоне `100...999`, нормальная толщина шрифта `400`, жирная толщина шрифта `700`.

<a id="entry-b9ae7434261195"></a>

### `_font_supported_feature_list(font_rid: RID) → Dictionary`

Модификаторы `virtual const`

Возвращает словарь поддерживаемых функций OpenType.

<a id="entry-6191ee092c6c3e"></a>

### `_font_supported_variation_list(font_rid: RID) → Dictionary`

Модификаторы `virtual const`

Возвращает словарь поддерживаемых вариационных координат OpenType.

<a id="entry-75b14d0c743a98"></a>

### `_format_number(number: String, language: String) → String`

Модификаторы `virtual const`

Преобразует число из западного арабского языка (0..9) в систему счисления, используемую в указанном `language`.
Если `language` — пустая строка, будет использоваться активная локаль.

**deprecated** Вместо этого используйте `TranslationServer.format_number`.

<a id="entry-af8c88dbcd67e4"></a>

### `_free_rid(rid: RID) → void`

Модификаторы `virtual required`

Освобождает объект, созданный этим [TextServer](type-TextServer.md).

<a id="entry-bf70dfdc6df668"></a>

### `_get_features() → int`

Модификаторы `virtual required const`

Возвращает функции текстового сервера, см. `TextServer.Feature`.

<a id="entry-9156b6800b1b48"></a>

### `_get_hex_code_box_size(size: int, index: int) → Vector2`

Модификаторы `virtual const`

Возвращает размер заменяющего символа (поле с шестнадцатеричным кодом символа, которое рисуется вместо недопустимых символов).

<a id="entry-29fa2402099301"></a>

### `_get_name() → String`

Модификаторы `virtual required const`

Возвращает имя интерфейса сервера.

<a id="entry-a7125822d404ae"></a>

### `_get_support_data() → PackedByteArray`

Модификаторы `virtual const`

Возвращает базу данных TextServer по умолчанию (например, итераторы и словари прерываний ICU).

<a id="entry-3265190712b835"></a>

### `_get_support_data_filename() → String`

Модификаторы `virtual const`

Возвращает имя файла базы данных TextServer по умолчанию (например, итераторы и словари прерываний ICU).

<a id="entry-9757d2616e9ca7"></a>

### `_get_support_data_info() → String`

Модификаторы `virtual const`

Возвращает описание базы данных TextServer (например, итераторов и словарей прерываний ICU).

<a id="entry-b41cc94c50cda0"></a>

### `_has(rid: RID) → bool`

Модификаторы `virtual required`

Возвращает `true`, если `rid` является допустимым ресурсом, принадлежащим этому текстовому серверу.

<a id="entry-b15ff67739b103"></a>

### `_has_feature(feature: int) → bool`

Модификаторы `virtual required const`

Аргумент `feature` · Перечисление `TextServer.Feature`

Возвращает `true`, если сервер поддерживает функцию.

<a id="entry-b38e6ea8fcfa60"></a>

### `_is_confusable(string: String, dict: PackedStringArray) → int`

Модификаторы `virtual const`

Возвращает индекс первой строки в `dict`, которую визуально можно спутать с `string`, или `-1`, если ничего не найдено.

<a id="entry-d45c4d1d92d1f2"></a>

### `_is_locale_right_to_left(locale: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если язык написания — справа налево.

<a id="entry-27a4d786a7e3b7"></a>

### `_is_locale_using_support_data(locale: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если локаль требует поддержки данных текстового сервера для переноса строк/слов.

<a id="entry-b31d2390a99a72"></a>

### `_is_valid_identifier(string: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если `string` является допустимым идентификатором.

<a id="entry-32269763ebef5e"></a>

### `_is_valid_letter(unicode: int) → bool`

Модификаторы `virtual const`

Обработчик операции `TextServer.is_valid_letter`. Контракт базового метода приведён ниже.

Возвращает `true`, если указанная кодовая точка является допустимой буквой, т. е. принадлежит к категории Unicode «L».

<a id="entry-dd71a29192b02a"></a>

### `_load_support_data(filename: String) → bool`

Модификаторы `virtual`

Загружает дополнительную базу данных TextServer (например, итераторы прерываний ICU и словари).

<a id="entry-256e4912726a96"></a>

### `_name_to_tag(name: String) → int`

Модификаторы `virtual const`

Преобразует заданное читаемое имя функции, варианта, шрифта или языка в тег OpenType.

<a id="entry-d708887322ffd8"></a>

### `_parse_number(number: String, language: String) → String`

Модификаторы `virtual const`

Преобразует `number` из системы счисления, используемой в заданном `language`, в западный арабский язык (0..9).
Если `language` — пустая строка, будет использоваться активная локаль.

**deprecated** Вместо этого используйте `TranslationServer.parse_number`.

<a id="entry-7e5ddc913dbd66"></a>

### `_parse_structured_text(parser_type: int, args: Array, text: String) → Vector3i[]`

Модификаторы `virtual const`

Аргумент `parser_type` · Перечисление `TextServer.StructuredTextParser`

Реализация функции переопределения алгоритма BiDi по умолчанию.

<a id="entry-33c421e5cd4e72"></a>

### `_percent_sign(language: String) → String`

Модификаторы `virtual const`

Возвращает знак процента, используемый в заданном языке `language`.

**deprecated** Вместо этого используйте `TranslationServer.get_percent_sign`.

<a id="entry-7a1c8aaaaa04fc"></a>

### `_reference_oversampling_level(oversampling: float) → void`

Модификаторы `virtual`

Увеличивает количество ссылок указанного уровня передискретизации. Этот метод вызывается [Viewport](type-Viewport.md)-ом и не должен использоваться напрямую.

<a id="entry-96e83f7f85f710"></a>

### `_save_support_data(filename: String) → bool`

Модификаторы `virtual const`

Сохраняет дополнительную базу данных TextServer (например, итераторы и словари прерываний ICU) в файл.

<a id="entry-c6c1296c0c85dd"></a>

### `_shaped_get_run_count(shaped: RID) → int`

Модификаторы `virtual const`

Возвращает количество однородных текстовых фрагментов в буфере.

<a id="entry-8073d16eeb5944"></a>

### `_shaped_get_run_direction(shaped: RID, index: int) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.Direction`

Возвращает направление выполнения текста `index` (в визуальном порядке).

<a id="entry-ca003605ed4c4c"></a>

### `_shaped_get_run_font_rid(shaped: RID, index: int) → RID`

Модификаторы `virtual const`

Возвращает RID шрифта текстового потока `index` (в визуальном порядке).

<a id="entry-91800394e6d77d"></a>

### `_shaped_get_run_font_size(shaped: RID, index: int) → int`

Модификаторы `virtual const`

Возвращает размер шрифта текстового фрагмента `index` (в визуальном порядке).

<a id="entry-284a132a53abe9"></a>

### `_shaped_get_run_glyph_range(shaped: RID, index: int) → Vector2i`

Модификаторы `virtual const`

Возвращает диапазон глифов для текстового прогона `index` (в визуальном порядке).

<a id="entry-bfaa353e8972d6"></a>

### `_shaped_get_run_language(shaped: RID, index: int) → String`

Модификаторы `virtual const`

Возвращает язык текста `index` (в визуальном порядке).

<a id="entry-4650ac9cc189d1"></a>

### `_shaped_get_run_object(shaped: RID, index: int) → Variant`

Модификаторы `virtual const`

Возвращает внедренный объект текстового потока `index` (в визуальном порядке).

<a id="entry-6144e31f153d2f"></a>

### `_shaped_get_run_range(shaped: RID, index: int) → Vector2i`

Модификаторы `virtual const`

Возвращает диапазон исходного текста для текстового прогона `index` (в визуальном порядке).

<a id="entry-8cd136afa521e8"></a>

### `_shaped_get_run_text(shaped: RID, index: int) → String`

Модификаторы `virtual const`

Возвращает исходный текст текстового прогона `index` (в визуальном порядке).

<a id="entry-d161c3416a9194"></a>

### `_shaped_get_span_count(shaped: RID) → int`

Модификаторы `virtual required const`

Возвращает количество текстовых диапазонов, добавленных с помощью `_shaped_text_add_string` или `_shaped_text_add_object`.

<a id="entry-ba4109b60159e0"></a>

### `_shaped_get_span_embedded_object(shaped: RID, index: int) → Variant`

Модификаторы `virtual required const`

Возвращает текстовый встроенный ключ объекта.

<a id="entry-77899934544e1c"></a>

### `_shaped_get_span_meta(shaped: RID, index: int) → Variant`

Модификаторы `virtual required const`

Возвращает метаданные текстового диапазона.

<a id="entry-02c422a4c8f5c4"></a>

### `_shaped_get_span_object(shaped: RID, index: int) → Variant`

Модификаторы `virtual required const`

Возвращает встроенный ключ объекта текстового диапазона.

<a id="entry-4ff4c904091778"></a>

### `_shaped_get_span_text(shaped: RID, index: int) → String`

Модификаторы `virtual required const`

Возвращает исходный текст диапазона текста.

<a id="entry-e970d2305c324f"></a>

### `_shaped_get_text(shaped: RID) → String`

Модификаторы `virtual required const`

Возвращает исходный текст текстового буфера, включая символы замены объектов.

<a id="entry-a1381f25bb25c3"></a>

### `_shaped_set_span_update_font(shaped: RID, index: int, fonts: RID[], size: int, opentype_features: Dictionary) → void`

Модификаторы `virtual required`

Изменяет шрифт текстового диапазона, размер шрифта и функции OpenType, не изменяя текст.

<a id="entry-0ffb383c78a1dc"></a>

### `_shaped_text_add_object(shaped: RID, key: Variant, size: Vector2, inline_align: int, length: int, baseline: float) → bool`

Модификаторы `virtual required`

Аргумент `inline_align` · Перечисление `InlineAlignment`

Добавляет встроенный объект в текстовый буфер, `key` должен быть уникальным. В тексте объект представлен как `length` символов замены объекта.

<a id="entry-46dc8834932816"></a>

### `_shaped_text_add_string(shaped: RID, text: String, fonts: RID[], size: int, opentype_features: Dictionary, language: String, meta: Variant) → bool`

Модификаторы `virtual required`

Добавляет текстовый диапазон и шрифт для его отображения в текстовом буфере.

<a id="entry-d5fa2b5d8ad21a"></a>

### `_shaped_text_clear(shaped: RID) → void`

Модификаторы `virtual required`

Очищает текстовый буфер (удаляет текст и встроенные объекты).

<a id="entry-1d700a78921100"></a>

### `_shaped_text_closest_character_pos(shaped: RID, pos: int) → int`

Модификаторы `virtual const`

Возвращает позицию составного символа, ближайшую к `pos`.

<a id="entry-2d937bd1b054ca"></a>

### `_shaped_text_draw(shaped: RID, canvas: RID, pos: Vector2, clip_l: float, clip_r: float, color: Color, oversampling: float) → void`

Модификаторы `virtual const`

Нарисуйте сформированный текст на холсте в заданной позиции с `color`. `pos` указывает самую левую точку базовой линии (для горизонтальной компоновки) или самую верхнюю точку базовой линии (для вертикальной компоновки). Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-b18d9012a233b8"></a>

### `_shaped_text_draw_outline(shaped: RID, canvas: RID, pos: Vector2, clip_l: float, clip_r: float, outline_size: int, color: Color, oversampling: float) → void`

Модификаторы `virtual const`

Нарисуйте контур сформированного текста в элементе холста в заданной позиции с `color`. `pos` указывает самую левую точку базовой линии (для горизонтальной компоновки) или самую верхнюю точку базовой линии (для вертикальной компоновки). Если `oversampling` больше нуля, он используется как фактор передискретизации шрифта, в противном случае используются настройки передискретизации области просмотра.

<a id="entry-8ccc3943473f58"></a>

### `_shaped_text_duplicate(shaped: RID) → RID`

Модификаторы `virtual required`

Дублирует текстовый буфер заданной формы.

<a id="entry-13afd879bd1dde"></a>

### `_shaped_text_fit_to_width(shaped: RID, width: float, justification_flags: int) → float`

Модификаторы `virtual`

Аргумент `justification_flags` · Перечисление `TextServer.JustificationFlag` · Битовая маска `true`

Изменяет ширину текста до указанной ширины, возвращает новую ширину текста.

<a id="entry-7d8766c6304750"></a>

### `_shaped_text_get_ascent(shaped: RID) → float`

Модификаторы `virtual required const`

Возвращает высоту текста (количество пикселей над базовой линией для горизонтального расположения или слева от базовой линии для вертикального расположения).

<a id="entry-37be182ceadde6"></a>

### `_shaped_text_get_carets(shaped: RID, position: int, r_caret: CaretInfo*) → void`

Модификаторы `virtual const`

Возвращает формы кареток, соответствующие смещению символа `position` в тексте. Возвращаемая форма каретки — прямоугольник шириной в 1 пиксель.

<a id="entry-449fe9e9cf2a40"></a>

### `_shaped_text_get_character_breaks(shaped: RID) → PackedInt32Array`

Модификаторы `virtual const`

Возвращает массив границ составных символов.

<a id="entry-aa93fa2295a62e"></a>

### `_shaped_text_get_custom_ellipsis(shaped: RID) → int`

Модификаторы `virtual const`

Возвращает символ многоточия, используемый для обрезки текста.

<a id="entry-28e367fcf48528"></a>

### `_shaped_text_get_custom_punctuation(shaped: RID) → String`

Модификаторы `virtual const`

Возвращает список пользовательских знаков препинания, используемых для разбиения слов. Если задана пустая строка, используются значения по умолчанию сервера.

<a id="entry-007d36d7522cfd"></a>

### `_shaped_text_get_descent(shaped: RID) → float`

Модификаторы `virtual required const`

Возвращает смещение текста (количество пикселей ниже базовой линии для горизонтальной компоновки или справа от базовой линии для вертикальной).

<a id="entry-c1221acceaff57"></a>

### `_shaped_text_get_direction(shaped: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.Direction`

Возвращает направление текста.

<a id="entry-31bf615d632fb6"></a>

### `_shaped_text_get_dominant_direction_in_range(shaped: RID, start: int, end: int) → int`

Модификаторы `virtual const`

Возвращает доминирующее направление в диапазоне текста.

<a id="entry-69e08c21e1eb1f"></a>

### `_shaped_text_get_ellipsis_glyph_count(shaped: RID) → int`

Модификаторы `virtual required const`

Возвращает количество глифов в многоточии.

<a id="entry-ec45177364e37d"></a>

### `_shaped_text_get_ellipsis_glyphs(shaped: RID) → const Glyph*`

Модификаторы `virtual required const`

Возвращает массив глифов в многоточии.

<a id="entry-955c75107a8763"></a>

### `_shaped_text_get_ellipsis_pos(shaped: RID) → int`

Модификаторы `virtual required const`

Возвращает положение многоточия.

<a id="entry-76a65895e4fe75"></a>

### `_shaped_text_get_glyph_count(shaped: RID) → int`

Модификаторы `virtual required const`

Возвращает количество глифов в буфере.

<a id="entry-294c3926a3fe66"></a>

### `_shaped_text_get_glyphs(shaped: RID) → const Glyph*`

Модификаторы `virtual required const`

Возвращает массив глифов в визуальном порядке.

<a id="entry-b3f5ed31347142"></a>

### `_shaped_text_get_grapheme_bounds(shaped: RID, pos: int) → Vector2`

Модификаторы `virtual const`

Возвращает границы составного символа как смещения от начала строки.

<a id="entry-75881141cb94eb"></a>

### `_shaped_text_get_inferred_direction(shaped: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.Direction`

Возвращает направление текста, выведенное алгоритмом BiDi.

<a id="entry-059358bbe78e91"></a>

### `_shaped_text_get_line_breaks(shaped: RID, width: float, start: int, break_flags: int) → PackedInt32Array`

Модификаторы `virtual const`

Аргумент `break_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Разбивает текст на строки и возвращает диапазоны символов для каждой строки.

<a id="entry-83320537c6ed33"></a>

### `_shaped_text_get_line_breaks_adv(shaped: RID, width: PackedFloat32Array, start: int, once: bool, break_flags: int) → PackedInt32Array`

Модификаторы `virtual const`

Аргумент `break_flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Разбивает текст на строки и столбцы. Возвращает диапазоны символов для каждого сегмента.

<a id="entry-a212f0e6b681a2"></a>

### `_shaped_text_get_object_glyph(shaped: RID, key: Variant) → int`

Модификаторы `virtual required const`

Возвращает индекс глифа встроенного объекта.

<a id="entry-e07726dd8488c0"></a>

### `_shaped_text_get_object_range(shaped: RID, key: Variant) → Vector2i`

Модификаторы `virtual required const`

Возвращает диапазон символов встроенного объекта.

<a id="entry-ec615c9fb8760f"></a>

### `_shaped_text_get_object_rect(shaped: RID, key: Variant) → Rect2`

Модификаторы `virtual required const`

Возвращает ограничивающий прямоугольник встроенного объекта.

<a id="entry-2a29fe8c6b3f69"></a>

### `_shaped_text_get_objects(shaped: RID) → Array`

Модификаторы `virtual required const`

Возвращает массив встроенных объектов.

<a id="entry-ca1aa08dda2d55"></a>

### `_shaped_text_get_orientation(shaped: RID) → int`

Модификаторы `virtual const`

Перечисление результата `TextServer.Orientation`

Возвращает ориентацию текста.

<a id="entry-4bc7a0569049f8"></a>

### `_shaped_text_get_parent(shaped: RID) → RID`

Модификаторы `virtual required const`

Возвращает родительский буфер, из которого взята подстрока.

<a id="entry-0573bbe016b150"></a>

### `_shaped_text_get_preserve_control(shaped: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если текстовый буфер настроен для отображения управляющих символов.

<a id="entry-664c65ab24e513"></a>

### `_shaped_text_get_preserve_invalid(shaped: RID) → bool`

Модификаторы `virtual const`

Возвращает `true`, если текстовый буфер настроен на отображение шестнадцатеричных кодов вместо недопустимых символов.

<a id="entry-6d1b53758a7703"></a>

### `_shaped_text_get_range(shaped: RID) → Vector2i`

Модификаторы `virtual required const`

Возвращает диапазон символов буфера подстроки в родительском буфере.

<a id="entry-318bdb7dfa0803"></a>

### `_shaped_text_get_selection(shaped: RID, start: int, end: int) → PackedVector2Array`

Модификаторы `virtual const`

Возвращает прямоугольники выделения для указанного диапазона символов.

<a id="entry-ff6f1f8326a3b9"></a>

### `_shaped_text_get_size(shaped: RID) → Vector2`

Модификаторы `virtual required const`

Возвращает размер текста.

<a id="entry-1d615072747884"></a>

### `_shaped_text_get_spacing(shaped: RID, spacing: int) → int`

Модификаторы `virtual const`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Возвращает дополнительный интервал, добавленный между глифами или линиями в пикселях.

<a id="entry-17c89de448bab8"></a>

### `_shaped_text_get_trim_pos(shaped: RID) → int`

Модификаторы `virtual required const`

Возвращает положение обрезки выхода за пределы.

<a id="entry-06c6e10c756bd8"></a>

### `_shaped_text_get_underline_position(shaped: RID) → float`

Модификаторы `virtual required const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-7a427e5c199f25"></a>

### `_shaped_text_get_underline_thickness(shaped: RID) → float`

Модификаторы `virtual required const`

Возвращает толщину подчеркивания.

<a id="entry-fe538d4574f359"></a>

### `_shaped_text_get_width(shaped: RID) → float`

Модификаторы `virtual required const`

Возвращает ширину (для горизонтального расположения) или высоту (для вертикального расположения) текста.

<a id="entry-4ef57a60bfaacc"></a>

### `_shaped_text_get_word_breaks(shaped: RID, grapheme_flags: int, skip_grapheme_flags: int) → PackedInt32Array`

Модификаторы `virtual const`

Аргумент `grapheme_flags` · Перечисление `TextServer.GraphemeFlag` · Битовая маска `true`

Аргумент `skip_grapheme_flags` · Перечисление `TextServer.GraphemeFlag` · Битовая маска `true`

Разбивает текст на слова и возвращает массив диапазонов символов. Используйте `grapheme_flags`, чтобы задать, какие символы используются для разбиения.

<a id="entry-f1b6b8d765081c"></a>

### `_shaped_text_has_object(shaped: RID, key: Variant) → bool`

Модификаторы `virtual required const`

Возвращает `true`, если объект с `key` встроен в этот текстовый буфер заданной формы.

<a id="entry-90ef59884e3c88"></a>

### `_shaped_text_hit_test_grapheme(shaped: RID, coord: float) → int`

Модификаторы `virtual const`

Возвращает индекс графемы с указанным смещением пикселей относительно базовой линии или `-1`, если ничего не найдено.

<a id="entry-cb6145067d2da3"></a>

### `_shaped_text_hit_test_position(shaped: RID, coord: float) → int`

Модификаторы `virtual const`

Возвращает смещение символа каретки на указанное смещение пикселей на базовой линии. Эта функция всегда возвращает допустимую позицию.

<a id="entry-16ba3f1865284b"></a>

### `_shaped_text_is_ready(shaped: RID) → bool`

Модификаторы `virtual required const`

Возвращает `true`, если буфер успешно сформирован.

<a id="entry-c2861114e29e66"></a>

### `_shaped_text_next_character_pos(shaped: RID, pos: int) → int`

Модификаторы `virtual const`

Возвращает конечную позицию составного символа, ближайшую к `pos`.

<a id="entry-8aa34ea845a591"></a>

### `_shaped_text_next_grapheme_pos(shaped: RID, pos: int) → int`

Модификаторы `virtual const`

Возвращает конечную позицию графемы, ближайшую к `pos`.

<a id="entry-297e2d5385d3b6"></a>

### `_shaped_text_overrun_trim_to_width(shaped: RID, width: float, trim_flags: int) → void`

Модификаторы `virtual`

Аргумент `trim_flags` · Перечисление `TextServer.TextOverrunFlag` · Битовая маска `true`

Обрезает текст, если он превышает заданную ширину.

<a id="entry-cc3ea8c94632d0"></a>

### `_shaped_text_prev_character_pos(shaped: RID, pos: int) → int`

Модификаторы `virtual const`

Возвращает начальную позицию составного символа, ближайшую к `pos`.

<a id="entry-5494912a30bb6d"></a>

### `_shaped_text_prev_grapheme_pos(shaped: RID, pos: int) → int`

Модификаторы `virtual const`

Возвращает начальную позицию графемы, ближайшую к `pos`.

<a id="entry-ccc4ffd4c2e031"></a>

### `_shaped_text_resize_object(shaped: RID, key: Variant, size: Vector2, inline_align: int, baseline: float) → bool`

Модификаторы `virtual required`

Аргумент `inline_align` · Перечисление `InlineAlignment`

Устанавливает новый размер и выравнивание внедренного объекта.

<a id="entry-94ba7e8d5e7f1c"></a>

### `_shaped_text_set_bidi_override(shaped: RID, override: Array) → void`

Модификаторы `virtual`

Переопределяет BiDi для структурированного текста.

<a id="entry-452ab5b4d31926"></a>

### `_shaped_text_set_custom_ellipsis(shaped: RID, char: int) → void`

Модификаторы `virtual`

Устанавливает символ многоточия, используемый для обрезки текста.

<a id="entry-3831ef8999a1e0"></a>

### `_shaped_text_set_custom_punctuation(shaped: RID, punct: String) → void`

Модификаторы `virtual`

Задает список пользовательских знаков препинания, используемых для разрыва слов. Если задана пустая строка, используются значения по умолчанию сервера.

<a id="entry-63139b9ef6f691"></a>

### `_shaped_text_set_direction(shaped: RID, direction: int) → void`

Модификаторы `virtual`

Аргумент `direction` · Перечисление `TextServer.Direction`

Устанавливает желаемое направление текста. Если установлено значение `TextServer.DIRECTION_AUTO`, направление будет определяться на основе содержимого буфера и текущей локали.

<a id="entry-61a9870f2b9b96"></a>

### `_shaped_text_set_orientation(shaped: RID, orientation: int) → void`

Модификаторы `virtual`

Аргумент `orientation` · Перечисление `TextServer.Orientation`

Устанавливает желаемую ориентацию текста.

<a id="entry-53adfae1963006"></a>

### `_shaped_text_set_preserve_control(shaped: RID, enabled: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, текстовый буфер будет отображать управляющие символы.

<a id="entry-a7ae09a1a158fd"></a>

### `_shaped_text_set_preserve_invalid(shaped: RID, enabled: bool) → void`

Модификаторы `virtual`

Если установлено значение `true`, текстовый буфер будет отображать недопустимые символы в виде шестнадцатеричных кодов, в противном случае ничего не отображается.

<a id="entry-ea6f4017ffbf45"></a>

### `_shaped_text_set_spacing(shaped: RID, spacing: int, value: int) → void`

Модификаторы `virtual`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Устанавливает дополнительный интервал между глифами или линиями в пикселях.

<a id="entry-bdd967a6f2c986"></a>

### `_shaped_text_shape(shaped: RID) → bool`

Модификаторы `virtual required`

Формирует буфер, если он не сформирован. Возвращает `true`, если строка сформирована успешно.

<a id="entry-a9bbdd309bd939"></a>

### `_shaped_text_sort_logical(shaped: RID) → const Glyph*`

Модификаторы `virtual required`

Возвращает текстовые глифы в логическом порядке.

<a id="entry-bbd572afadf3ae"></a>

### `_shaped_text_substr(shaped: RID, start: int, length: int) → RID`

Модификаторы `virtual required const`

Возвращает текстовый буфер для подстроки текста в текстовом буфере `shaped` (включая встроенные объекты).

<a id="entry-22678c7ddbedf6"></a>

### `_shaped_text_tab_align(shaped: RID, tab_stops: PackedFloat32Array) → float`

Модификаторы `virtual`

Выравнивает сформированный текст по заданным позициям табуляции.

<a id="entry-766f1a084d0f41"></a>

### `_shaped_text_update_breaks(shaped: RID) → bool`

Модификаторы `virtual`

Обновляет точки разрыва в сформированном тексте. Этот метод вызывается реализацией функций разрыва текста по умолчанию.

<a id="entry-8f796cbaf2af7f"></a>

### `_shaped_text_update_justification_ops(shaped: RID) → bool`

Модификаторы `virtual`

Обновляет точки выравнивания в сформированном тексте. Этот метод вызывается реализацией функций выравнивания текста по умолчанию.

<a id="entry-6b949f65a11f75"></a>

### `_spoof_check(string: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если `string` может быть попыткой запутать читателя.

<a id="entry-d87d7299ba31ac"></a>

### `_string_get_character_breaks(string: String, language: String) → PackedInt32Array`

Модификаторы `virtual const`

Возвращает массив границ составных символов.

<a id="entry-ddad4dc13d3815"></a>

### `_string_get_word_breaks(string: String, language: String, chars_per_line: int) → PackedInt32Array`

Модификаторы `virtual const`

Возвращает массив границ разрывов слов. Элементы в возвращаемом массиве являются смещениями начала и конца слов. Поэтому длина массива всегда четная.

<a id="entry-ddc2a906c08559"></a>

### `_string_to_lower(string: String, language: String) → String`

Модификаторы `virtual const`

Возвращает строку, преобразованную в `строчную`.

<a id="entry-5f9567f8d20369"></a>

### `_string_to_title(string: String, language: String) → String`

Модификаторы `virtual const`

Возвращает строку, преобразованную в формат `Title Case`.

<a id="entry-1997c2a5876d8a"></a>

### `_string_to_upper(string: String, language: String) → String`

Модификаторы `virtual const`

Возвращает строку, преобразованную в `ВЕРХНИЙ РЕГИСТР`.

<a id="entry-a6f6300497baa2"></a>

### `_strip_diacritics(string: String) → String`

Модификаторы `virtual const`

Удаляет диакритические знаки из строки.

<a id="entry-b020b12ee1a06a"></a>

### `_tag_to_name(tag: int) → String`

Модификаторы `virtual const`

Преобразует заданный тег OpenType в читаемое имя элемента, варианта, шрифта или языка.

<a id="entry-6f7d50a79570ec"></a>

### `_unreference_oversampling_level(oversampling: float) → void`

Модификаторы `virtual`

Уменьшает количество ссылок указанного уровня передискретизации и освобождает кэш шрифтов для уровня передискретизации, когда количество ссылок достигает нуля. Этот метод вызывается в [Viewport](type-Viewport.md) и не должен использоваться напрямую.

## Реализация в исходниках

- [servers/text/text_server_extension.cpp](../source/servers/c734a34dd56e8b.html)
