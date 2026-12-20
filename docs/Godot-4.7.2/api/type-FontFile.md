# FontFile

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Font](type-Font.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FontFile.xml)

Содержит исходные данные шрифта и кэш предварительно отрисованных глифов, импортированных из динамического или растрового шрифта.

[FontFile](type-FontFile.md) содержит набор глифов для представления символов Unicode, импортированных из файла шрифта, а также кэш растрированных глифов и набор резервных [Font](type-Font.md)-ов для использования.
Используйте [FontVariation](type-FontVariation.md) для доступа к определенной вариации шрифта OpenType, создания имитации жирного/наклонного начертания и рисования строк текста.
Для более сложной обработки текста используйте [FontVariation](type-FontVariation.md) вместе с [TextLine](type-TextLine.md) или [TextParagraph](type-TextParagraph.md).
Поддерживаемые форматы шрифтов:
- Динамический импортер шрифтов: TrueType (.ttf), TrueType collection (.ttc), OpenType (.otf), OpenType collection (.otc), WOFF (.woff), WOFF2 (.woff2), Type 1 (.pfb, .pfm).
- Импортер растровых шрифтов: AngelCode BMFont (.fnt, .font), текстовые и двоичные (версия 3) форматы.
- Импортер шрифтов моноширинных изображений: все поддерживаемые форматы изображений.
**Примечание:** Символ — это символ, который представляет элемент (букву, цифру и т. д.) абстрактным образом.
**Примечание:** Глиф — это битовая карта или форма, используемая для рисования одного или нескольких символов в зависимости от контекста. Индексы глифов привязаны к определенному источнику данных шрифта.
**Примечание:** Если ни один из источников данных шрифта не содержит глифов для символа, используемого в строке, рассматриваемый символ будет заменен полем, отображающим его шестнадцатеричный код.



```gdscript
var f = load("res://BarlowCondensed-Bold.ttf")
$Label.add_theme_font_override("font", f)
$Label.add_theme_font_size_override("font_size", 64)
```




```csharp
var f = ResourceLoader.Load<FontFile>("res://BarlowCondensed-Bold.ttf");
GetNode("Label").AddThemeFontOverride("font", f);
GetNode("Label").AddThemeFontSizeOverride("font_size", 64);
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-e594c4bcef673f"></a>

### `clear_cache() → void`

[font.cpp, строка 2476](../source/scene/07f3eb2cdda886.html#f101)

Удаляет все записи кэша шрифтов.

<a id="entry-8a0e9920c019d3"></a>

### `clear_glyphs(cache_index: int, size: Vector2i) → void`

[font.cpp, строка 2692](../source/scene/07f3eb2cdda886.html#f136)

Удаляет всю визуализированную информацию о глифах из записи кэша.
**Примечание:** Эта функция не удалит текстуры, связанные с глифами, используйте `remove_texture`, чтобы удалить их вручную.

<a id="entry-ed616647ae21ec"></a>

### `clear_kerning_map(cache_index: int, size: int) → void`

[font.cpp, строка 2770](../source/scene/07f3eb2cdda886.html#f149)

Удаляет все переопределения кернинга.

<a id="entry-8c3c5331da15ef"></a>

### `clear_size_cache(cache_index: int) → void`

[font.cpp, строка 2497](../source/scene/07f3eb2cdda886.html#f104)

Удаляет все размеры шрифтов из записи кэша.

<a id="entry-4f0c3eab7e27ea"></a>

### `clear_textures(cache_index: int, size: Vector2i) → void`

[font.cpp, строка 2650](../source/scene/07f3eb2cdda886.html#f129)

Удаляет все текстуры из записи кэша шрифтов.
**Примечание:** Эта функция не удалит глифы, связанные с текстурой, используйте `remove_glyph`, чтобы удалить их вручную.

<a id="entry-02032e40799012"></a>

### `get_cache_ascent(cache_index: int, size: int) → float`

[font.cpp, строка 2590](../source/scene/07f3eb2cdda886.html#f119)

Модификаторы `const`

Возвращает высоту шрифта (количество пикселей над базовой линией).

<a id="entry-37d4850bb4eaec"></a>

### `get_cache_count() → int`

[font.cpp, строка 2472](../source/scene/07f3eb2cdda886.html#f100)

Модификаторы `const`

Возвращает количество записей кэша шрифтов.

<a id="entry-905848dc3e668d"></a>

### `get_cache_descent(cache_index: int, size: int) → float`

[font.cpp, строка 2602](../source/scene/07f3eb2cdda886.html#f121)

Модификаторы `const`

Возвращает спуск шрифта (количество пикселей ниже базовой линии).

<a id="entry-f6e2d56e4c22b9"></a>

### `get_cache_scale(cache_index: int, size: int) → float`

[font.cpp, строка 2638](../source/scene/07f3eb2cdda886.html#f127)

Модификаторы `const`

Возвращает коэффициент масштабирования цветного растрового шрифта.

<a id="entry-003cd174fa2ee3"></a>

### `get_cache_underline_position(cache_index: int, size: int) → float`

[font.cpp, строка 2614](../source/scene/07f3eb2cdda886.html#f123)

Модификаторы `const`

Возвращает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-3b81cb5b3d491b"></a>

### `get_cache_underline_thickness(cache_index: int, size: int) → float`

[font.cpp, строка 2626](../source/scene/07f3eb2cdda886.html#f125)

Модификаторы `const`

Возвращает толщину подчеркивания в пикселях.

<a id="entry-e62f7b0616a111"></a>

### `get_char_from_glyph_index(size: int, glyph_index: int) → int`

[font.cpp, строка 2891](../source/scene/07f3eb2cdda886.html#f166)

Модификаторы `const`

Возвращает код символа, связанный с `glyph_index`, или `0`, если `glyph_index` недействителен. См. `get_glyph_index`.

<a id="entry-a3715cbaf558f8"></a>

### `get_embolden(cache_index: int) → float`

[font.cpp, строка 2527](../source/scene/07f3eb2cdda886.html#f109)

Модификаторы `const`

Возвращает жирность, если не равно нулю, жирнее контуры шрифта. Отрицательные значения уменьшают толщину контура.

<a id="entry-3431eecd057ec0"></a>

### `get_extra_baseline_offset(cache_index: int) → float`

[font.cpp, строка 2557](../source/scene/07f3eb2cdda886.html#f114)

Модификаторы `const`

Возвращает дополнительное смещение базовой линии (как долю высоты шрифта).

<a id="entry-9d42a1a78e2125"></a>

### `get_extra_spacing(cache_index: int, spacing: int) → int`

[font.cpp, строка 2551](../source/scene/07f3eb2cdda886.html#f113)

Модификаторы `const`

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Возвращает интервал для `spacing` в пикселях (не относительно размера шрифта).

<a id="entry-6c8ffdc422f54d"></a>

### `get_face_index(cache_index: int) → int`

[font.cpp, строка 2578](../source/scene/07f3eb2cdda886.html#f117)

Модификаторы `const`

Возвращает активный индекс начертания в коллекции TrueType / OpenType.

<a id="entry-997db95b4ec5a0"></a>

### `get_glyph_advance(cache_index: int, size: int, glyph: int) → Vector2`

[font.cpp, строка 2710](../source/scene/07f3eb2cdda886.html#f139)

Модификаторы `const`

Возвращает продвижение глифа (смещение следующего глифа).
**Примечание:** Продвижение для контуров глифов такое же, как и базовое продвижение глифа, и не сохраняется.

<a id="entry-832ce6b737068a"></a>

### `get_glyph_index(size: int, char: int, variation_selector: int) → int`

[font.cpp, строка 2886](../source/scene/07f3eb2cdda886.html#f165)

Модификаторы `const`

Возвращает индекс глифа `char`, при необходимости измененный `variation_selector`.

<a id="entry-9dd5a5dfa20800"></a>

### `get_glyph_list(cache_index: int, size: Vector2i) → PackedInt32Array`

[font.cpp, строка 2686](../source/scene/07f3eb2cdda886.html#f135)

Модификаторы `const`

Возвращает список отрисованных глифов в записи кэша.

<a id="entry-8029f1b739c03e"></a>

### `get_glyph_offset(cache_index: int, size: Vector2i, glyph: int) → Vector2`

[font.cpp, строка 2722](../source/scene/07f3eb2cdda886.html#f141)

Модификаторы `const`

Возвращает смещение глифа от базовой линии.

<a id="entry-be04b0dddab79a"></a>

### `get_glyph_size(cache_index: int, size: Vector2i, glyph: int) → Vector2`

[font.cpp, строка 2734](../source/scene/07f3eb2cdda886.html#f143)

Модификаторы `const`

Возвращает размер глифа.

<a id="entry-669ffa09889813"></a>

### `get_glyph_texture_idx(cache_index: int, size: Vector2i, glyph: int) → int`

[font.cpp, строка 2758](../source/scene/07f3eb2cdda886.html#f147)

Модификаторы `const`

Возвращает индекс кэшированной текстуры, содержащей глиф.

<a id="entry-d290fcdb242f28"></a>

### `get_glyph_uv_rect(cache_index: int, size: Vector2i, glyph: int) → Rect2`

[font.cpp, строка 2746](../source/scene/07f3eb2cdda886.html#f145)

Модификаторы `const`

Возвращает прямоугольник в кэшированной текстуре, содержащий глиф.

<a id="entry-bd63fbf7bddb4f"></a>

### `get_kerning(cache_index: int, size: int, glyph_pair: Vector2i) → Vector2`

[font.cpp, строка 2788](../source/scene/07f3eb2cdda886.html#f152)

Модификаторы `const`

Возвращает кернинг для пары глифов.

<a id="entry-707e275e3f3ea4"></a>

### `get_kerning_list(cache_index: int, size: int) → Vector2i[]`

[font.cpp, строка 2764](../source/scene/07f3eb2cdda886.html#f148)

Модификаторы `const`

Возвращает список переопределений кернинга.

<a id="entry-0b4471deaa40ab"></a>

### `get_language_support_override(language: String) → bool`

[font.cpp, строка 2814](../source/scene/07f3eb2cdda886.html#f156)

Модификаторы `const`

Возвращает `true`, если для `language` включена поддержка переопределения.

<a id="entry-51e7e03f429c80"></a>

### `get_language_support_overrides() → PackedStringArray`

[font.cpp, строка 2832](../source/scene/07f3eb2cdda886.html#f158)

Модификаторы `const`

Возвращает список переопределений поддержки языка.

<a id="entry-5d63d0232bb88d"></a>

### `get_script_support_override(script: String) → bool`

[font.cpp, строка 2848](../source/scene/07f3eb2cdda886.html#f160)

Модификаторы `const`

Возвращает `true`, если для `script` включена поддержка переопределения.

<a id="entry-680cb25dd451fc"></a>

### `get_script_support_overrides() → PackedStringArray`

[font.cpp, строка 2866](../source/scene/07f3eb2cdda886.html#f162)

Модификаторы `const`

Возвращает список переопределений поддержки скриптов.

<a id="entry-ec9721d765bb62"></a>

### `get_size_cache_list(cache_index: int) → Vector2i[]`

[font.cpp, строка 2491](../source/scene/07f3eb2cdda886.html#f103)

Модификаторы `const`

Возвращает список размеров шрифтов в кэше. Каждый размер — [Vector2i](type-Vector2i.md) с размером шрифта и размером контура.

<a id="entry-0bab7807c4c65a"></a>

### `get_texture_count(cache_index: int, size: Vector2i) → int`

[font.cpp, строка 2644](../source/scene/07f3eb2cdda886.html#f128)

Модификаторы `const`

Возвращает количество текстур, используемых записью кэша шрифтов.

<a id="entry-9c72dd025a40ac"></a>

### `get_texture_image(cache_index: int, size: Vector2i, texture_index: int) → Image`

[font.cpp, строка 2668](../source/scene/07f3eb2cdda886.html#f132)

Модификаторы `const`

Возвращает копию изображения текстуры кэша шрифта.

<a id="entry-7bc1388c6741d0"></a>

### `get_texture_offsets(cache_index: int, size: Vector2i, texture_index: int) → PackedInt32Array`

[font.cpp, строка 2680](../source/scene/07f3eb2cdda886.html#f134)

Модификаторы `const`

Возвращает копию массива, содержащего данные упаковки глифов.

<a id="entry-ebdb2edabac272"></a>

### `get_transform(cache_index: int) → Transform2D`

[font.cpp, строка 2539](../source/scene/07f3eb2cdda886.html#f111)

Модификаторы `const`

Возвращает 2D-преобразование, применяемое к контурам шрифта, может использоваться для наклона, переворачивания и поворота глифов.

<a id="entry-0d06dcffadaad7"></a>

### `get_variation_coordinates(cache_index: int) → Dictionary`

[font.cpp, строка 2515](../source/scene/07f3eb2cdda886.html#f107)

Модификаторы `const`

Возвращает координаты вариации для указанной записи кэша шрифта. См. `Font.get_supported_variation_list` для получения дополнительной информации.

<a id="entry-3dec05705c3bb0"></a>

### `load_bitmap_font(path: String) → int`

[font.cpp, строка 1478](../source/scene/07f3eb2cdda886.html#f57)

Перечисление результата `Error`

Загружает растровый шрифт AngelCode BMFont (.fnt, .font) из файла `path`.
**Предупреждение:** Этот метод следует использовать только в редакторе или в случаях, когда вам нужно загрузить внешние шрифты во время выполнения, например шрифты, расположенные в каталоге `user://`.

<a id="entry-dc0ede1d5e6356"></a>

### `load_dynamic_font(path: String) → int`

[font.cpp, строка 2094](../source/scene/07f3eb2cdda886.html#f59)

Перечисление результата `Error`

Загружает динамический шрифт TrueType (.ttf), OpenType (.otf), WOFF (.woff), WOFF2 (.woff2) или Type 1 (.pfb, .pfm) из файла `path`.
**Предупреждение:** Этот метод следует использовать только в редакторе или в случаях, когда вам нужно загрузить внешние шрифты во время выполнения, например шрифты, расположенные в каталоге `user://`.

<a id="entry-17a70c92698cae"></a>

### `remove_cache(cache_index: int) → void`

[font.cpp, строка 2482](../source/scene/07f3eb2cdda886.html#f102)

Удаляет указанную запись кэша шрифтов.

<a id="entry-81acdebb6f0b44"></a>

### `remove_glyph(cache_index: int, size: Vector2i, glyph: int) → void`

[font.cpp, строка 2698](../source/scene/07f3eb2cdda886.html#f137)

Удаляет указанную визуализированную информацию о глифах из записи кэша.
**Примечание:** Эта функция не удалит текстуры, связанные с глифами, используйте `remove_texture`, чтобы удалить их вручную.

<a id="entry-4ccc8ba2e2bb2d"></a>

### `remove_kerning(cache_index: int, size: int, glyph_pair: Vector2i) → void`

[font.cpp, строка 2776](../source/scene/07f3eb2cdda886.html#f150)

Удаляет переопределение кернинга для пары глифов.

<a id="entry-bbd32ca89e240f"></a>

### `remove_language_support_override(language: String) → void`

[font.cpp, строка 2822](../source/scene/07f3eb2cdda886.html#f157)

Удалить переопределение языковой поддержки.

<a id="entry-243021f80f7aeb"></a>

### `remove_script_support_override(script: String) → void`

[font.cpp, строка 2856](../source/scene/07f3eb2cdda886.html#f161)

Удаляет переопределение поддержки скриптов.

<a id="entry-cb9d62f310fe76"></a>

### `remove_size_cache(cache_index: int, size: Vector2i) → void`

[font.cpp, строка 2503](../source/scene/07f3eb2cdda886.html#f105)

Удаляет указанный размер шрифта из записи кэша.

<a id="entry-482af275d30743"></a>

### `remove_texture(cache_index: int, size: Vector2i, texture_index: int) → void`

[font.cpp, строка 2656](../source/scene/07f3eb2cdda886.html#f130)

Удаляет указанную текстуру из записи кэша.
**Примечание:** Эта функция не удалит глифы, связанные с текстурой. Удалите их вручную с помощью `remove_glyph`.

<a id="entry-f52f7976ec8fa4"></a>

### `render_glyph(cache_index: int, size: Vector2i, index: int) → void`

[font.cpp, строка 2800](../source/scene/07f3eb2cdda886.html#f154)

Отображает указанный глиф в текстуре кэша шрифта.

<a id="entry-308013d9d319ea"></a>

### `render_range(cache_index: int, size: Vector2i, start: int, end: int) → void`

[font.cpp, строка 2794](../source/scene/07f3eb2cdda886.html#f153)

Отображает диапазон символов в текстуру кэша шрифта.

<a id="entry-8c0a597f761fbd"></a>

### `set_cache_ascent(cache_index: int, size: int, ascent: float) → void`

[font.cpp, строка 2584](../source/scene/07f3eb2cdda886.html#f118)

Устанавливает высоту шрифта (количество пикселей над базовой линией).

<a id="entry-2ca4163385dbc7"></a>

### `set_cache_descent(cache_index: int, size: int, descent: float) → void`

[font.cpp, строка 2596](../source/scene/07f3eb2cdda886.html#f120)

Устанавливает спуск шрифта (количество пикселей ниже базовой линии).

<a id="entry-1167519550efe6"></a>

### `set_cache_scale(cache_index: int, size: int, scale: float) → void`

[font.cpp, строка 2632](../source/scene/07f3eb2cdda886.html#f126)

Устанавливает коэффициент масштабирования цветного растрового шрифта.

<a id="entry-9e4f5cc4002856"></a>

### `set_cache_underline_position(cache_index: int, size: int, underline_position: float) → void`

[font.cpp, строка 2608](../source/scene/07f3eb2cdda886.html#f122)

Устанавливает смещение подчеркивания в пикселях относительно базовой линии.

<a id="entry-69ff6c7ffb6462"></a>

### `set_cache_underline_thickness(cache_index: int, size: int, underline_thickness: float) → void`

[font.cpp, строка 2620](../source/scene/07f3eb2cdda886.html#f124)

Задает толщину подчеркивания в пикселях.

<a id="entry-bff426549eb8c9"></a>

### `set_embolden(cache_index: int, strength: float) → void`

[font.cpp, строка 2521](../source/scene/07f3eb2cdda886.html#f108)

Устанавливает жирность, если не равно нулю, жирнее контуры шрифта. Отрицательные значения уменьшают толщину контура.

<a id="entry-17d2971e2e1d58"></a>

### `set_extra_baseline_offset(cache_index: int, baseline_offset: float) → void`

[font.cpp, строка 2563](../source/scene/07f3eb2cdda886.html#f115)

Устанавливает дополнительное смещение базовой линии (как часть высоты шрифта).

<a id="entry-03df1a32136e18"></a>

### `set_extra_spacing(cache_index: int, spacing: int, value: int) → void`

[font.cpp, строка 2545](../source/scene/07f3eb2cdda886.html#f112)

Аргумент `spacing` · Перечисление `TextServer.SpacingType`

Устанавливает интервал для `spacing` на `value` в пикселях (не относительно размера шрифта).

<a id="entry-9c00764f9af576"></a>

### `set_face_index(cache_index: int, face_index: int) → void`

[font.cpp, строка 2569](../source/scene/07f3eb2cdda886.html#f116)

Устанавливает активный индекс начертания в коллекции TrueType / OpenType.

<a id="entry-0cce1e5f865b9e"></a>

### `set_glyph_advance(cache_index: int, size: int, glyph: int, advance: Vector2) → void`

[font.cpp, строка 2704](../source/scene/07f3eb2cdda886.html#f138)

Устанавливает смещение глифа (смещение следующего глифа).
**Примечание:** Смещение для контуров глифов такое же, как и базовое смещение глифа, и не сохраняется.

<a id="entry-5d38291ccdb962"></a>

### `set_glyph_offset(cache_index: int, size: Vector2i, glyph: int, offset: Vector2) → void`

[font.cpp, строка 2716](../source/scene/07f3eb2cdda886.html#f140)

Устанавливает смещение глифа от базовой линии.

<a id="entry-78c442c76541cf"></a>

### `set_glyph_size(cache_index: int, size: Vector2i, glyph: int, gl_size: Vector2) → void`

[font.cpp, строка 2728](../source/scene/07f3eb2cdda886.html#f142)

Задает размер глифа.

<a id="entry-1097ceb7359db2"></a>

### `set_glyph_texture_idx(cache_index: int, size: Vector2i, glyph: int, texture_idx: int) → void`

[font.cpp, строка 2752](../source/scene/07f3eb2cdda886.html#f146)

Устанавливает индекс кэшированной текстуры, содержащей глиф.

<a id="entry-df261634901786"></a>

### `set_glyph_uv_rect(cache_index: int, size: Vector2i, glyph: int, uv_rect: Rect2) → void`

[font.cpp, строка 2740](../source/scene/07f3eb2cdda886.html#f144)

Устанавливает прямоугольник в кэшированной текстуре, содержащей глиф.

<a id="entry-0047206dec8886"></a>

### `set_kerning(cache_index: int, size: int, glyph_pair: Vector2i, kerning: Vector2) → void`

[font.cpp, строка 2782](../source/scene/07f3eb2cdda886.html#f151)

Устанавливает кернинг для пары глифов.

<a id="entry-30a95ee111af38"></a>

### `set_language_support_override(language: String, supported: bool) → void`

[font.cpp, строка 2806](../source/scene/07f3eb2cdda886.html#f155)

Добавляет переопределение для `Font.is_language_supported`.

<a id="entry-06059a17c7337e"></a>

### `set_script_support_override(script: String, supported: bool) → void`

[font.cpp, строка 2840](../source/scene/07f3eb2cdda886.html#f159)

Добавляет переопределение для `Font.is_script_supported`.

<a id="entry-d73db21a65ccd3"></a>

### `set_texture_image(cache_index: int, size: Vector2i, texture_index: int, image: Image) → void`

[font.cpp, строка 2662](../source/scene/07f3eb2cdda886.html#f131)

Устанавливает изображение текстуры кэша шрифта.

<a id="entry-d9a15701a9f841"></a>

### `set_texture_offsets(cache_index: int, size: Vector2i, texture_index: int, offset: PackedInt32Array) → void`

[font.cpp, строка 2674](../source/scene/07f3eb2cdda886.html#f133)

Устанавливает массив, содержащий данные упаковки глифов.

<a id="entry-2efd1637915b7c"></a>

### `set_transform(cache_index: int, transform: Transform2D) → void`

[font.cpp, строка 2533](../source/scene/07f3eb2cdda886.html#f110)

Задает 2D-преобразование, применяемое к контурам шрифта, может использоваться для наклона, переворачивания и поворота глифов.

<a id="entry-7cbe0cbdef065b"></a>

### `set_variation_coordinates(cache_index: int, variation_coordinates: Dictionary) → void`

[font.cpp, строка 2509](../source/scene/07f3eb2cdda886.html#f106)

Устанавливает координаты вариации для указанной записи кэша шрифта. См. `Font.get_supported_variation_list` для получения дополнительной информации.

## Свойства

<a id="entry-9f41018db77a04"></a>

### `allow_system_fallback`

Тип `bool` · Запись `set_allow_system_fallback` · Чтение `is_allow_system_fallback` · По умолчанию `true`

Если задано значение `true`, системные шрифты могут автоматически использоваться в качестве резервных.

<a id="entry-0eb70823502912"></a>

### `antialiasing`

Тип `int` · Запись `set_antialiasing` · Чтение `get_antialiasing` · Перечисление `TextServer.FontAntialiasing` · По умолчанию `1`

Способ сглаживания шрифтов.

<a id="entry-279d896cf8389e"></a>

### `data`

Тип `PackedByteArray` · Запись `set_data` · Чтение `get_data` · По умолчанию `PackedByteArray()`

Содержимое исходного файла динамического шрифта.

<a id="entry-3924d495898d2a"></a>

### `disable_embedded_bitmaps`

Тип `bool` · Запись `set_disable_embedded_bitmaps` · Чтение `get_disable_embedded_bitmaps` · По умолчанию `true`

Если задано значение `true`, загрузка встроенного растрового изображения шрифта отключена (только растровые и цветные шрифты игнорируют это свойство).

<a id="entry-0f77089e44c51d"></a>

### `fixed_size`

Тип `int` · Запись `set_fixed_size` · Чтение `get_fixed_size` · По умолчанию `0`

Размер шрифта, используется только для растровых шрифтов.

<a id="entry-4e54255e799555"></a>

### `fixed_size_scale_mode`

Тип `int` · Запись `set_fixed_size_scale_mode` · Чтение `get_fixed_size_scale_mode` · Перечисление `TextServer.FixedSizeScaleMode` · По умолчанию `0`

Режим масштабирования, используемый только для растровых шрифтов с `fixed_size` больше нуля.

<a id="entry-b2c9178fb96351"></a>

### `font_name`

Тип `String` · Запись `set_font_name` · Чтение `get_font_name` · По умолчанию `""`

Название семейства шрифтов.

<a id="entry-7a4617c43a3cc4"></a>

### `font_stretch`

Тип `int` · Запись `set_font_stretch` · Чтение `get_font_stretch` · По умолчанию `100`

Степень растяжения шрифта по сравнению с нормальной шириной. Процентное значение между `50%` и `200%`.

<a id="entry-abdde0af03e2ff"></a>

### `font_style`

Тип `int` · Запись `set_font_style` · Чтение `get_font_style` · Перечисление `TextServer.FontStyle` · Битовая маска `true` · По умолчанию `0`

Флаги стилей шрифта.

<a id="entry-77382d0f7d06d5"></a>

### `font_weight`

Тип `int` · Запись `set_font_weight` · Чтение `get_font_weight` · По умолчанию `400`

Насыщенность (жирность) шрифта. Значение в диапазоне `100...999`, нормальная насыщенность шрифта `400`, полужирная насыщенность шрифта `700`.

<a id="entry-fe80c5f0bdc38b"></a>

### `force_autohinter`

Тип `bool` · Запись `set_force_autohinter` · Чтение `is_force_autohinter` · По умолчанию `false`

Если установлено значение `true`, поддерживается и предпочтительнее встроенного хинтинга шрифта. Используется только динамическими шрифтами (шрифты MSDF не поддерживают хинтинг).

<a id="entry-e5264d60f654bc"></a>

### `generate_mipmaps`

Тип `bool` · Запись `set_generate_mipmaps` · Чтение `get_generate_mipmaps` · По умолчанию `false`

Если установлено значение `true`, будут сгенерированы MIP-текстуры для текстур шрифтов.

<a id="entry-9b6a04491ce6a3"></a>

### `hinting`

Тип `int` · Запись `set_hinting` · Чтение `get_hinting` · Перечисление `TextServer.Hinting` · По умолчанию `1`

Режим подсказки шрифта. Используется только для шрифтов диктора.

<a id="entry-6b48ef8878e6df"></a>

### `keep_rounding_remainders`

Тип `bool` · Запись `set_keep_rounding_remainders` · Чтение `get_keep_rounding_remainders` · По умолчанию `true`

Если установлено значение `true`, при выравнивании глифов по границам пикселей остатки округления накапливаются для обеспечения более равномерного распределения глифов. Этот параметр не действует, если включено субпиксельное позиционирование.

<a id="entry-98c5bc995f5104"></a>

### `modulate_color_glyphs`

Тип `bool` · Запись `set_modulate_color_glyphs` · Чтение `is_modulate_color_glyphs` · По умолчанию `false`

Если установлено значение `true`, цветовая модуляция применяется при рисовании цветных глифов, в противном случае она применяется только к монохромным глифам.

<a id="entry-3181e532da2d2b"></a>

### `msdf_pixel_range`

Тип `int` · Запись `set_msdf_pixel_range` · Чтение `get_msdf_pixel_range` · По умолчанию `16`

Ширина диапазона вокруг фигуры между минимальным и максимальным представимым расстоянием со знаком. При использовании контуров шрифта `msdf_pixel_range` должен быть установлен как минимум в *дважды* размера самого большого контура шрифта. Значение `msdf_pixel_range` по умолчанию `16` позволяет контурам размером до `8` выглядеть правильно.

<a id="entry-cf101ba52a9eaa"></a>

### `msdf_size`

Тип `int` · Запись `set_msdf_size` · Чтение `get_msdf_size` · По умолчанию `48`

Исходный размер шрифта, используемый для генерации текстур MSDF. Более высокие значения обеспечивают большую точность, но медленнее отрисовываются и требуют больше памяти. Увеличивайте это значение только в том случае, если вы заметили видимую неточность в отрисовке глифов.

<a id="entry-145968f7487c3b"></a>

### `multichannel_signed_distance_field`

Тип `bool` · Запись `set_multichannel_signed_distance_field` · Чтение `is_multichannel_signed_distance_field` · По умолчанию `false`

Если установлено значение `true`, глифы всех размеров визуализируются с использованием одного многоканального поля знакового расстояния (MSDF), сгенерированного из динамических векторных данных шрифта. Поскольку этот подход не полагается на растеризацию шрифта каждый раз при изменении его размера, это позволяет изменять размер шрифта в реальном времени без потери производительности. Текст также не будет выглядеть зернистым для [Control](type-Control.md), которые масштабируются в уменьшенном масштабе (или для [Label3D](type-Label3D.md), просматриваемых с большого расстояния). Недостатком является то, что хинтинг шрифтов недоступен в MSDF. Отсутствие хинтингов шрифтов может привести к менее четким и менее читаемым шрифтам при малых размерах.
**Примечание:** При использовании контуров шрифтов `msdf_pixel_range` должен быть установлен как минимум в *двойной* размер самого большого контура шрифта.
**Примечание:** Рендеринг шрифтов MSDF некорректно визуализирует глифы с перекрывающимися фигурами. Перекрывающиеся формы недопустимы по стандарту OpenType, но все еще часто встречаются во многих файлах шрифтов, особенно в тех, которые конвертируются Google Fonts. Чтобы избежать проблем с перекрывающимися глифами, рассмотрите возможность загрузки файла шрифта непосредственно из типографского цеха, а не полагайтесь на Google Fonts.

<a id="entry-9819c2773dcb39"></a>

### `opentype_feature_overrides`

Тип `Dictionary` · Запись `set_opentype_feature_overrides` · Чтение `get_opentype_feature_overrides` · По умолчанию `{}`

Переопределение набора функций шрифта OpenType.

<a id="entry-1ffc54de9713fd"></a>

### `oversampling`

Тип `float` · Запись `set_oversampling` · Чтение `get_oversampling` · По умолчанию `0.0`

Положительное значение переопределяет коэффициент передискретизации области просмотра, в которой используется этот шрифт. См. `Viewport.oversampling`. Это значение не переопределяет параметр `oversampling` методов `draw_*`.

<a id="entry-f523d20b6d4432"></a>

### `style_name`

Тип `String` · Запись `set_font_style_name` · Чтение `get_font_style_name` · По умолчанию `""`

Имя стиля шрифта.

<a id="entry-cde6583530efd9"></a>

### `subpixel_positioning`

Тип `int` · Запись `set_subpixel_positioning` · Чтение `get_subpixel_positioning` · Перечисление `TextServer.SubpixelPositioning` · По умолчанию `1`

Режим субпиксельного позиционирования глифа шрифта. Субпиксельное позиционирование обеспечивает более четкий текст и лучший кернинг для шрифтов меньшего размера за счет более высокого использования памяти и более низкой скорости растеризации шрифта. Используйте `TextServer.SUBPIXEL_POSITIONING_AUTO` для автоматического включения на основе размера шрифта.

## Дополнительные методы в дампе Windows

<a id="entry-f96b2ec0d7f270"></a>

### `set_data(data: PackedByteArray) → void`

[font.cpp, строка 2115](../source/scene/07f3eb2cdda886.html#f61)

Записывает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cb1fd778ebaafa"></a>

### `get_data() → PackedByteArray`

[font.cpp, строка 2127](../source/scene/07f3eb2cdda886.html#f62)

Возвращает значение свойства `data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d46a0702d2089"></a>

### `set_font_name(name: String) → void`

[font.cpp, строка 2135](../source/scene/07f3eb2cdda886.html#f63)

Записывает значение свойства `font_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-91ce5afa7812a1"></a>

### `set_font_style_name(name: String) → void`

[font.cpp, строка 2140](../source/scene/07f3eb2cdda886.html#f64)

Записывает значение свойства `style_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e4bc07fd41531"></a>

### `set_font_style(style: bitfield::TextServer.FontStyle) → void`

[font.cpp, строка 2145](../source/scene/07f3eb2cdda886.html#f65)

Записывает значение свойства `font_style`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54f893f1fb8fb1"></a>

### `set_font_weight(weight: int) → void`

[font.cpp, строка 2150](../source/scene/07f3eb2cdda886.html#f66)

Записывает значение свойства `font_weight`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d99c1f7d8e5e8f"></a>

### `set_font_stretch(stretch: int) → void`

[font.cpp, строка 2155](../source/scene/07f3eb2cdda886.html#f67)

Записывает значение свойства `font_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20c9377d5eb5df"></a>

### `set_antialiasing(antialiasing: enum::TextServer.FontAntialiasing) → void`

[font.cpp, строка 2160](../source/scene/07f3eb2cdda886.html#f68)

Записывает значение свойства `antialiasing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a0d3066b4bce80"></a>

### `get_antialiasing() → enum::TextServer.FontAntialiasing`

[font.cpp, строка 2171](../source/scene/07f3eb2cdda886.html#f69)

Возвращает значение свойства `antialiasing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eeb061f564771c"></a>

### `set_disable_embedded_bitmaps(disable_embedded_bitmaps: bool) → void`

[font.cpp, строка 2175](../source/scene/07f3eb2cdda886.html#f70)

Записывает значение свойства `disable_embedded_bitmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd900b6f69a6b4"></a>

### `get_disable_embedded_bitmaps() → bool`

[font.cpp, строка 2186](../source/scene/07f3eb2cdda886.html#f71)

Возвращает значение свойства `disable_embedded_bitmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-386e50fc46d495"></a>

### `set_generate_mipmaps(generate_mipmaps: bool) → void`

[font.cpp, строка 2190](../source/scene/07f3eb2cdda886.html#f72)

Записывает значение свойства `generate_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85d58ba1c56b04"></a>

### `get_generate_mipmaps() → bool`

[font.cpp, строка 2201](../source/scene/07f3eb2cdda886.html#f73)

Возвращает значение свойства `generate_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5aeddd119c0c3"></a>

### `set_multichannel_signed_distance_field(msdf: bool) → void`

[font.cpp, строка 2205](../source/scene/07f3eb2cdda886.html#f74)

Записывает значение свойства `multichannel_signed_distance_field`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ee2ba92ea0dfe"></a>

### `is_multichannel_signed_distance_field() → bool`

[font.cpp, строка 2216](../source/scene/07f3eb2cdda886.html#f75)

Возвращает значение свойства `multichannel_signed_distance_field`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a919344ffdaa3c"></a>

### `set_msdf_pixel_range(msdf_pixel_range: int) → void`

[font.cpp, строка 2220](../source/scene/07f3eb2cdda886.html#f76)

Записывает значение свойства `msdf_pixel_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bbce36d7b4663f"></a>

### `get_msdf_pixel_range() → int`

[font.cpp, строка 2231](../source/scene/07f3eb2cdda886.html#f77)

Возвращает значение свойства `msdf_pixel_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7e44be35e8cb2d"></a>

### `set_msdf_size(msdf_size: int) → void`

[font.cpp, строка 2235](../source/scene/07f3eb2cdda886.html#f78)

Записывает значение свойства `msdf_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5158cfdc303fb9"></a>

### `get_msdf_size() → int`

[font.cpp, строка 2246](../source/scene/07f3eb2cdda886.html#f79)

Возвращает значение свойства `msdf_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ab9559db431213"></a>

### `set_fixed_size(fixed_size: int) → void`

[font.cpp, строка 2250](../source/scene/07f3eb2cdda886.html#f80)

Записывает значение свойства `fixed_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-312360a62cc289"></a>

### `get_fixed_size() → int`

[font.cpp, строка 2261](../source/scene/07f3eb2cdda886.html#f81)

Возвращает значение свойства `fixed_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-40fa16974628d5"></a>

### `set_fixed_size_scale_mode(fixed_size_scale_mode: enum::TextServer.FixedSizeScaleMode) → void`

[font.cpp, строка 2265](../source/scene/07f3eb2cdda886.html#f82)

Записывает значение свойства `fixed_size_scale_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dc0f3a82903dc9"></a>

### `get_fixed_size_scale_mode() → enum::TextServer.FixedSizeScaleMode`

[font.cpp, строка 2276](../source/scene/07f3eb2cdda886.html#f83)

Возвращает значение свойства `fixed_size_scale_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4649df181a8b4e"></a>

### `set_allow_system_fallback(allow_system_fallback: bool) → void`

[font.cpp, строка 2280](../source/scene/07f3eb2cdda886.html#f84)

Записывает значение свойства `allow_system_fallback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-124b44afb482a1"></a>

### `is_allow_system_fallback() → bool`

[font.cpp, строка 2291](../source/scene/07f3eb2cdda886.html#f85)

Возвращает значение свойства `allow_system_fallback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e16126a34e60c7"></a>

### `set_force_autohinter(force_autohinter: bool) → void`

[font.cpp, строка 2295](../source/scene/07f3eb2cdda886.html#f86)

Записывает значение свойства `force_autohinter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0cf41a181ae3c6"></a>

### `is_force_autohinter() → bool`

[font.cpp, строка 2306](../source/scene/07f3eb2cdda886.html#f87)

Возвращает значение свойства `force_autohinter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c162a327e7a74"></a>

### `set_modulate_color_glyphs(modulate: bool) → void`

[font.cpp, строка 2310](../source/scene/07f3eb2cdda886.html#f88)

Записывает значение свойства `modulate_color_glyphs`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f4468179ae1ec"></a>

### `is_modulate_color_glyphs() → bool`

[font.cpp, строка 2321](../source/scene/07f3eb2cdda886.html#f89)

Возвращает значение свойства `modulate_color_glyphs`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1331e18bdbbbf9"></a>

### `set_hinting(hinting: enum::TextServer.Hinting) → void`

[font.cpp, строка 2325](../source/scene/07f3eb2cdda886.html#f90)

Записывает значение свойства `hinting`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d73eed41719d89"></a>

### `get_hinting() → enum::TextServer.Hinting`

[font.cpp, строка 2336](../source/scene/07f3eb2cdda886.html#f91)

Возвращает значение свойства `hinting`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a0fd5d7e81111"></a>

### `set_subpixel_positioning(subpixel_positioning: enum::TextServer.SubpixelPositioning) → void`

[font.cpp, строка 2340](../source/scene/07f3eb2cdda886.html#f92)

Записывает значение свойства `subpixel_positioning`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1acef211494e7"></a>

### `get_subpixel_positioning() → enum::TextServer.SubpixelPositioning`

[font.cpp, строка 2351](../source/scene/07f3eb2cdda886.html#f93)

Возвращает значение свойства `subpixel_positioning`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-29aecf970d75ea"></a>

### `set_keep_rounding_remainders(keep_rounding_remainders: bool) → void`

[font.cpp, строка 2355](../source/scene/07f3eb2cdda886.html#f94)

Записывает значение свойства `keep_rounding_remainders`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8ab01a8d6c537"></a>

### `get_keep_rounding_remainders() → bool`

[font.cpp, строка 2366](../source/scene/07f3eb2cdda886.html#f95)

Возвращает значение свойства `keep_rounding_remainders`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-27139f8a1baee4"></a>

### `set_oversampling(oversampling: float) → void`

[font.cpp, строка 2370](../source/scene/07f3eb2cdda886.html#f96)

Записывает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6cc918883ec5b"></a>

### `get_oversampling() → float`

[font.cpp, строка 2381](../source/scene/07f3eb2cdda886.html#f97)

Возвращает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f7655c3aba218"></a>

### `set_opentype_feature_overrides(overrides: Dictionary) → void`

[font.cpp, строка 2874](../source/scene/07f3eb2cdda886.html#f163)

Записывает значение свойства `opentype_feature_overrides`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5bec8ebba79d87"></a>

### `get_opentype_feature_overrides() → Dictionary`

[font.cpp, строка 2882](../source/scene/07f3eb2cdda886.html#f164)

Возвращает значение свойства `opentype_feature_overrides`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/font.cpp](../source/scene/07f3eb2cdda886.html)
