# Debugging

[Алфавитный указатель](../Функции.md)

## code_is_compiled

`code_is_compiled()` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если платформа будет компилироваться вне виртуальной машины, например для платформ YYC и JS.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the platform compiles outside of the virtual machine, such as for the YYC and JS platforms.

</details>

[Карточка темы](../Темы/Debugging.md#p-9835335e2044) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/code_is_compiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/code_is_compiled.htm)

## dbg_add_font_glyphs

`dbg_add_font_glyphs(filename, [size], [fontRange])` → `Undefined`

**Статус** — Pure=`false`.

Добавить шрифт TTF для отладки. К включённым файлам следует добавить шрифт, размер шрифта может быть указан пикселями, а диапазон шрифтов может быть выбран (глифы должны присутствовать в данном шрифте TTF): * -1 - По умолчанию латинский диапазон * 0 - греческий * 1 - корейский * 2 - японский * 3 - китайский полный * 4 - китайский Симплитированный общий * 5 - циклич * 6 - тайский * 7 - Вьетнамский

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | имя файла для использования |
| `size` | `Real` | Необязательный | размер шрифта в пикселях (по умолчанию 13) |
| `fontRange` | `Real` | Необязательный | Тип шрифта (по умолчанию -1 - латинский диапазон) |

Подсказка имён компилятора — `dbg_add_font_glyphs( filenameTTF,[size],[fontRange]... )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Adds a TTF font to be used in the debug rendering. The font should be added to the included files, the size of the font can be specified in pixels, and a font range can be selected (glyphs must be present in the given TTF font): * -1 - Default Latin range * 0 - Greek * 1 - Korean * 2 - Japanese * 3 - Chinese Full * 4 - Chinese Simplified Common * 5 - Cyrillic * 6 - Thai * 7 - Vietnamese

`filename` — filename of a TTF file to use

`size` — size of the font in pixels(default is 13)

`fontRange` — fontRange type (default is -1 - Latin range)

</details>

**Особенности применения**

- ВАЖНЕЙШИЕ Глифы, которые вы хотите добавить, должны быть представлены в данном шрифте TTF.
- Для указания диапазона могут использоваться следующие значения:

[Карточка темы](../Темы/Debugging.md#p-a5a7e07832d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_add_font_glyphs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_add_font_glyphs.htm)

## dbg_button

`dbg_button(label, dbgref, [width], [height])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает кнопку в текущем отладочном разделе, при нажатии кнопки будет назван данный метод; она не делится на две колонки, а показана в одной колонке. ПРИМЕЧАНИЕ: если ни один из разделов не объявлен "разблокированным", то будет создан раздел "Раздел".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `label` | `String` | Обязательный | Наклейку для использования. |
| `dbgref` | `Id.DbgRef,Id.Script,Function` | Обязательный | ссылка на функцию вызова |
| `width` | `Real` | Необязательный | ширина кнопки в пикселях. |
| `height` | `Real` | Необязательный | высота кнопки в пикселях. |

Подсказка имён компилятора — `dbg_button(label,dbgRef,[width],[height]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a button within the current debug section, the given method will be called when the button is pressed; it is not split into 2 columns but shown in a single column. NOTE: if no section is declared a "Default" section will be created.

`label` — label to use.

`dbgref` — reference to the function to call

`width` — width of button in pixels.

`height` — height of button in pixels.

</details>

**Особенности применения**

- Этот орган управления занимает одну колонку и может быть показан на той же линии с помощью другого органа управления с одной колонкой с использованием dbg_same_line.
- Приведенный выше пример кода показывает различные способы добавления пуговых устройств управления, которые выполняют функции накладок на отладку.
- Во-первых, функция скрипта определяется в активе сценария, а также методом в Create событии объекта.

[Карточка темы](../Темы/Debugging.md#p-5c5ca6ab66bc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_button.htm)

## dbg_checkbox

`dbg_checkbox(dbgref, [label])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает пункт проверки в текущем отладочном сечении, переменной будет булевое значение true или false. ПРИМЕЧАНИЕ: если ни один из разделов не будет объявлен "дефактом", то будет создан раздел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `label` | `String` | Необязательный | Наклейку для использования. |

Подсказка имён компилятора — `dbg_checkbox(dbgRefOrArrayOfDbgRef,[label],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a check box entry within the current debug section, variable will be a boolean value true or false. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`label` — label to use.

</details>

**Особенности применения**

- Этот отладочный контроль тянет две колонки.
- В чековом ящике используется ссылка на булевую переменную.

[Карточка темы](../Темы/Debugging.md#p-c573af297bfa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_checkbox.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_checkbox.htm)

## dbg_color

`dbg_color(dbgref, [label])` → `Pointer.DbgControl`

**Статус** — американское написание, Pure=`false`.

Создаёт цветную запись в текущем отладочном участке, переменная будет цветной величиной RGB, без альфа. ПРИМЕЧАНИЕ: если ни один участок не объявлен "дефактом", будет создан участок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `label` | `String` | Необязательный | Наклейку для использования. |

Подсказка имён компилятора — `dbg_color(dbgRefOrArrayOfDbgRef,[label],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a color entry within the current debug section, variable will be a color RGB value, no alpha. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`label` — label to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значение представляет собой значение цвета RGB без альфа-компонента.
- Этот отладочный контроль тянет две колонки.
- Контроль принимает значение цветовой переменной и показывает компонент R, G и B:
- Вы можете изменить значение R, G и B, дважды задав значение и введя новое значение.
- Вы можете пройти массив в качестве первого аргумента, и в этом случае функция создаст новый цветной контроль для каждого ссылка в массиве.

[Карточка темы](../Темы/Debugging.md#p-e198c3214b83) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_colour.htm)

## dbg_colour

`dbg_colour(dbgref, [label])` → `Pointer.DbgControl`

**Статус** — британское написание, Pure=`false`.

Создаёт цветную запись в текущем отладочном участке, переменная будет представлять собой цветовое значение RGB, без альфа. ПРИМЕЧАНИЕ: если ни один участок не объявлен "дефактом", то будет создан участок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `label` | `String` | Необязательный | Наклейку для использования. |

Подсказка имён компилятора — `dbg_colour(dbgRefOrArrayOfDbgRef,[label],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a colour entry within the current debug section, variable will be a colour RGB value, no alpha. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`label` — label to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значение представляет собой значение цвета RGB без альфа-компонента.
- Этот отладочный контроль тянет две колонки.
- Контроль принимает значение цветовой переменной и показывает компонент R, G и B:
- Вы можете изменить значение R, G и B, дважды задав значение и введя новое значение.
- Вы можете пройти массив в качестве первого аргумента, и в этом случае функция создаст новый цветной контроль для каждого ссылка в массиве.

[Карточка темы](../Темы/Debugging.md#p-e198c3214b83) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_colour.htm)

## dbg_control_delete

`dbg_control_delete(section)` → `Bool`

**Статус** — Pure=`false`.

Удаление управления dbg_* (скользящее устройство, кнопка, чековый ящик и т.д.), которое было создано ранее. Возвращает true, если управление удалено, false иначе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `Pointer.DbgControl` | Обязательный | идентификатор органа управления |

Подсказка имён компилятора — `dbg_control_delete(controlPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Delete a dbg_* control (slider, button, checkbox etc.) that has previously been created. Returns true if control is deleted, false otherwise.

`section` — handle to the control

</details>

**Особенности применения**

- Этот код создает отладочный обзор, раздел и скользящий.

[Карточка темы](../Темы/Debugging.md#p-12d8873f3e84) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_control_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_control_delete.htm)

## dbg_control_exists

`dbg_control_exists(section)` → `Bool`

**Статус** — Pure=`false`.

Проверяет, существует ли управление dbg_* (слайдер, кнопка, чековый ящик и т.д.). Возвращает true при наличии управления, false в противном случае.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `Pointer.DbgControl` | Обязательный | идентификатор органа управления |

Подсказка имён компилятора — `dbg_control_exists(controlPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Checks if a dbg_* control (slider, button, checkbox etc.) exists. Returns true if control exists, false otherwise.

`section` — handle to the control

</details>

**Особенности применения**

- Этот код создает отладочный обзор, раздел и скользящий.

[Карточка темы](../Темы/Debugging.md#p-c5491cffa585) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_control_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_control_exists.htm)

## dbg_drop_down

`dbg_drop_down(dbgref, specifierOrArrayOfValues, [labelOrArrayOfLabels], [label])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Либо использует набор значений (с факультативным набором знаков для этих названий), либо значения и названия объявляются как запятая, делимая струна, где можно указать все значения после символа толстой кишки, так что "Zero, One:10, Two:20" создаст 3 сбрасывания, которые будут устанавливать переменную к значению 0, 10 или 20 в зависимости от выбранного значения. ПРИМЕЧАНИЕ: если раздел не будет объявлен "дефакционным" разделом, то будет создан.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `specifierOrArrayOfValues` | `String|Array[String]` | Обязательный | :: сбрасывание данных или набор значений |
| `labelOrArrayOfLabels` | `String|Array[String]` | Необязательный | метка для использования или набор знаков (предыдущий аргумент должен быть массивом) |
| `label` | `String` | Необязательный | Наклейку для использования. |

Подсказка имён компилятора — `dbg_drop_down(dbgRefOrArrayOfDbgRef,specifierOrArrayValues,[labelOrArrayLabels],[label]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a drop down for a value within the current debug section, Either use an array of values (with an optional array of labels for those names) OR the values and names are declared as a comma delimited string - where integer values can be specified after a colon symbol so "Zero,One:10,Two:20" will create a 3 entry drop down that will set the variable to the value 0, 10 or 20 depending on which is selected. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`specifierOrArrayOfValues` — dropdown specifier or array of values

`labelOrArrayOfLabels` — label to use or array of Labels (previous argument needs to be an array)

`label` — label to use.

</details>

**Особенности применения**

- Этот отладочный контроль тянет две колонки.
- Значения и названия для падения указаны как ограничённая запятая, где целые значения могут быть факультативно указаны после символа толстой кишки.
- Вы также можете пройти массив в качестве первого аргумента, и функция создаст падение для каждого ссылка в массиве.
- Обратите внимание, что можно использовать мышиное колесо для прокрутки более длинного списка значений.

[Карточка темы](../Темы/Debugging.md#p-a49fea2b9f9b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_drop_down.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_drop_down.htm)

## dbg_get_gamepad_input

`dbg_get_gamepad_input()` → `Real`

**Статус** — Pure=`true`.

Получение статуса ввода контроллера игры в отладке наложение на возврат -1 указывает, что контроллер игры отключен, возврат 'все' (-3) означает, что вход контроллера игры разрешен для всех контроллеров игры или любое другое число указывает, что для отладки используется специальный контроллер игры

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Gets the status of gamepad input in the debug overlay a return of -1 indicates gamepad is disabled a return of `all` (-3) indicates gamepad input is enabled for all gamepads or any other number indicates that a specific gamepad is being used for debug overlay input

</details>

**Особенности применения**

- Функция возвращает -1 для указания ввода контроллера игры отключена, константа все (-3) для указания ввода контроллера игры включена для всех контроллеров игры, или число &gt;= 0 для указания того, что конкретный контроллер игры используется для наложения отладки.
- Ввод в игровой контроллер может быть спланирован с использованием факультативных параметров, которые вы переходите на show_debug_overlay.

[Карточка темы](../Темы/Debugging.md#p-1fe95f82308f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_get_gamepad_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_get_gamepad_input.htm)

## dbg_same_line

`dbg_same_line()` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Постановляет установить следующий отладочный орган управления на ту же линию, что и текущий отладочный механизм (если они являются едиными контрольными колонками)

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Causes the next debug control to be placed on the same line as the current debug control (if they are single column controls)

</details>

[Карточка темы](../Темы/Debugging.md#p-0f45e1f90c99) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_same_line.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_same_line.htm)

## dbg_section

`dbg_section(name, [open])` → `Pointer.Section`

**Статус** — Pure=`false`.

Объявите новый раздел отладки, который будет добавлен к текущему отладочному виду, которое является активным. ПРИМЕЧАНИЕ: если отладочный вид не активирован, то для вас будет создан вид "Default".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | название отладочного участка |
| `open` | `Bool` | Необязательный | true если раздел открыт при создании, false при закрытии, по умолчанию до true |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Declare a new debug section this will be added to the current debug view that is active. NOTE: if no debug view is active then a "Default" view is created for you.

`name` — name of the debug section

`open` — true if section is open when created, false if closed, defaults to true

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если вид отладки не активирован, то этот раздел добавляется к новому виду отладки под названием "Default".
- Активный раздел может быть впоследствии изменен с использованием dbg_set_section.

[Карточка темы](../Темы/Debugging.md#p-a7078a259e9a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_section.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_section.htm)

## dbg_section_delete

`dbg_section_delete(section)` → `Bool`

**Статус** — Pure=`false`.

Исключить dbg_section, который был создан ранее. Возвращает true, если раздел исключен, false в противном случае.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `Pointer.Section` | Обязательный | идентификатор раздела |

Подсказка имён компилятора — `dbg_section_delete(sectionPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Delete a dbg_section that has previously been created. Returns true if section is deleted, false otherwise.

`section` — handle to the section

</details>

**Особенности применения**

- В "Space Key Pressed" раздел отладки удаляется с помощью dbg_section_delete.

[Карточка темы](../Темы/Debugging.md#p-0bcae294e054) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_section_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_section_delete.htm)

## dbg_section_exists

`dbg_section_exists(section)` → `Bool`

**Статус** — Pure=`false`.

Проверь, существует ли до сих пор dbg_section

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `Pointer.Section` | Обязательный | идентификатор раздела |

Подсказка имён компилятора — `dbg_section_exists(sectionPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Check to see if a dbg_section still exists

`section` — handle to the section

</details>

[Карточка темы](../Темы/Debugging.md#p-8347e02baa43) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_section_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_section_exists.htm)

## dbg_set_section

`dbg_set_section(section)` → `Bool`

**Статус** — Pure=`false`.

Устанавливает нынешний активный раздел таким образом, чтобы он был выделен, и в этот раздел будут добавлены любые новые механизмы контроля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `section` | `Pointer.Section` | Обязательный | идентификатор раздела |

Подсказка имён компилятора — `dbg_set_section(sectionPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets the current active section to be the one given, any new controls will be added to this section.

`section` — handle to the section

</details>

**Особенности применения**

- Это создает две секции и добавляет ползунок в раздел 2.

[Карточка темы](../Темы/Debugging.md#p-7f7ee3e01940) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_set_section.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_set_section.htm)

## dbg_set_view

`dbg_set_view(view)` → `Bool`

**Статус** — Pure=`false`.

Устанавливает, что в настоящее время активно рассматривается данный вопрос, и добавляется любая новая система контроля, а также активный раздел, соответствующий этой точке зрения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `view` | `Pointer.View` | Обязательный | идентификатор просмотра |

Подсказка имён компилятора — `dbg_set_view(viewPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets the current active view to be the one given, any new controls will be added to this view and the active section within that view.

`view` — handle to the view

</details>

**Особенности применения**

- Это создает два вида и добавляет скользящий в вид 2.

[Карточка темы](../Темы/Debugging.md#p-6a5cd421b561) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_set_view.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_set_view.htm)

## dbg_slider

`dbg_slider(dbgref, [minimum], [maximum], [label], [step])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает скользящий механизм для реального значения в рамках текущего отладочного участка, и можно указать минимальные и максимальные значения. ПРИМЕЧАНИЕ: если ни один из разделов не объявлен "дефакцией", то будет создан участок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `minimum` | `Real` | Необязательный | минимальное значение |
| `maximum` | `Real` | Необязательный | максимальное значение |
| `label` | `String` | Необязательный | Наклейку для использования. |
| `step` | `Real` | Необязательный | Значение ступенек (число &lt;=0 указывает, что ступень отсутствует). |

Подсказка имён компилятора — `dbg_slider(dbgRefOrArrayOfDbgRef,[minimum],[maximum],[label],[step]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a slider for a real value within the current debug section, minimum and maximum values can be specified. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`minimum` — minimum value

`maximum` — maximum value

`label` — label to use.

`step` — step value (numbers &lt;=0 indicate no step).

</details>

**Особенности применения**

- Этот отладочный контроль тянет две колонки.
- Вы также можете пройти массив в качестве первого аргумента, и функция создаст скользящий механизм для каждого ссылка в массиве.
- Нажатие CTRL+click на ползунок позволит ввести число напрямую.

[Карточка темы](../Темы/Debugging.md#p-a4f8023a09ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_slider.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_slider.htm)

## dbg_slider_int

`dbg_slider_int(dbgref, [minimum], [maximum], [label], [step])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает скользящий механизм для целого значения в рамках текущего отладочного участка, и можно указать минимальные и максимальные значения. ПРИМЕЧАНИЕ: если ни один из разделов не объявлен "дефакцией", то будет создан участок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `minimum` | `Real` | Необязательный | минимальное значение |
| `maximum` | `Real` | Необязательный | максимальное значение |
| `label` | `String` | Необязательный | Наклейку для использования. |
| `step` | `Real` | Необязательный | Значение ступенек (число &lt;=0 указывает, что ступень отсутствует). |

Подсказка имён компилятора — `dbg_slider_int(dbgRefOrArrayOfDbgRef,[minimum],[maximum],[label],[step]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a slider for an integer value within the current debug section, minimum and maximum values can be specified. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`minimum` — minimum value

`maximum` — maximum value

`label` — label to use.

`step` — step value (numbers &lt;=0 indicate no step).

</details>

**Особенности применения**

- Этот отладочный контроль тянет две колонки.
- Перенос скользящей переменной "переводится" на нулевую величину (т.е.
- Вы также можете пройти массив в качестве первого аргумента, и функция создаст скользящий механизм для каждого ссылка в массиве.
- Нажатие CTRL+click на ползунок позволит ввести число напрямую.

[Карточка темы](../Темы/Debugging.md#p-648712b2a8e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_slider_int.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_slider_int.htm)

## dbg_sprite

`dbg_sprite(dbgrefSprite, dbgrefSpriteIndex, [label], [width], [height])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает обзор изображения спрайта с указанным индексом в текущем отладочном разделе. ПРИМЕЧАНИЕ: если не будет объявлено, то будет создан участок "Default".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgrefSprite` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | Ссылка на переменную для индекса спрайта или набора ссылок на переменные |
| `dbgrefSpriteIndex` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | ссылка на переменную для индекса изображения или набора ссылок на переменные |
| `label` | `String` | Необязательный | Наклейку для использования. |
| `width` | `Real` | Необязательный | Ширина для рисования изображения спрайта, если высота не указана, поддерживает правильное соотношение для изображения спрайта, по умолчанию - ширина изображения спрайта. |
| `height` | `Real` | Необязательный | высотой рисовать изображение спрайта, по умолчанию - это высота изображения спрайта (или использует указанную ширину для поддержания правильного соотношения ширины и высоты) |

Подсказка имён компилятора — `dbg_sprite(dbgRefSpriteOrArrayOfDbgRef,dbgRefSpriteIndexOrArrayOfDbgRef,[label],[width],[height]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a sprite view of the specified sprite with the specified index within the current debug section. NOTE: if no section is declared a "Default" section will be created.

`dbgrefSprite` — reference to the variable for the sprite index or array of references to variables

`dbgrefSpriteIndex` — reference to the variable for the image index or array of references to variables

`label` — label to use.

`width` — width to draw the sprite at, if no height given then maintains the correct ratio for the sprite, default is width of the sprite

`height` — height draw the sprite at, default is height of the sprite (or uses a given width to maintain correct ratio of width to height)

</details>

**Особенности применения**

- Этот отладочный контроль тянет две колонки.
- Ссылка, созданная с использованием ref_create, передается как для спрайта изображения, так и для индекса изображения.
- Вы можете пройти массивы для первого и второго аргументов, и функция создаст обзор изображения для каждой ссылки спрайта в первом массиве с использованием соответствующего индекса изображения из второго массива.

[Карточка темы](../Темы/Debugging.md#p-206256fe809a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_sprite.htm)

## dbg_sprite_button

`dbg_sprite_button(dbgref, dbgrefSprite, dbgrefSpriteIndex, [width], [height], [xoffset], [yoffset], [widthSprite], [heightSprite])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создать кнопку в текущем отладочном разделе, при нажатии кнопки вызовется указанный метод; Он не разделен на две колонки, а показан в одной колонке. Изображение спрайта указывается при помощи указанной ссылки, ширины и высоты кнопки, указанной в пикселях (если не указано, используются вертикали и высота изображения спрайта). Кусочки спрайта могут отображаться путем указания х и y смещения вместе с шириной и высотой (если не указано, то используется весь спрайт). ПРИМЕЧАНИЕ: Если ни один из разделов не объявляется &amp;quot; неисправным &amp;quot; , то будет создан раздел &amp;quot; Дефект &amp;quot; .

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef,Id.Script,Function` | Обязательный | ссылка на функцию вызова |
| `dbgrefSprite` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | Ссылка на переменную для индекса спрайта или набора ссылок на переменные |
| `dbgrefSpriteIndex` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | ссылка на переменную для индекса изображения или набора ссылок на переменные |
| `width` | `Real` | Необязательный | ширина кнопки в пикселях. |
| `height` | `Real` | Необязательный | высота кнопки в пикселях. |
| `xoffset` | `Real` | Необязательный | xoffetted in the sprite изображения в пикселях. |
| `yoffset` | `Real` | Необязательный | Вставьте в спрайт в пикселях. |
| `widthSprite` | `Real` | Необязательный | Ширина изображения спрайта в пикселях. |
| `heightSprite` | `Real` | Необязательный | высота изображения спрайта в пикселях. |

Подсказка имён компилятора — `dbg_sprite_button(dbgRef,dbgRefSprite,dbgRefSpriteIndex,[width],[height],[xoffset],[yoffset],[widthSprite],[heightSprite]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a button within the current debug section, the given method will be called when the button is pressed; it is not split into 2 columns but shown in a single column. The sprite is specified with the given reference, the width and height of the button specified in pixels (width and height of the sprite is used if not specified). Bits of the sprite can be displayed by specifying the x and y offset along with width and height (if none given then the whole sprite is used). NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the function to call

`dbgrefSprite` — reference to the variable for the sprite index or array of references to variables

`dbgrefSpriteIndex` — reference to the variable for the image index or array of references to variables

`width` — width of button in pixels.

`height` — height of button in pixels.

`xoffset` — xoffset into the sprite in pixels.

`yoffset` — yoffset into the sprite in pixels.

`widthSprite` — width of the sprite in pixels.

`heightSprite` — height of the sprite in pixels.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Этот орган управления не разделен на две колонки, а указан в одной колонке.
- Во-первых, текущие объекты sprite_index и image_index относятся к переменным объектов спрайтировать изображение и изображение.

[Карточка темы](../Темы/Debugging.md#p-7c03f5d4d55e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_sprite_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_sprite_button.htm)

## dbg_text

`dbg_text(dbgref)` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает текстовую запись (из переменной) в текущем отладочном разделе, этот текст может быть многолинейным и не разбит на две колонки, а показан в одной колонке. ПРИМЕЧАНИЕ: если ни один из разделов не будет объявлен "дефактом", то будет создан раздел "Дефак".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef],String` | Обязательный | - ссылка на переменную для изменения или набора ссылок на переменные или строки для показа |

Подсказка имён компилятора — `dbg_text(dbgRefOrArrayOfDbgRefOrString)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a text entry (from a variable) within the current debug section, this text can be multiline and is not split into 2 columns but shown in a single column. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables, or a string to show

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Контроль, позволяющий изменять текст, см. в пункте dbg_text_input.
- Этот орган управления занимает одну колонку и может быть показан на той же линии с помощью другого органа управления с одной колонкой с использованием dbg_same_line.
- Как Стринг, так и ссылка на переменную, содержащую строку, могут быть переданы функции.
- Вы также можете пройти массив, содержащий предметы любого типа.

[Карточка темы](../Темы/Debugging.md#p-23ad27ee5f60) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_text.htm)

## dbg_text_input

`dbg_text_input(dbgref, [label], [type])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создать текстовую запись в текущем отладочном разделе. ПРИМЕЧАНИЕ: Если не будет объявлено, то будет создан раздел "Закрытие".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `label` | `String` | Необязательный | Наклейку для использования. |
| `type` | `String` | Необязательный | тип для хранения значения как, по умолчанию является струной, использовать "s" или "t" для строки, использовать "i" или "d" для целого числа, использовать "f", "r" или "g" для реального |

Подсказка имён компилятора — `dbg_text_input(dbgRefOrArrayOfDbgRef,[label],[type]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a text input entry within the current debug section. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`label` — label to use.

`type` — type to store value as, default is string, use "s" or "t" for string, use "i" or "d" for integer, use "f", "r" or "g" for real

</details>

**Особенности применения**

- ВРЕМЕННО, если в переменной хранится значение другого типа, чем тот, которое вы предоставляете для этой функции, любое изменение, которое вы делаете в тексте, изменит тип указанной переменной.
- Этот отладочный контроль тянет две колонки.
- ПРИМЕЧАНИЕ на Андроид: Редактирование текстового поля позволит поднять клавиатуру на экране.
- По умолчанию, текст изменяет переменную, на которую сделана ссылка как на строку переменной.
- В текстовом поле также признаются гексадекимальные и двоичные значения как для целых, так и для реальных чисел, т.е. 0xcafebabe или 0b10101.
- Вы также можете пройти массив в первом аргументе, и в этом случае функция создаст текстовое поле для каждого ссылка в массиве.

[Карточка темы](../Темы/Debugging.md#p-554710a892b3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_text_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_text_input.htm)

## dbg_text_separator

`dbg_text_separator(dbgref, [align])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создает тексторазделитель (из переменной) в текущем отладочном разделе, этот текст может быть многолинейным и не разбит на две колонки, но показан в одной колонке. ПРИМЕЧАНИЕ: если ни один раздел не будет объявлен "дефактом", то будет создан раздел "Дефак".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef],String` | Обязательный | Ссылка на переменную для изменения или набора ссылок на переменные или строки для показа |
| `align` | `Real` | Необязательный | :: согласование текстового сепаратора (0 = левая, 1 = центр, 2 = правая) по умолчанию слева |

Подсказка имён компилятора — `dbg_text_separator(dbgRefOrArrayOfDbgRefOrString,[align])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a text separator entry (from a variable) within the current debug section, this text can be multiline and is not split into 2 columns but shown in a single column. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables or a string to show

`align` — alignment of the text separator (0=left, 1=centre, 2=right) defaults to left alignment

</details>

**Особенности применения**

- Этот орган управления занимает одну колонку и не может быть показан на той же линии с другой системой управления, имеющей одну коллекцию.
- Текст может быть мультилинейным и отбирается либо из строки, либо из ссылки на переменную, которая содержит значение, которое может быть преобразовано в строку.
- Текст левопривязан по умолчанию, хотя факультативный параметр позволяет вам изменить это.

[Карточка темы](../Темы/Debugging.md#p-8b583daf809d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_text_separator.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_text_separator.htm)

## dbg_view

`dbg_view(name, visible, [x], [y], [width], [height])` → `Pointer.View`

**Статус** — Pure=`false`.

Объявите новый вид отладки, который можно получить с накладной отладки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | название отладочного вида |
| `visible` | `Bool` | Обязательный | true, если вид виден, false, в противном случае |
| `x` | `Real` | Необязательный | x положение для размещения окна обзора, -1 означает положение где угодно |
| `y` | `Real` | Необязательный | Положение у для размещения окна обзора, -1 означает положение где угодно |
| `width` | `Real` | Необязательный | ширина окна, по умолчанию 500 |
| `height` | `Real` | Необязательный | высота окна, по умолчанию 400 |

Подсказка имён компилятора — `dbg_view(name,visible,[x],[y],[width],[height],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Declare a new debug view that can be accessed from the debug overlay.

`name` — name of the debug view

`visible` — true if view is visible, false otherwise

`x` — x position to place the view window, -1 means position anywhere

`y` — y position to place the view window, -1 means position anywhere

`width` — width of the view window, default is 500

`height` — height of the view window, default is 400

</details>

**Особенности применения**

- Вид отладки — это заказное окно в этой накладке, которое содержит секции, к которым можно добавить управление.
- Ссылки на переменные можно создать с использованием ref_create.

[Карточка темы](../Темы/Debugging.md#p-4c1c7b5586e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_view.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_view.htm)

## dbg_view_delete

`dbg_view_delete(view)` → `Bool`

**Статус** — Pure=`false`.

Исключить dbg_view, который был создан ранее. Возвращает true, если раздел исключен, false в противном случае.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `view` | `Pointer.View` | Обязательный | идентификатор просмотра |

Подсказка имён компилятора — `dbg_view_delete(viewPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Delete a dbg_view that has been previously been created. Returns true if section is deleted, false otherwise.

`view` — handle to the view

</details>

**Особенности применения**

- В событии Space Key Pressed вид отладки удаляется с помощью dbg_view_delete.

[Карточка темы](../Темы/Debugging.md#p-57cf8e9b479b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_view_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_view_delete.htm)

## dbg_view_exists

`dbg_view_exists(view)` → `Bool`

**Статус** — Pure=`false`.

Проверь, существует ли еще dbg_view.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `view` | `Pointer.View` | Обязательный | идентификатор просмотра |

Подсказка имён компилятора — `dbg_view_exists(viewPTR)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Check to see if a dbg_view still exists.

`view` — handle to the view

</details>

[Карточка темы](../Темы/Debugging.md#p-6f636aeb2592) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_view_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_view_exists.htm)

## dbg_watch

`dbg_watch(dbgref, [label])` → `Pointer.DbgControl`

**Статус** — Pure=`false`.

Создаёт часы для любого значения в текущем отладочном разделе, каждое значение преобразуется в строку и отображается. ПРИМЕЧАНИЕ: если ни один из разделов не объявлен "дефакцией", будет создан раздел.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dbgref` | `Id.DbgRef|Array[Id.DbgRef]` | Обязательный | - ссылка на переменную на изменение или набор ссылок на переменные |
| `label` | `String` | Необязательный | Наклейку для использования. |

Подсказка имён компилятора — `dbg_watch(dbgRefOrArrayOfDbgRef,[label],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a watch for any value within the current debug section, each value is converted to a string and displayed. NOTE: if no section is declared a "Default" section will be created.

`dbgref` — reference to the variable to change or array of references to variables

`label` — label to use.

</details>

**Особенности применения**

- Этот отладочный контроль тянет две колонки.
- Вы также можете пройти массив в качестве первого аргумента, и функция создаст часы для каждого ссылка в массиве.
- Это просто используется для мониторинга значения переменной и не может быть использовано для изменения ее.
- Каждое значение преобразуется в Стринг и отображается.

[Карточка темы](../Темы/Debugging.md#p-55247dd8cd2b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/dbg_watch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/dbg_watch.htm)

## debug_event

`debug_event(string, [param])` → `Struct`

**Статус** — Pure=`false`.

Эта функция генерирует конкретное отладочное событие, которое будет показываться в графическом виде отладчика при запуске игры в режиме Debug. Если вы требуете, чтобы сообщения отображались не в режиме отладки, то вы должны использовать show_debug_message(). Следует отметить, что для выполнения функции также потребуются две зарезервированные строки, чтобы помочь отладке при помощи внешних приложений, таких как Visual Studio.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Заказная строка отладки событий. |
| `param` | `Any` | Необязательный | Дополнительный параметр конфигурации. |

Подсказка имён компилятора — `debug_event(str,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function generates a custom debug event that will be shown in the Graph View of the debugger when a game is being run in Debug Mode. If you require messages to be displayed when not in debug mode, then you should be using show_debug_message(). It is worth noting that the function will also take two reserved strings to help perform debugging using external applications like Visual Studio.

`string` — The custom debug event string to use.

`param` — Extra configuration parameter.

</details>

**Особенности применения**

- Для выполнения функции потребуется пять зарезервированных струн, чтобы помочь отладке с помощью внешних приложений, таких как Visual Studio.

[Карточка темы](../Темы/Debugging.md#p-943b321e0575) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_event.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_event.htm)

## debug_get_callstack

`debug_get_callstack([maxdepth])` → `Array[String]`

**Статус** — Pure=`true`.

Эта функция генерирует множество строк как «звонок», где нынешний сценарий указан первым, а затем все остальные сценарии, которые были запущены для выполнения текущего сценария.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `maxdepth` | `Real` | Необязательный | Максимальная глубина кабельного устройства |

Подсказка имён компилятора — `debug_get_callstack([maxdepth],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function generates an array of strings as the "callstack" where the current script is listed first, and then all the other scripts that were run in order for the current script to be executed.

`maxdepth` — The maximum depth of the callstack

</details>

**Особенности применения**

- Точный формат строк будет варьироваться в зависимости от выбранной платформы, но в основном будет иметь скрипт/название, затем толщину : и число строк, аналогичное этому:
- Функция позволяет передавать факультативный аргумент, который представляет собой максимальную глубину обратного звонка.
- Обратите внимание, что возвратный массив всегда будет содержать 0 в своем последнем положении после перечисления скриптов кабельных закладок.

[Карточка темы](../Темы/Debugging.md#p-ddfa05cbfda8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_get_callstack.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_get_callstack.htm)

## debug_input_playback

`debug_input_playback(filename)` → `Undefined`

**Статус** — Pure=`false`.

Воспроизвел ранее зарегистрированный вход.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Путь к файлу, содержащему ранее зарегистрированный ввод |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Plays back a previously recorded input.

`filename` — The path to the file containing a previously recorded input

</details>

**Особенности применения**

- Эта функция предназначена только для отладки и не должна использоваться в последней игре.
- Файл может содержать различные типы входных данных в зависимости от выбранных типов, когда ввод был зарегистрирован с использованием debug_input_record.
- Регулярный ввод заблокирован, а записанный вход проигрывается обратно.
- После завершения воспроизведения события в системе Async на карте async_load будут приведены в действие следующие свойства:

[Карточка темы](../Темы/Debugging.md#p-d5ec88b15af5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_input_playback.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_input_playback.htm)

## debug_input_record

`debug_input_record(filter)` → `Undefined`

**Статус** — Pure=`false`.

Начинает запись ввода в зависимости от имеющихся фильтрных флагов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter` | `Constant.DebugInputFilter` | Обязательный | Вводная маска бита может представлять собой комбинацию постоянных `debug_input_filter_'. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Starts recording the input depending on the provided filter flags.

`filter` — The input filter bit mask to use. This can be a combination of `debug_input_filter_` constants.

</details>

**Особенности применения**

- Эта функция предназначена только для отладки и не должна использоваться в последней игре.
- Типы входных данных, которые вы хотите включить, указаны как битмаск, который может быть комбинацией следующих констант:
- Если вы хотите записать, например, ввод клавиатуры и мыши, то значение будет debug_input_filter_keyboard Δdebug_input_filter_mouse.

[Карточка темы](../Темы/Debugging.md#p-533f3cc4cd2a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_input_record.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_input_record.htm)

## debug_input_save

`debug_input_save(filename)` → `Undefined`

**Статус** — Pure=`false`.

Сохранить записанные данные. Это остановит текущую запись.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `String` | Обязательный | Путь к месту, где зарегистрированные данные должны быть сохранены. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Saves the input currently being recorded. This will stop the current recording.

`filename` — The path to where the recorded input should be saved to.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы вызовете эту функцию, например, в ключевые события для прессы, это событие будет также записываться (поскольку ключевая пресса уже была создана во время вызова этой функции).
- Эта функция предназначена только для отладки и не должна использоваться в последней игре.
- Регистрация входных данных должна была начаться ранее с вызова на пункт debug_input_record.

[Карточка темы](../Темы/Debugging.md#p-848542abf44f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/debug_input_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/debug_input_save.htm)

## exception_unhandled_handler

`exception_unhandled_handler(user_handler)` → `Function`

**Статус** — Pure=`false`.

Эта функция рабочего времени может быть использована для "приёма" сообщения ошибки по умолчанию GameMaker, когда происходит исключение. Вы предлагаете метод или функцию, которые называются, когда происходит исключение, и его первым аргументом будет struct, содержащий информацию об исключении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `user_handler` | `Function` | Обязательный | Метод (определенная пользователем функция) для использования в качестве обработчика исключений, или undefined для его перезагрузки по умолчанию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This runtime function can be used to "take over" the default GameMaker error message when a runtime exception occurs. You supply a method or function which is called when the exception occurs, and its first argument will be a struct containing information about the exception.

`user_handler` — The method (user-defined function) to use as the exception handler, or undefined to reset it to default.

</details>

**Особенности применения**

- Вы также можете предоставить undefined в качестве аргумента, который удалит заказный обработчик исключений (если он установлен) и вернется к сообщению по умолчанию GameMaker.
- Эта функция возвращает ранее установленный метод обработки исключений.
- Передача метода на эту функцию означает, что сообщение об ошибке не будет показано пользователю, и вам будет разрешено самостоятельно идентифицировать исключение.

[Карточка темы](../Темы/Debugging.md#p-8aab2514f4a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/exception_unhandled_handler.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/exception_unhandled_handler.htm)

## get_integer

`get_integer(str, def)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция была депретирована и в настоящее время устарела (вместо этого использовать get_integer_async).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которая покажет в всплывающем сообщении. |
| `def` | `Real` | Обязательный | Значение по умолчанию в текстовом рамке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function has been deprecated and is now obsolete (use get_integer_async instead). Calls to this function will produce a warning message.

`str` — The string to show in the pop-up message.

`def` — The default value in the text box.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена для отладки и доступна только в Windows.
- Вместо этого рекомендуется использовать get_integer_async, поскольку его можно использовать на большем числе платформ, и целесообразно использовать асинхронные окна диалогов.

[Карточка темы](../Темы/Debugging.md#p-f1ef954129c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/get_integer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/get_integer.htm)

## get_string

`get_string(str, def)` → `String`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция была депретирована и в настоящее время устарела (вместо этого использовать get_string_async).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которая покажет в всплывающем сообщении. |
| `def` | `String` | Обязательный | По умолчанию в текстовом рамке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function has been deprecated and is now obsolete (use get_string_async instead). Calls to this function will produce a warning message.

`str` — The string to show in the pop-up message.

`def` — The default string in the text box.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена для отладки и доступна только в Windows.
- Вместо этого рекомендуется использовать get_string_async, поскольку его можно использовать на большем числе платформ, и целесообразно использовать асинхронные окна диалогов.

[Карточка темы](../Темы/Debugging.md#p-f8a96b555c42) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/get_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/get_string.htm)

## is_debug_overlay_open

`is_debug_overlay_open()` → `Bool`

**Статус** — Pure=`true`.

Возвращает true, если накладка на отладку открыта, и false в остальном

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns true if the debug overlay is open and false otherwise

</details>

[Карточка темы](../Темы/Debugging.md#p-1d9b89c830e9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/is_debug_overlay_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/is_debug_overlay_open.htm)

## is_keyboard_used_debug_overlay

`is_keyboard_used_debug_overlay()` → `Bool`

**Статус** — Pure=`true`.

Возвращает true, если клавиатура используется системой отладки

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns true if the keyboard is being used by the debug overlay system

</details>

**Особенности применения**

- Клавиатура используется компанией Debug Overlay, когда курсор активирован в управлении (например, dbg_text_input) или когда вы тащите окно вокруг слева и удерживаете кнопку мыши.
- Приведенный выше пример кода обновляет x и y объекта, основываясь на вводе клавиатуры, только если Debug Overlay не получает ввода клавиатуры (как было проверено с использованием is_keyboard_used_debug_overlay).

[Карточка темы](../Темы/Debugging.md#p-689fbdfec1b0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/is_keyboard_used_debug_overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/is_keyboard_used_debug_overlay.htm)

## is_mouse_over_debug_overlay

`is_mouse_over_debug_overlay()` → `Bool`

**Статус** — Pure=`true`.

Возвращает true, если мышь расположена над окном отладки или гаджетом или используется подсистемами отладки (т.е. для таскания).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns true if the mouse is over a debug overlay window or gadget, or is being used by the debug sub-systems (i.e. for dragging)

</details>

**Особенности применения**

- Мышь над "Оверлим Дебага" всякий раз, когда она над меню или окном.
- В приведенном выше примере кода используется is_mouse_over_debug_overlay для проверки того, находится ли мышь на каком-либо меню или окне Debug Overlay.

[Карточка темы](../Темы/Debugging.md#p-d4569505d177) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/is_mouse_over_debug_overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/is_mouse_over_debug_overlay.htm)

## show_debug_log

`show_debug_log(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для включения и выключения стандартного отладочного журнала и консоли при испытании игры и отключена по умолчанию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | включить (true) или выключить (false) накладку на отладку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to switch on and off the standard debug log and console when testing your game and is disabled by default.

`enable` — switch on (true) or off (false) the debug overlay.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Все сценарии осуществляются в рамках глобального struct.
- ПРИМЕЧАНИЕ Для того, чтобы запустить Debug Overlay с открытым окном FPS, используйте вместо этого show_debug_overlay.
- Это окно позволяет вам вводить основные команды в текстовом вводе внизу.

[Карточка темы](../Темы/Debugging.md#p-deed23f3e5f7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_debug_log.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_debug_log.htm)

## show_debug_message

`show_debug_message(string_or_format, [...])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция создаст сообщение об отладке, которое будет показано в окне компилятора в режиме работы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string_or_format` | `Any` | Обязательный | Заказное отладочное сообщение для показа или формат строк. |
| `...` | `ArgumentIdentity` | Повторяемый | Значения, подлежащие замене на струне формата (нестринги будут преобразованы в строки). |

Подсказка имён компилятора — `show_debug_message(val_or_format,val0,val1,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a custom debug message that is shown in the compiler window at runtime.

`string_or_format` — The custom debug message to show or a string format.

`...` — Values to be replaced on the format string (non-strings will be converted to strings).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ См. Стрингсы для ссылки на различные способы добавления переменных в строки.
- Синхронизм этой функции идентичен синтаксису функции строки; кроме одного аргумента, она может также взять формат Стринг с позиционерами и дополнительными аргументами для замены позиционеров.
- Отладочные сообщения, показанные с этой функцией, будут показаны в окне компилятора в нижней части IDE, а также в графическом виде отладчика при запуске игры в Debug Mode.

[Карточка темы](../Темы/Debugging.md#p-27d60a44e281) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_debug_message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_debug_message.htm)

## show_debug_overlay

`show_debug_overlay(enable, [minimised], [scale], [alpha], [gamepad_enable], [gamepad_index])` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для включения и выключения стандартного отладочного наложения при испытании вашей игры и отключена по умолчанию. Отладочная накладка показывает графический стержень CPU/GPU в самом окне игры вместе с текущим значением FPS, числом переключений текстуры и количеством партий вершины. Заметьте, что переключатели текстуры и партии вершины никогда не будут нулевыми и обычно будут отображать значения 2 или 3, поскольку даже с пустой комнатой нет объектов GameMaker до сих пор не должны рисовать и собирать вещи.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | включить (true) или выключить (false) накладку на отладку. |
| `minimised` | `Bool` | Необязательный | если true, то СФМ открывается с минимизацией (по умолчанию) или false для всего размера |
| `scale` | `Real` | Необязательный | ПРИМЕЧАНИЕ: Зажим: 0,5-4 |
| `alpha` | `Real` | Необязательный | ПРИМЕЧАНИЕ: Зажим: между 0 и 1 |
| `gamepad_enable` | `Bool` | Необязательный | Включено или отключено входное устройство контроллера игры в отладочном накладке (по умолчанию активировано) |
| `gamepad_index` | `Real` | Необязательный | индекс контроллера игры для ограничения отладки чрезмерно вводимой информации или -1 (по умолчанию) для всех контроллеров игры |

Подсказка имён компилятора — `show_debug_overlay(enable,[minimised],[scale],[alpha],[gamepad_enable],[gamepad_index]...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to switch on and off the standard debug overlay when testing your game and is disabled by default. The debug overlay shows a graphic CPU/GPU usage bar in the actual game window itself along with the current real fps value, number of texture swaps and the number of vertex batches. Note that texture swaps and vertex batches will never be zero and will normally show values of 2 or 3, since even with an empty room an no objects GameMaker still has to draw and batch things.

`enable` — switch on (true) or off (false) the debug overlay.

`minimised` — if true then FPS is opened minimised (default) or false for full size

`scale` — scale of the debug display. NOTE: clamped to between 0.5 and 4

`alpha` — alpha level of the debug windows. NOTE: clamped to between 0 and 1

`gamepad_enable` — enabled or disables gamepad input within the debug overlay (defaults to enabled)

`gamepad_index` — index of the gamepad to restrict debug overly input to or -1 (default) for all gamepads

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать над целевым показателем HTML5 из-за того, что она работает по-разному по сравнению со всеми другими целевыми показателями.
- ПРИМЕЧАНИЕ Для того, чтобы запустить Debug Overlay с открытым окном Журнала, используйте вместо этого show_debug_log.
- Накладка на отладку позволяет меню с тремя опциями: FPS (открыта по умолчанию), Log, and Audio.
- Если факультативный минимизированный параметр установлен на false, то накладка открывается при минимизированном окне FPS, показывая только базовую информацию в заголовке.
- Чтобы создать традиционные отладочные взгляды, которые будут опубликованы в меню Соображения, см.

[Карточка темы](../Темы/Debugging.md#p-87cdc3b8303d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_debug_overlay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_debug_overlay.htm)

## show_error

`show_error(str, abort)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет показывать строку ошибок как сообщение об ошибке. Вы также можете указать, должна ли игра быть прервана после ошибки, однако, пожалуйста, обратите внимание, что она существует только по причинам совместимости и показа ошибок потребует, чтобы игра была прервана независимо от значения, указанного в этом аргументе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которая покажет в всплывающем сообщении. |
| `abort` | `Bool` | Обязательный | Отмена (true) или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will show a custom string as an error message. You can also specify whether the game should be aborted after the error, however please note that this only exists for compatibility reasons and showing errors will require the game to be aborted regardless of the value specified in this argument.

`str` — The string to show in the pop-up message.

`abort` — Whether to abort (true) or not (false).

</details>

**Особенности применения**

- Второй аргумент существует только для обратной совместимости с более старыми проектами и не будет влиять на показываемый диалог ошибок.
- ПРИМЕЧАНИЕ Эта функция предназначена только для отладки.

[Карточка темы](../Темы/Debugging.md#p-4bfd8b6f8a44) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_error.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_error.htm)

## show_message

`show_message(str)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция создает всплывающий ящик сообщений, который отображает указанную строчку и кнопку с надписью "Ok" для ее закрытия.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `Any` | Обязательный | Строка, которая покажет в всплывающем сообщении. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a pop-up message box which displays the given string and a button marked "Ok" to close it.

`str` — The string to show in the pop-up message.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена для отладки и доступна только в Windows.
- Вместо этого рекомендуется использовать show_message_async, поскольку его можно использовать на большем числе платформ, и целесообразно использовать асинхронные окна диалогов.

[Карточка темы](../Темы/Debugging.md#p-9cd964a50230) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_message.htm)

## show_question

`show_question(str)` → `Bool`

**Статус** — Pure=`true`.

Эта функция создает всплывающий ящик сообщений с двумя кнопками для "Да" и "Нет". Она возвращает true или false в зависимости от того, какая из двух кнопок нажимает пользователь.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которая покажет вскочный вопрос. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a pop-up message box with two buttons for "Yes" and "No". It returns true or false depending on which one of the two buttons the user presses.

`str` — The string to show in the pop-up question.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена для отладки и доступна только в Windows.
- Вместо этого рекомендуется использовать show_question_async, поскольку его можно использовать на большем числе платформ, и целесообразно использовать асинхронные окна диалогов.

[Карточка темы](../Темы/Debugging.md#p-56784b4f0d2f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Debugging/show_question.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Debugging/show_question.htm)
