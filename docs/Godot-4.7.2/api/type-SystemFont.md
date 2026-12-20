# SystemFont

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Font](type-Font.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SystemFont.xml)

Шрифт, загруженный из системного шрифта. Возвращается к шрифту темы по умолчанию, если он не реализован в хостовой ОС.

[SystemFont](type-SystemFont.md) загружает шрифт из системного шрифта с первым совпадающим именем из `font_names`.
Он попытается сопоставить стиль шрифта, но это не гарантируется.
Возвращаемый шрифт может быть частью коллекции шрифтов или быть переменным шрифтом с набором функций OpenType «weight», «width» и/или «italic».
Вы можете создать [FontVariation](type-FontVariation.md) системного шрифта для точного управления его функциями.
**Примечание:** Этот класс реализован в iOS, Linux, macOS и Windows, на других платформах он будет возвращаться к шрифту темы по умолчанию.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9f41018db77a04"></a>

### `allow_system_fallback`

Тип `bool` · Запись `set_allow_system_fallback` · Чтение `is_allow_system_fallback` · По умолчанию `true`

Если задано значение `true`, системные шрифты могут автоматически использоваться в качестве резервных.

<a id="entry-0eb70823502912"></a>

### `antialiasing`

Тип `int` · Запись `set_antialiasing` · Чтение `get_antialiasing` · Перечисление `TextServer.FontAntialiasing` · По умолчанию `1`

Способ сглаживания шрифтов.

<a id="entry-3924d495898d2a"></a>

### `disable_embedded_bitmaps`

Тип `bool` · Запись `set_disable_embedded_bitmaps` · Чтение `get_disable_embedded_bitmaps` · По умолчанию `true`

Если задано значение `true`, загрузка встроенного растрового изображения шрифта отключена (только растровые и цветные шрифты игнорируют это свойство).

<a id="entry-fef6dc3d9b6d1b"></a>

### `font_italic`

Тип `bool` · Запись `set_font_italic` · Чтение `get_font_italic` · По умолчанию `false`

Если установлено значение `true`, предпочтительным будет курсивный или наклонный шрифт.

<a id="entry-ecf0ebf8f96627"></a>

### `font_names`

Тип `PackedStringArray` · Запись `set_font_names` · Чтение `get_font_names` · По умолчанию `PackedStringArray()`

Массив названий семейств шрифтов для поиска, используется первый найденный совпадающий шрифт.

<a id="entry-7a4617c43a3cc4"></a>

### `font_stretch`

Тип `int` · Запись `set_font_stretch` · Чтение `get_font_stretch` · По умолчанию `100`

Предпочтительная величина растяжения шрифта по сравнению с нормальной шириной. Процентное значение между `50%` и `200%`.

<a id="entry-77382d0f7d06d5"></a>

### `font_weight`

Тип `int` · Запись `set_font_weight` · Чтение `get_font_weight` · По умолчанию `400`

Предпочтительная толщина (жирность) шрифта. Значение в диапазоне `100...999`, нормальная толщина шрифта `400`, жирная толщина шрифта `700`.

<a id="entry-fe80c5f0bdc38b"></a>

### `force_autohinter`

Тип `bool` · Запись `set_force_autohinter` · Чтение `is_force_autohinter` · По умолчанию `false`

Если установлено значение `true`, поддерживается автоматическая подсказка (auto-hinting), которая имеет приоритет над встроенной подсказкой шрифта.

<a id="entry-e5264d60f654bc"></a>

### `generate_mipmaps`

Тип `bool` · Запись `set_generate_mipmaps` · Чтение `get_generate_mipmaps` · По умолчанию `false`

Если установлено значение `true`, будут сгенерированы MIP-текстуры для текстур шрифтов.

<a id="entry-9b6a04491ce6a3"></a>

### `hinting`

Тип `int` · Запись `set_hinting` · Чтение `get_hinting` · Перечисление `TextServer.Hinting` · По умолчанию `1`

Режим подсказки шрифтов.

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

Если установлено значение `true`, глифы всех размеров визуализируются с использованием одного многоканального знакового поля расстояния, созданного из динамических векторных данных шрифта.

<a id="entry-1ffc54de9713fd"></a>

### `oversampling`

Тип `float` · Запись `set_oversampling` · Чтение `get_oversampling` · По умолчанию `0.0`

Положительное значение переопределяет коэффициент передискретизации области просмотра, в которой используется этот шрифт. См. `Viewport.oversampling`. Это значение не переопределяет параметр `oversampling` методов `draw_*`.

<a id="entry-cde6583530efd9"></a>

### `subpixel_positioning`

Тип `int` · Запись `set_subpixel_positioning` · Чтение `get_subpixel_positioning` · Перечисление `TextServer.SubpixelPositioning` · По умолчанию `1`

Режим субпиксельного позиционирования глифа шрифта. Субпиксельное позиционирование обеспечивает более четкий текст и лучший кернинг для шрифтов меньшего размера за счет использования памяти и скорости растеризации шрифта. Используйте `TextServer.SUBPIXEL_POSITIONING_AUTO` для автоматического включения на основе размера шрифта.

## Дополнительные методы в дампе Windows

<a id="entry-20c9377d5eb5df"></a>

### `set_antialiasing(antialiasing: enum::TextServer.FontAntialiasing) → void`

[font.cpp, строка 3512](../source/scene/07f3eb2cdda886.html#f203)

Записывает значение свойства `antialiasing`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a0d3066b4bce80"></a>

### `get_antialiasing() → enum::TextServer.FontAntialiasing`

[font.cpp, строка 3522](../source/scene/07f3eb2cdda886.html#f204)

Возвращает значение свойства `antialiasing`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eeb061f564771c"></a>

### `set_disable_embedded_bitmaps(disable_embedded_bitmaps: bool) → void`

[font.cpp, строка 3526](../source/scene/07f3eb2cdda886.html#f205)

Записывает значение свойства `disable_embedded_bitmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd900b6f69a6b4"></a>

### `get_disable_embedded_bitmaps() → bool`

[font.cpp, строка 3536](../source/scene/07f3eb2cdda886.html#f206)

Возвращает значение свойства `disable_embedded_bitmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-386e50fc46d495"></a>

### `set_generate_mipmaps(generate_mipmaps: bool) → void`

[font.cpp, строка 3540](../source/scene/07f3eb2cdda886.html#f207)

Записывает значение свойства `generate_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85d58ba1c56b04"></a>

### `get_generate_mipmaps() → bool`

[font.cpp, строка 3550](../source/scene/07f3eb2cdda886.html#f208)

Возвращает значение свойства `generate_mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4649df181a8b4e"></a>

### `set_allow_system_fallback(allow_system_fallback: bool) → void`

[font.cpp, строка 3554](../source/scene/07f3eb2cdda886.html#f209)

Записывает значение свойства `allow_system_fallback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-124b44afb482a1"></a>

### `is_allow_system_fallback() → bool`

[font.cpp, строка 3564](../source/scene/07f3eb2cdda886.html#f210)

Возвращает значение свойства `allow_system_fallback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e16126a34e60c7"></a>

### `set_force_autohinter(force_autohinter: bool) → void`

[font.cpp, строка 3568](../source/scene/07f3eb2cdda886.html#f211)

Записывает значение свойства `force_autohinter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0cf41a181ae3c6"></a>

### `is_force_autohinter() → bool`

[font.cpp, строка 3578](../source/scene/07f3eb2cdda886.html#f212)

Возвращает значение свойства `force_autohinter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c162a327e7a74"></a>

### `set_modulate_color_glyphs(modulate: bool) → void`

[font.cpp, строка 3582](../source/scene/07f3eb2cdda886.html#f213)

Записывает значение свойства `modulate_color_glyphs`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f4468179ae1ec"></a>

### `is_modulate_color_glyphs() → bool`

[font.cpp, строка 3592](../source/scene/07f3eb2cdda886.html#f214)

Возвращает значение свойства `modulate_color_glyphs`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1331e18bdbbbf9"></a>

### `set_hinting(hinting: enum::TextServer.Hinting) → void`

[font.cpp, строка 3596](../source/scene/07f3eb2cdda886.html#f215)

Записывает значение свойства `hinting`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d73eed41719d89"></a>

### `get_hinting() → enum::TextServer.Hinting`

[font.cpp, строка 3606](../source/scene/07f3eb2cdda886.html#f216)

Возвращает значение свойства `hinting`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a0fd5d7e81111"></a>

### `set_subpixel_positioning(subpixel_positioning: enum::TextServer.SubpixelPositioning) → void`

[font.cpp, строка 3610](../source/scene/07f3eb2cdda886.html#f217)

Записывает значение свойства `subpixel_positioning`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1acef211494e7"></a>

### `get_subpixel_positioning() → enum::TextServer.SubpixelPositioning`

[font.cpp, строка 3620](../source/scene/07f3eb2cdda886.html#f218)

Возвращает значение свойства `subpixel_positioning`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-29aecf970d75ea"></a>

### `set_keep_rounding_remainders(keep_rounding_remainders: bool) → void`

[font.cpp, строка 3624](../source/scene/07f3eb2cdda886.html#f219)

Записывает значение свойства `keep_rounding_remainders`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8ab01a8d6c537"></a>

### `get_keep_rounding_remainders() → bool`

[font.cpp, строка 3634](../source/scene/07f3eb2cdda886.html#f220)

Возвращает значение свойства `keep_rounding_remainders`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5aeddd119c0c3"></a>

### `set_multichannel_signed_distance_field(msdf: bool) → void`

[font.cpp, строка 3652](../source/scene/07f3eb2cdda886.html#f223)

Записывает значение свойства `multichannel_signed_distance_field`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ee2ba92ea0dfe"></a>

### `is_multichannel_signed_distance_field() → bool`

[font.cpp, строка 3662](../source/scene/07f3eb2cdda886.html#f224)

Возвращает значение свойства `multichannel_signed_distance_field`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a919344ffdaa3c"></a>

### `set_msdf_pixel_range(msdf_pixel_range: int) → void`

[font.cpp, строка 3666](../source/scene/07f3eb2cdda886.html#f225)

Записывает значение свойства `msdf_pixel_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bbce36d7b4663f"></a>

### `get_msdf_pixel_range() → int`

[font.cpp, строка 3676](../source/scene/07f3eb2cdda886.html#f226)

Возвращает значение свойства `msdf_pixel_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7e44be35e8cb2d"></a>

### `set_msdf_size(msdf_size: int) → void`

[font.cpp, строка 3680](../source/scene/07f3eb2cdda886.html#f227)

Записывает значение свойства `msdf_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5158cfdc303fb9"></a>

### `get_msdf_size() → int`

[font.cpp, строка 3690](../source/scene/07f3eb2cdda886.html#f228)

Возвращает значение свойства `msdf_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-27139f8a1baee4"></a>

### `set_oversampling(oversampling: float) → void`

[font.cpp, строка 3638](../source/scene/07f3eb2cdda886.html#f221)

Записывает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6cc918883ec5b"></a>

### `get_oversampling() → float`

[font.cpp, строка 3648](../source/scene/07f3eb2cdda886.html#f222)

Возвращает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b4fb9b1bedf4c"></a>

### `get_font_names() → PackedStringArray`

[font.cpp, строка 3701](../source/scene/07f3eb2cdda886.html#f230)

Возвращает значение свойства `font_names`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e1a51cbbed75c3"></a>

### `set_font_names(names: PackedStringArray) → void`

[font.cpp, строка 3694](../source/scene/07f3eb2cdda886.html#f229)

Записывает значение свойства `font_names`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bb718bb1e2b20"></a>

### `get_font_italic() → bool`

[font.cpp, строка 3712](../source/scene/07f3eb2cdda886.html#f232)

Возвращает значение свойства `font_italic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dbfd89975697ea"></a>

### `set_font_italic(italic: bool) → void`

[font.cpp, строка 3705](../source/scene/07f3eb2cdda886.html#f231)

Записывает значение свойства `font_italic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54f893f1fb8fb1"></a>

### `set_font_weight(weight: int) → void`

[font.cpp, строка 3716](../source/scene/07f3eb2cdda886.html#f233)

Записывает значение свойства `font_weight`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d99c1f7d8e5e8f"></a>

### `set_font_stretch(stretch: int) → void`

[font.cpp, строка 3727](../source/scene/07f3eb2cdda886.html#f235)

Записывает значение свойства `font_stretch`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/font.cpp](../source/scene/07f3eb2cdda886.html)
- [scene/resources/font.h](../source/scene/34bd7bdcc664be.html)
