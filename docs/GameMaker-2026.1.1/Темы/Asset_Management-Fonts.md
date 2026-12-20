# Asset Management / Fonts

[Все разделы](../Темы.md)

<a id="p-c6df401c2a0e"></a>

## Fonts

У GameMaker есть несколько функций для получения информации из шрифтов, добавленных с помощью редактора и функций, которые могут быть использованы для изменения, добавления или удаления шрифтов из вашей игры в Runtime.

Разделы страницы — Fonts and Text Rendering, Regular, SDF Rendering, Visual Comparison, Function Reference, Asset Info, Texture, Adding/Removing Fonts, Configuration, SDF, Drawing.

Функция font_add может быть использована для добавления шрифтов во время работы, включая нестандартные шрифты, такие как азиатские шрифты глифа, из *.ttf или *.otf файла.

Текст в GameMaker нарисован с помощью шрифта draw_set_font.

Это обычный способ рисовать текст в GameMaker.

Для замены недостающих глифов, которые могут быть у вас в указанном шрифте при записи на рисунке, используется символ Unicode 9647 ( ). Если у вашего шрифта нет, например, символа °, то написание 90° фактически произведет 90.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/Fonts.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/Fonts.htm)

<a id="p-f9a180bb9375"></a>

## font_add

Функция служит для добавления шрифта в вашу игру из файла шрифта, содержащегося в Встроенных Файлах. Вы можете определить размер шрифта (в точках), а также указать, должен ли шрифт быть жирным или курсивом, и вы также можете определить диапазон символов для включения.

[Сигнатура и параметры font_add](../API/Asset_Management-Fonts.md#font_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add.htm)

<a id="p-a993f05f7972"></a>

## font_add_enable_aa

Функция служит для создания или отключения противоанимации (AA) для шрифтов, добавленных с помощью font_add(). Эта функция должна быть вызвана до того, как вы добавите какие-либо шрифты и настройка на true позволит AA, а установка на false отключит ее.

[Сигнатура и параметры font_add_enable_aa](../API/Asset_Management-Fonts.md#font_add_enable_aa)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_enable_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_enable_aa.htm)

<a id="p-a671d0b5bdf0"></a>

## font_add_get_enable_aa

Функция служит для проверки того, включена ли противоанимация (AA) для шрифтов, добавленных с помощью font_add(). Функция возвратит true, если включена AA, и false, если нет.

[Сигнатура и параметры font_add_get_enable_aa](../API/Asset_Management-Fonts.md#font_add_get_enable_aa)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_get_enable_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_get_enable_aa.htm)

<a id="p-7039209fe47d"></a>

## font_add_sprite

С помощью функции можно использовать полосу спрайтного изображения для создания нового параметра шрифта, где каждая анимация будет отдельным символом или буквой. Указатель - это номер карты UTF-8 для первого символа и диапазоны для использования те же, что и для обычного шрифта, начиная с "!", но помните, что вы должны включать только то, что вам нужно, и что вы должны использовать функцию Орд для получения правильного значения UTF-8 для стартовой буквы.

[Сигнатура и параметры font_add_sprite](../API/Asset_Management-Fonts.md#font_add_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite.htm)

<a id="p-2b02cd237474"></a>

## font_add_sprite_ext

С помощью функции можно использовать полосу спрайта изображения (самое спрайтное изображение должно быть sprite performent из Asset Browser, или sprite изображения, которое вы добавили в игровые активы с использованием sprite_add) для создания нового параметра шрифта, где каждая анимация будет отдельным символом или буквой. В отличие от обычного font_add_sprite, который имеет конкретный порядок для анимационных рам спрайтного изображения, эта функция будет картировать спрайтные анимационные системы изображения на основе аргумента string_map функции.

[Сигнатура и параметры font_add_sprite_ext](../API/Asset_Management-Fonts.md#font_add_sprite_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite_ext.htm)

<a id="p-898642f8ae0c"></a>

## font_cache_glyph

Эта функция позволяет вам до кэша глиф-героя из шрифта.

[Сигнатура и параметры font_cache_glyph](../API/Asset_Management-Fonts.md#font_cache_glyph)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_cache_glyph.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_cache_glyph.htm)

<a id="p-c8fd7e8a04c5"></a>

## font_delete

С помощью функции можно удалить параметр шрифта из игры. Это постоянное удаление, и изменения комнат или повторное обновление игры не вернут удалённый шрифт обратно.

[Сигнатура и параметры font_delete](../API/Asset_Management-Fonts.md#font_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_delete.htm)

<a id="p-fe0572dc5af8"></a>

## font_enable_effects

Эта функция используется для обеспечения различных эффектов на шрифте SDF. Этот шрифт должен был быть доступен для использования SDF в редакторе шрифта или в режиме работы с использованием font_enable_sdf.

[Сигнатура и параметры font_enable_effects](../API/Asset_Management-Fonts.md#font_enable_effects)

Разделы страницы — Effects, General, Outline, Glow, Drop Shadow.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_effects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_effects.htm)

<a id="p-1bd9197fd830"></a>

## font_enable_sdf

Эта функция используется для создания или отключения SDF Rendering для данного шрифта. Шрифт должен быть добавлен с помощью font_add() и загружен из файла шрифта - вы не можете использовать SDF с шрифтами или шрифтами, добавленными через IDE.

[Сигнатура и параметры font_enable_sdf](../API/Asset_Management-Fonts.md#font_enable_sdf)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_sdf.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_sdf.htm)

<a id="p-0ef7ee2430e1"></a>

## font_exists

Эта функция возвращает, существует ли шрифт с указанным индексом или нет. Вы можете проверить индексы шрифта, как определено в Asset Browser, или шрифты, которые были добавлены с помощью функций font_add().

[Сигнатура и параметры font_exists](../API/Asset_Management-Fonts.md#font_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_exists.htm)

<a id="p-514d7a6bee9e"></a>

## font_get_bold

С помощью функции можно проверить любой параметр шрифта, есть ли у него жирным флагом или нет. Если функция будет возвращена true, то в противном случае он возвратит false.

[Сигнатура и параметры font_get_bold](../API/Asset_Management-Fonts.md#font_get_bold)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_bold.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_bold.htm)

<a id="p-85ce3c9f26b4"></a>

## font_get_first

При определении шрифта в GameMaker вы можете определить диапазон персонажей для включения. Это потому, что сам шрифт фактически не включен в вашу игру (по юридическим причинам), но изображение шрифта включено на странице текстуры, и именно это будет использоваться в вашей игре (как и любой другой графический актив).

[Сигнатура и параметры font_get_first](../API/Asset_Management-Fonts.md#font_get_first)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_first.htm)

<a id="p-7fa55b10e620"></a>

## font_get_fontname

С помощью функции можно получить фактическое имя системы данного шрифта. Эта функция возвращает строку, а не индекс, и имя будет зависеть от используемого шрифта.

[Сигнатура и параметры font_get_fontname](../API/Asset_Management-Fonts.md#font_get_fontname)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_fontname.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_fontname.htm)

<a id="p-938bcc04ee93"></a>

## font_get_info

Эта функция используется для извлечения информации для данного шрифта. Вы предлагаете индекс шрифта, который может быть активом, добавленным с помощью Asset Browser или шрифтом, добавленным в режиме работы.

[Сигнатура и параметры font_get_info](../API/Asset_Management-Fonts.md#font_get_info)

Разделы страницы — Glyphs Struct.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_info.htm)

<a id="p-82bacfb8e75d"></a>

## font_get_italic

С помощью функции можно проверить любой параметр шрифта, есть ли у него курсивный флаг или нет. Если функция будет возвращена true, то в противном случае он возвратит false.

[Сигнатура и параметры font_get_italic](../API/Asset_Management-Fonts.md#font_get_italic)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_italic.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_italic.htm)

<a id="p-a06edd3f7ba4"></a>

## font_get_last

Функция служит для поиска последнего символа (как значение UTF-8), который использовался при добавлении в вашу игру параметра шрифта.

[Сигнатура и параметры font_get_last](../API/Asset_Management-Fonts.md#font_get_last)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_last.htm)

<a id="p-b05e0adb4336"></a>

## font_get_name

Функция служит для получения имени (как строки), которое было дано шрифту, когда он был добавлен в качестве актива GameMaker Asset Browser. Обратите внимание, что это только строка и не может быть использована для прямой ссылки на шрифт - для этого вам понадобится индекс шрифта.

[Сигнатура и параметры font_get_name](../API/Asset_Management-Fonts.md#font_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_name.htm)

<a id="p-078817a6febd"></a>

## font_get_sdf_enabled

Эта функция возвращает, включена ли SDF Rendering для данного шрифта или нет.

[Сигнатура и параметры font_get_sdf_enabled](../API/Asset_Management-Fonts.md#font_get_sdf_enabled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_enabled.htm)

<a id="p-3d24b448aedc"></a>

## font_get_sdf_spread

Эта функция возвращает значение распределения, используемое для данного шрифта. Шрифт должен быть приложен SDF.

[Сигнатура и параметры font_get_sdf_spread](../API/Asset_Management-Fonts.md#font_get_sdf_spread)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_spread.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_spread.htm)

<a id="p-22e379343f7c"></a>

## font_get_size

С помощью функции можно получить размер любого шрифта ресурса, который является значением, показываемым диалогом шрифта ресурсов.

[Сигнатура и параметры font_get_size](../API/Asset_Management-Fonts.md#font_get_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_size.htm)

<a id="p-10384bc3051c"></a>

## font_get_texture

Эта функция возвращает специальный указатель для страницы шрифта.

[Сигнатура и параметры font_get_texture](../API/Asset_Management-Fonts.md#font_get_texture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_texture.htm)

<a id="p-2d24a4f3a087"></a>

## font_get_uvs

Эта функция возвращает массив координатами ультрафиолетового излучения для текстовой текстуры на странице текстры, заполняя массив следующими значениями:

[Сигнатура и параметры font_get_uvs](../API/Asset_Management-Fonts.md#font_get_uvs)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_uvs.htm)

<a id="p-6ae4d4f6e881"></a>

## font_replace_sprite

С помощью функции можно использовать «приватную полосу изображения» для замены ранее созданного шрифта спрайта, где каждая анимация будет отдельным символом или буквой. Указатель — это номер карты UTF8 для первого символа и диапазоны для использования те же, что и для обычного шрифта, начиная с «!», но помните, что вы должны включать только то, что вам нужно и что вы должны использовать функцию ord() для получения правильного значения UTF8 для стартового письма.

[Сигнатура и параметры font_replace_sprite](../API/Asset_Management-Fonts.md#font_replace_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite.htm)

<a id="p-1129fb3bae6b"></a>

## font_replace_sprite_ext

Эта функция заменит шрифт изображения, который вы создали ранее с использованием функции font_add_sprite_ext(). Она использует «приватный полосу изображения», где каждая анимация является отдельным символом или буквой, и изображения отображаются на буквы, основанные на аргументе «string_map» функции.

[Сигнатура и параметры font_replace_sprite_ext](../API/Asset_Management-Fonts.md#font_replace_sprite_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite_ext.htm)

<a id="p-f6f33d376618"></a>

## font_sdf_spread

Эта функция используется для изменения распределенного значения шрифта, подключенного к SDF. Распространение ограничивает количество эффектов шрифта, которое может распространяться от края глифа.

[Сигнатура и параметры font_sdf_spread](../API/Asset_Management-Fonts.md#font_sdf_spread)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_sdf_spread.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_sdf_spread.htm)

<a id="p-10a2256b2025"></a>

## font_set_cache_size

Эта функция определяет количество смешанных копий данного шрифта, которое может быть схвачено до того, как старые будут переписаны.

[Сигнатура и параметры font_set_cache_size](../API/Asset_Management-Fonts.md#font_set_cache_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_set_cache_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_set_cache_size.htm)

<a id="p-819d8d3a962e"></a>

## font_texture_page_size

Эта встроенная переменная может быть использована для получения или установки размера страницы текстуры при использовании функции font_add(). При добавлении шрифта с использованием этой функции GameMaker создаст текстовый кэш требуемых глифов до размера, определенного этой переменной.

Если вы думаете, что вам требуется больший или меньший размер текстовой страницы, чем по умолчанию 1024px, который используется в GameMaker, вы можете установить значение с помощью этой встроенной переменной.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_texture_page_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_texture_page_size.htm)
