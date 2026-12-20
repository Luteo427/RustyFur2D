# Asset Management / Scripts

[Алфавитный указатель](../Функции.md)

## script_execute

`script_execute(scr, [...])` → `Any`

**Статус** — Pure=`false`.

Эта функция ссылается на функцию или метод Скрипта с конкретными аргументами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `scr` | `Function,Asset.GMScript` | Обязательный | Название функции/списка, которую вы хотите назвать |
| `...` | `ArgumentIdentity` | Повторяемый | Различные аргументы, которые вы хотите передать на функцию/скрипт |

Подсказка имён компилятора — `script_execute(ind,arg0,arg1,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function calls a Script Function or Method with the given arguments.

`scr` — The name of the function/script that you want to call

`...` — The different arguments that you want to pass through to the function/script

</details>

**Особенности применения**

- Примечание Данная функция принимает аргументы вызова как отдельные параметры. Используйте script_execute_ext, чтобы передать их как массив.
- Он называет функцию или метод скрипта, который вы передаете в контексте вызова объекта или struct.

[Карточка темы](../Темы/Asset_Management-Scripts.md#p-10c8d83e755a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_execute.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_execute.htm)

## script_execute_ext

`script_execute_ext(scr, [array_args], [offset], [num_args])` → `Any`

**Статус** — Pure=`false`.

Эта функция ссылается на функцию или метод Скрипта, при этом указанные аргументы передаются в качестве Аррея.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `scr` | `Function,Asset.GMScript` | Обязательный | Название функции/списка, которую вы хотите назвать |
| `array_args` | `Array` | Необязательный | Диапазон, содержащий аргументы для функции/списка |
| `offset` | `Real` | Необязательный | ФАКУЛЬТАТИВНО! |
| `num_args` | `Real` | Необязательный | ФАКУЛЬТАТИВНОЕ! |

Подсказка имён компилятора — `script_execute_ext(ind,[array],[offset=0],[num_args=array_length(array)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function calls a Script Function or Method, with the given arguments passed as an Array.

`scr` — The name of the function/script that you want to call

`array_args` — The array containing the arguments for the function/script

`offset` — OPTIONAL! The offset into the argument array

`num_args` — OPTIONAL! The number of arguments to (from the offset onwards)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Используйте script_execute для передачи аргументации вызова в качестве отдельных параметров вместо массива.
- Он называет функцию или метод скрипта, который вы передаете в контексте вызова объекта или struct.
- Вы также можете передать два факультативных аргумента в функцию для указания смещения в массиве, чтобы получить аргументы, а также количество аргументов num_args для использования из массива (это должно быть максимум array_length(array_args) - компенсация).

[Карточка темы](../Темы/Asset_Management-Scripts.md#p-90755c931a79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_execute_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_execute_ext.htm)

## script_exists

`script_exists(scr)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true или false в зависимости от того, существует ли функция сценария или сценария с данным индексом. Обратите внимание на то, что это не строка, а скорее название актива, которое содержит уникальный индекс для каждого сценария (как указано в IDE) или переменную функции сценария, как она определена в активе сценария (отметьте, что это не сработает для переменных методов).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `scr` | `Asset.GMScript` | Обязательный | Имя сценария, который вы хотите проверить. |

Подсказка имён компилятора — `script_exists(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true or false depending on whether the script or script function with the given index exists. Note that this is not a string, but rather the asset name which holds the unique index for each script (as it would appear in the IDE) or the script function name variable, as defined within the script asset (note that this will not work for method variables).

`scr` — The name of the script that you want to check.

</details>

[Карточка темы](../Темы/Asset_Management-Scripts.md#p-1c58744be0e9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_exists.htm)

## script_get_name

`script_get_name(scr)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя как строку указанного сценария. Это имя было указано для сценария в Asset Browser главном окне GameMaker. Дополнительная информация о сценариях приведена в The Script Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `scr` | `Asset.GMScript,Function` | Обязательный | Индекс сценария, который вы хотите получить название. |

Подсказка имён компилятора — `script_get_name(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name as a string of the specified script. This name is the one that has been specified for the script in the Asset Browser of the main GameMaker window. For more information about scripts, see The Script Editor.

`scr` — The index of the script that you want to get the name of.

</details>

[Карточка темы](../Темы/Asset_Management-Scripts.md#p-c2ed0fc76842) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Scripts/script_get_name.htm)
