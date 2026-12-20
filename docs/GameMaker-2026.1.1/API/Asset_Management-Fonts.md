# Asset Management / Fonts

[Алфавитный указатель](../Функции.md)

## font_add

`font_add(name, size, bold, italic, first, last)` → `Asset.GMFont`

**Статус** — Pure=`false`.

Функция служит для добавления шрифта в вашу игру из шрифтового файла, содержащегося в Встроенных Файлах. -1 возвращается, если функция не работает по какой-либо причине.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Путь шрифтового файла в встроенных файлах (*.ttf или *.otf). |
| `size` | `Real` | Обязательный | Размер шрифта - точки для веб-фонеров, пиксели для шрифтов файлов. |
| `bold` | `Bool` | Обязательный | Является ли шрифт жирным (true) или нет (false). |
| `italic` | `Bool` | Обязательный | Является ли шрифт курсивом (true) или нет (false). |
| `first` | `Real` | Обязательный | Первый персонаж, который включает (если вы не уверены, то начинайте 32). |
| `last` | `Real` | Обязательный | Последний персонаж, который включает (если вы не уверены, то можете перейти к 128). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to add a font to your game from a font file present in the Included Files. -1 is returned if the function fails for any reason.

`name` — The path of the font file in the Included Files (*.ttf or *.otf).

`size` — The size of the font - points for Web Fonts, pixels for file fonts.

`bold` — Whether the font is bold (true) or not (false).

`italic` — Whether the font is italic (true) or not (false).

`first` — The first character to include (if you're unsure, go for 32).

`last` — The last character to include (if you're unsure, go for 128).

</details>

**Особенности применения**

- УЧИТЫВАНИЕ Если вы включите такой шрифт в включенные файлы, то он должен быть лицензирован для распространения с игрой.
- ПРИ НАПРАВЛЕНИИ НTМL-5 курсив и жирным шрифтом поддерживается только в том случае, если в элемент шрифта или сам шрифт веб-установки включены эти символы. Они не будут синтезироваться с помощью базового шрифта.
- Когда вы загружаете шрифт в GameMaker, вы должны помнить удалить его снова (с font_delete), когда в этом больше нет необходимости, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разобьет ее.
- Обратите внимание, что файл шрифта должен быть либо *.ttf, либо *otf, который может быть также полезен для добавления нестандартных шрифтов, таких как азиатский или арабский шрифты.
- На Windows эта функция может также загружать шрифты, установленные на системе, например "Arial".

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-f9a180bb9375) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add.htm)

## font_add_enable_aa

`font_add_enable_aa(enable)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для создания или отключения противоанимации (AA) для шрифтов, добавленных с помощью font_add(). Эту функцию нужно вызвать до добавления каких-либо шрифтов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включает ли (true) или отключает (false) AA для дополнительных шрифтов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to enable or disable anti-aliasing (AA) for fonts added using font_add(). This function needs to be called before you add any fonts.

`enable` — Whether to enable (true) or disable (false) AA for added fonts.

</details>

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-a993f05f7972) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_enable_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_enable_aa.htm)

## font_add_get_enable_aa

`font_add_get_enable_aa()` → `Bool`

**Статус** — Pure=`true`.

Функция служит для проверки того, включена ли противоанимация (AA) для шрифтов, добавленных с помощью font_add(). Заметьте, что AA включена по умолчанию, но вы можете изменить состояние AA для добавленных шрифтов с использованием функции font_add_enable_aa(), если она называется до добавления шрифта.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check whether anti-aliasing (AA) is enabled for fonts added using font_add(). Note that AA is enabled by default, but you can change the AA state for added fonts using the function font_add_enable_aa(), as long as it is called before adding the font.

</details>

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-a671d0b5bdf0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_get_enable_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_get_enable_aa.htm)

## font_add_sprite

`font_add_sprite(spr, first, prop, sep)` → `Asset.GMFont`

**Статус** — Pure=`false`.

С помощью функции можно использовать «приватную полосу изображения» для создания нового параметра шрифта, где каждая анимация будет отдельным символом или буквой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `spr` | `Asset.GMSprite` | Обязательный | Спрайте изображение для добавления шрифта на основе. |
| `first` | `Real` | Обязательный | Индекс первого имеющегося символа. |
| `prop` | `Bool` | Обязательный | Включено в качестве пропорционального шрифта или нет. |
| `sep` | `Real` | Обязательный | Пространство, которое нужно оставить между буквами. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can use a "sprite strip" to create a new font asset, where each sub-image would be an individual symbol or letter.

`spr` — The sprite to add a font based on.

`first` — The index of the first available character.

`prop` — Set as proportional font or not.

`sep` — The space to leave between each letter.

</details>

**Особенности применения**

- Аргумент реквизита работает только в том случае, если данное спрайтное изображение было добавлено к проекту через IDE и не было создано во время работы. Для спрайтных изображений, добавленных во время работы, это будет означать по умолчанию false и приведет к монопространственному шрифту.
- Когда вы загружаете шрифт в GameMaker, вы должны помнить удалить его снова (с font_delete), когда в этом больше нет необходимости, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разобьет ее.
- Вы также можете установить расстояние между шрифтом пропорционально (true) или нет (false), где пропорциональный шрифт распределен на основе фактической ширины букв (так что буква "i" занимает меньше места, чем буква "w", например), в то время как несоразмерный шрифт будет растянут на основе ширины анимации рамы, как монопространственный шрифт.
- Функция возвращает идентификатор, который должен храниться в переменной, так как это потребуется во всех дальнейших кодах, которые относятся к этому шрифту.
- Следует также отметить, что на карте персонажей не может быть никаких пространств, так что, если вы, например, используете '.' и '0', но не '/', вам нужно либо включить '/', либо оставить пустую анимацию между двумя использованными символами.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-7039209fe47d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite.htm)

## font_add_sprite_ext

`font_add_sprite_ext(spr, string_map, prop, sep)` → `Asset.GMFont`

**Статус** — Pure=`false`.

С помощью функции можно использовать «приватную полосу изображения» для создания нового параметра шрифта, где каждая анимация будет отдельным символом или буквой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `spr` | `Asset.GMSprite` | Обязательный | Спрайте изображение для добавления шрифта на основе. |
| `string_map` | `String` | Обязательный | Структура, из которой производится порядок спрайтного изображения. |
| `prop` | `Bool` | Обязательный | Включено в качестве пропорционального шрифта или нет. |
| `sep` | `Real` | Обязательный | Пространство, которое нужно оставить между буквами. |

Подсказка имён компилятора — `font_add_sprite_ext(spr,mapstring,prop,sep)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can use a "sprite strip" to create a new font asset, where each sub-image would be an individual symbol or letter.

`spr` — The sprite to add a font based on.

`string_map` — String from which sprite sub-image order is taken.

`prop` — Set as proportional font or not.

`sep` — The space to leave between each letter.

</details>

**Особенности применения**

- Аргумент реквизита работает только в том случае, если данное спрайтное изображение было добавлено к проекту через IDE и не было создано во время работы. Для спрайтных изображений, добавленных во время работы, это будет означать по умолчанию false и приведет к монопространственному шрифту.
- Когда вы загружаете шрифт в GameMaker, вы должны помнить удалить его снова (с font_delete), когда в этом больше нет необходимости, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разобьет ее.
- Вы также можете установить расстояние между шрифтом пропорционально (true) или нет (false), где пропорциональный шрифт распределен на основе фактической ширины букв (так что буква "i" занимает меньше места, чем буква "w", например), в то время как несоразмерный шрифт будет растянут на основе ширины анимации рамы, как монопространственный шрифт.
- Функция возвращает идентификатор, который должен храниться в переменной, так как это необходимо во всех дальнейших кодах, которые относятся к этому шрифту.
- Следует отметить, что для работы функции привязки шрифта (например, draw_set_halign) тогда изображение шрифта должно иметь свое происхождение в верхнем левом углу.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-2b02cd237474) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_add_sprite_ext.htm)

## font_cache_glyph

`font_cache_glyph(font, glyph_index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет вам предварительно закачать глиф из шрифта. Если вы не закачаете персонажа, использующего эту функцию, он автоматически скрепляется перед тем, как его нарисовать впервые.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `font` | `Asset.GMFont` | Обязательный | Шрифт, чтобы спрятать персонажа или глифа от |
| `glyph_index` | `Real` | Обязательный | Индекс (или код символа) от глифа до кэша (см. ord()/string_ord_at()) |

Подсказка имён компилятора — `font_cache_glyph(font,glyphIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function lets you pre-cache a character glyph from a font. If you don't pre-cache a character using this function, it's automatically cached before it's drawn for the first time.

`font` — The font to cache a character or glyph from

`glyph_index` — The index (or character code) of the glyph to cache (see ord()/string_ord_at())

</details>

**Особенности применения**

- Эта функция возвращает struct с координатами x и y на странице шрифта, например {х: 208, y: 62}.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-898642f8ae0c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_cache_glyph.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_cache_glyph.htm)

## font_delete

`font_delete(ind)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить шрифт из игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта, который следует удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete a font asset from the game.

`ind` — The index of the font to delete.

</details>

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-c8fd7e8a04c5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_delete.htm)

## font_enable_effects

`font_enable_effects(ind, enable, [params])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно создать или отключить встроенный эффект для конкретного шрифта. Встроенный эффект будет иметь эффект только с помощью SDF шрифтов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта. |
| `enable` | `Bool` | Обязательный | Включает ли (true) или отключает (false) действие для указанного шрифта. |
| `params` | `Struct.FontEffectParams` | Необязательный | A struct, содержащий любые первоначальные значения параметров эффекта шрифта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable built-in effects rendering for the specified font. Built-in effects will only have an effect with SDF-enabled fonts.

`ind` — The index of the font.

`enable` — Whether to enable (true) or disable (false) effects rendering for the specified font.

`params` — A struct containing any initial values for the font's effect parameters.

</details>

**Особенности применения**

- ВАЖНЕЙШЕЕ значение SDF ограничивает, насколько эффект может распространяться от края глифа.
- Эти эффекты появляются, когда вы используете шрифт в режиме работы с draw_set_font или используете его в текстовой дорожке в последовательности.
- В качестве аргумента о целесообразности используется true/false для создания благоприятных/отражающих эффектов.
- Эта функция поддерживает следующие последствия:

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-fe0572dc5af8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_effects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_effects.htm)

## font_enable_sdf

`font_enable_sdf(ind, enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно использовать или отключить SDF для определённого шрифта. Это работает только на шрифтах, добавленных с помощью font_add().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта. |
| `enable` | `Bool` | Обязательный | Включает ли (true) или отключает (false) SDF для указанного шрифта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable SDF rendering for the specified font. This only works on fonts added using font_add().

`ind` — The index of the font.

`enable` — Whether to enable (true) or disable (false) SDF rendering for the specified font.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не может использоваться на HTML5, поскольку HTML5 не поддерживает добавление шрифтов свободного типа. Однако SDF все еще может использоваться на HTML5, позволяя ему использовать шрифт через IDE.
- После того как SDF будет включен для шрифта, вы можете применить к нему различные эффекты.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-1bd9197fd830) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_sdf.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_enable_sdf.htm)

## font_exists

`font_exists(ind)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, существует ли шрифт с указанным индексом или нет. Вы можете проверить индексы шрифта, как определено в Asset Browser, или шрифты, которые были добавлены с помощью функций font_add().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a font with the specified index exists or not. You can check font indices as defined from the Asset Browser, or fonts that have been added using functions like font_add().

`ind` — Index of the font to check.

</details>

**Особенности применения**

- Это установит активный шрифт рисунка на fnt_Main, если он существует.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-0ef7ee2430e1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_exists.htm)

## font_get_bold

`font_get_bold(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить любой шрифт, чтобы узнать, есть ли в нем смелый флаг или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check any font asset to see if it has the bold flag or not.

`ind` — Index of the font to check.

</details>

**Особенности применения**

- Это установит активный шрифт рисунка на fnt_Main, если он будет установлен как жирным в его свойствах шрифта.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-514d7a6bee9e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_bold.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_bold.htm)

## font_get_first

`font_get_first(ind)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

При определении шрифта в GameMaker вы можете определить диапазон персонажей для включения. Это потому, что сам шрифт фактически не включен в вашу игру (по юридическим причинам), но изображение шрифта включено на странице текстуры, и именно это будет использоваться в вашей игре (как и любой другой графический актив).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>



</details>

**Особенности применения**

- ПРИМЕЧАНИЕ В связи с изменениями в порядке обращения шрифтов, эта функция всегда возвращает 32, поскольку GameMaker вводит космический символ (32) в шрифт и не позволяет персонажей с кодами ниже 32. Новые функции для выполнения аналогичных задач будут добавлены в будущем обновлении.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-85ce3c9f26b4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_first.htm)

## font_get_fontname

`font_get_fontname(ind)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно получить фактическое имя системы выбранного шрифта. Эта функция возвращает строку, а не индекс, и имя будет зависеть от используемого шрифта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the actual system name of the selected font asset. This function returns a string and not an index, and the name returned will depend on the font being used.

`ind` — Index of the font to check.

</details>

**Особенности применения**

- Описываемое выше поведение применяется только к средствам шрифта, добавленным через СИЗ.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-7fa55b10e620) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_fontname.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_fontname.htm)

## font_get_info

`font_get_info(font)` → `Struct.FontInfo`

**Статус** — Pure=`true`.

Эта функция используется для извлечения информации для данного шрифта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `font` | `Asset.GMFont` | Обязательный | Тип, для которого следует извлекать информацию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve information for the given font.

`font` — The font for which information should be retrieved.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Жирные и курсивные переменные отражают только настройки пользователя для шрифта, поэтому они могут быть не точны для шрифтов, которые кажутся жирными или курсивными по умолчанию.
- ПРИМЕЧАНИЕ к HTML5: глифы struct будут пустыми для загруженных шрифтов файлов (например, *.ttf или *.otf), поскольку время запуска не будет иметь информации об этих глифах.
- ПРИМЕЧАНИЕ для шрифтов файлов, загружаемых в режиме работы, значения x и y для глифа могут быть -1, если они еще не были переведены, поскольку они не будут находиться на странице текстуры, используемой для клетки.
- Функция возвращает struct со следующими переменными:
- Если поставляемый шрифт не существует, функция возвратит undefined.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-938bcc04ee93) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_info.htm)

## font_get_italic

`font_get_italic(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить любой шрифт, чтобы узнать, есть ли у него курсив или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check any font asset to see if it has the italic flag or not.

`ind` — Index of the font to check.

</details>

**Особенности применения**

- Он установит активный шрифт рисования на fnt_Main, если он будет установлен курсивом в его свойствах шрифта.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-82bacfb8e75d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_italic.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_italic.htm)

## font_get_last

`font_get_last(ind)` → `Real`

**Статус** — Pure=`true`.

Функция служит для поиска последнего символа (как значение UTF-8), который использовался при добавлении в вашу игру параметра шрифта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to find the last character (as an UTF-8 value) that was used when your font asset was added to your game.

`ind` — Index of the font to check.

</details>

**Особенности применения**

- При определении шрифта в GameMaker вы можете определить диапазон символов для включения.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-a06edd3f7ba4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_last.htm)

## font_get_name

`font_get_name(ind)` → `String`

**Статус** — Pure=`true`.

Функция служит для получения имени (как строки), которое было дано шрифту, когда он был добавлен как актив к GameMaker Asset Browser.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the name (as a string) that was given to the font when it was added as an asset to the GameMaker Asset Browser.

`ind` — Index of the font to check.

</details>

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-b05e0adb4336) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_name.htm)

## font_get_sdf_enabled

`font_get_sdf_enabled(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно определить, включена ли SDF для указанного шрифта или отключена ли она

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can determine whether SDF rendering is enabled or disabled for the specified font

`ind` — The index of the font.

</details>

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-078817a6febd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_enabled.htm)

## font_get_sdf_spread

`font_get_sdf_spread(ind)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно задать запрос SDF для указанного шрифта

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can query the SDF spread value for the specified font

`ind` — The index of the font.

</details>

**Особенности применения**

- Если шрифта не существует, функция вернется -1.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-3d24b448aedc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_spread.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_sdf_spread.htm)

## font_get_size

`font_get_size(ind)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить размер любого параметра шрифта, который является значением, показываемым диалогом шрифта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Индекс шрифта для получения размера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the size of any font asset, which is the point value shown by the font asset dialogue.

`ind` — Index of the font to get the size of.

</details>

**Особенности применения**

- Это будет иметь размер шрифта, индексируемого переменной "font0", и хранить его в переменной "sz".

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-22e379343f7c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_size.htm)

## font_get_texture

`font_get_texture(font)` → `Pointer.Texture`

**Статус** — Pure=`true`.

Эта функция возвращает специальный указатель для страницы шрифта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `font` | `Asset.GMFont` | Обязательный | Указатель шрифта, который следует использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a special pointer for the font texture page.

`font` — The index of the font to use.

</details>

**Особенности применения**

- Затем это значение может использоваться в других производных функциях, особенно в целом при использовании примитивных функций, а также функций программы GPU.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-10384bc3051c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_texture.htm)

## font_get_uvs

`font_get_uvs(font)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает массив с координатами ультрафиолетового излучения для текстуры шрифта на странице текстуры, заполняя массив следующими значениями: [0] = налево [1] = на верхнем [2] = направо [3] = внизу

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `font` | `Asset.GMFont` | Обязательный | Указатель шрифта, который следует использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns an array with the UV coordinates for the font texture on the texture page, filling in the array with the following values: [0] = left [1] = top [2] = right [3] = bottom

`font` — The index of the font to use.

</details>

**Особенности применения**

- Затем это значение может использоваться в других производных функциях, особенно в целом при использовании примитивных функций, а также функций программы GPU.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-2d24a4f3a087) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_get_uvs.htm)

## font_replace_sprite

`font_replace_sprite(ind, spr, first, prop, sep)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно использовать «приватную полосу изображения» для замены ранее созданного шрифта sprite, где каждая анимация будет отдельным символом или буквой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта, который должен быть заменен (т.е. все ссылки на этот актив за пределами этой функции будут относиться к новому шрифту, а не к оригиналу). |
| `spr` | `Asset.GMSprite` | Обязательный | Спрайте изображение для добавления шрифта на основе. |
| `first` | `Real` | Обязательный | Индекс первого имеющегося символа. |
| `prop` | `Bool` | Обязательный | Следует ли удалять белое пространство вокруг каждой буквы (если false, созданный шрифт будет монопространен, в противном случае он будет как большинство обычных шрифтов). |
| `sep` | `Real` | Обязательный | Пространство между каждой буквой, 0 означает правую букву, просто касается левой. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can use a "sprite strip" to replace a previously created sprite font asset, where each sub-image would be an individual symbol or letter.

`ind` — The index of the font that shall be replaced (i.e. all references to this asset past this function will refer to the new font, not the original).

`spr` — The sprite to add a font based on.

`first` — The index of the first available character.

`prop` — Whether white space around each letter should be removed (if false, the created font will be monospaced, otherwise it'll be like most regular fonts).

`sep` — The space between each letter, 0 meaning the right of one letter just touches the left of the next one.

</details>

**Особенности применения**

- Вы также можете установить расстояние между шрифтом пропорционально (true) или нет (false), где пропорциональный шрифт распределен на основе фактической ширины букв (так что буква "i" занимает меньше места, чем буква "w", например), в то время как несоразмерный шрифт будет растянут на основе ширины анимации рамы, как монопространственный шрифт.
- Если функция не срабатывает, то она не срабатывает без замены данного шрифта sprite.
- Следует также отметить, что на карте персонажей не может быть никаких пространств, так что, если вы, например, используете '.' и '0', но не '/', вам нужно либо включить '/', либо оставить пустую анимацию между двумя использованными символами.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-6ae4d4f6e881) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite.htm)

## font_replace_sprite_ext

`font_replace_sprite_ext(font, spr, string_map, prop, sep)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция заменит шрифт изображения, который вы создали ранее с использованием функции font_add_sprite_ext(). Она использует «приватный полосу изображения», где каждая анимация является отдельным символом или буквой, и изображения отображаются на буквы, основанные на аргументе «string_map» функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `font` | `Asset.GMFont` | Обязательный | Текст, который нужно заменить. |
| `spr` | `Asset.GMSprite` | Обязательный | Спрайте изображение для добавления шрифта на основе. |
| `string_map` | `String` | Обязательный | Структура, из которой производится порядок спрайтного изображения. |
| `prop` | `Bool` | Обязательный | Включено в качестве пропорционального шрифта или нет. |
| `sep` | `Real` | Обязательный | Пространство, которое нужно оставить между буквами. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will replace a sprite font that you created previously using the function font_add_sprite_ext(). It uses a "sprite strip", where each sub-image is an individual symbol or letter, and the images are mapped to letters based on the argument "string_map" of the function.

`font` — The font to replace.

`spr` — The sprite to add a font based on.

`string_map` — String from which sprite sub-image order is taken.

`prop` — Set as proportional font or not.

`sep` — The space to leave between each letter.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция требует, чтобы вы ранее добавили шрифт изображения, используя font_add_sprite(), поскольку он заменит его и не может быть использован на шрифтах, которые включены в игровые ресурсы.
- Вы также можете установить расстояние между шрифтом пропорционально (true) или нет (false), где пропорциональный шрифт распределен на основе фактической ширины букв (так что буква "i" занимает меньше места, чем буква "w", например), в то время как несоразмерный шрифт будет растянут на основе ширины анимации рамы, как монопространственный шрифт.
- Если функция не срабатывает, то она не срабатывает без замены данного шрифта sprite.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-1129fb3bae6b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_replace_sprite_ext.htm)

## font_sdf_spread

`font_sdf_spread(ind, spread)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение SDF для указанного шрифта. Это работает только на шрифтах, добавленных с помощью font_add(), и его эффект виден только в том случае, если шрифт используется для воспроизведения SDF.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Указатель шрифта. |
| `spread` | `Real` | Обязательный | Значение SDF распределяется для указанного шрифта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the SDF spread value for the specified font. This only works on fonts added using font_add(), and its effect is only visible if the font is using SDF rendering.

`ind` — The index of the font.

`spread` — The SDF spread value to set for the specified font.

</details>

**Особенности применения**

- Распределенное значение - расстояние (в пикселях), которое подписанных расстояний простирается от края каждого глифа.
- Это также полезно для заказных программ GPU в вашем тексте, так как более широкое значение распределения позволит производить эффекты с большим радиусом (например, сияние).
- Это загрузит шрифт из встроенного файла TTF, позволит SDF для него и установит его значение распространения на 16 пикселей.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-f6f33d376618) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_sdf_spread.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_sdf_spread.htm)

## font_set_cache_size

`font_set_cache_size(ind, max)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет количество смешанных копий данного шрифта, которое может быть схвачено до того, как старые будут переписаны.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMFont` | Обязательный | Индекс шрифта для изменения размера кэша. |
| `max` | `Real` | Обязательный | Максимальное количество клетчатых копий шрифта, которое может храниться. |

Подсказка имён компилятора — `font_set_cache_size(font,max)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets how many blended copies of the given font can be cached before old ones are overwritten.

`ind` — The index of the font to change the cache size of.

`max` — The maximum number of cached copies of the font that can be stored.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ для шрифтов спрайта изображения вы должны использовать эквивалентную функцию для спрайтных изображений, sprite_set_cache_size().
- При смешивании и окраске изображений HTML5 не может выполнять их динамическо таким же образом, как можно выполнить функцию выполнения.
- Это установит шрифтовый кэш шрифта, индексированного в переменной "fnt_MainMenu" на 2 копии.

[Карточка темы](../Темы/Asset_Management-Fonts.md#p-10a2256b2025) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_set_cache_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Fonts/font_set_cache_size.htm)
