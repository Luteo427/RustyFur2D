# Asset Management / Extensions

[Алфавитный указатель](../Функции.md)

## extension_exists

`extension_exists(extension_name)` → `Bool`

**Статус** — Pure=`true`.

Эта функция определяет, существует ли расширение с указанным именем (правда) или нет (ложно).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `extension_name` | `String` | Обязательный | Название вашего актива расширения как строки |

Подсказка имён компилятора — `extension_exists(ext_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function tells whether an extension with the given name exists (true) or not (false).

`extension_name` — The name of your extension asset as a string

</details>

**Особенности применения**

- Этот код проверяет, существует ли расширение My Extension, и если это так, получает опции struct и читает значение из него.

[Карточка темы](../Темы/Asset_Management-Extensions.md#p-cf1c693f0269) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_exists.htm)

## extension_get_option_count

`extension_get_option_count(extension_name)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает общее число опций, которые существуют в расширении с указанным именем. Функция возвращает undefined, если указанное имя расширения недействительно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `extension_name` | `String` | Обязательный | Название вашего актива расширения как строки |

Подсказка имён компилятора — `extension_get_option_count(ext_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the total number of options that exist in the extension with the given name. The function will return undefined if the provided extension name is invalid.

`extension_name` — The name of your extension asset as a string

</details>

**Особенности применения**

- Этот код получает имена всех опций и количество опций в дополнение MyExtension.
- Он петлюет через все имена опций и печатает имя и значение каждого опции в Журнале вывода.

[Карточка темы](../Темы/Asset_Management-Extensions.md#p-e47478a41d8a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_option_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_option_count.htm)

## extension_get_option_names

`extension_get_option_names(extension_name)` → `Array.String`

**Статус** — Pure=`true`.

Эта функция возвращает массив, содержащий имена всех опций, которые существуют в расширении с указанным именем. Функция возвратит undefined, если указанное имя расширения неверно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `extension_name` | `String` | Обязательный | Название вашего актива расширения как строки |

Подсказка имён компилятора — `extension_get_option_names(ext_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns an array containing the names of all the options that exist in the extension with the given name. The function will return undefined if the provided extension name is invalid.

`extension_name` — The name of your extension asset as a string

</details>

**Особенности применения**

- Этот код получает имена всех опций и количество опций в дополнение MyExtension.
- Он петлюет через все имена опций и печатает имя и значение каждого опции в Журнале вывода.

[Карточка темы](../Темы/Asset_Management-Extensions.md#p-3f798af7cbe2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_option_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_option_names.htm)

## extension_get_option_value

`extension_get_option_value(extension_name, option_name)` → `Any`

**Статус** — Pure=`true`.

Эта функция возвращает значение данного опции в опции с указанным именем. Функция возвращает undefined, если указанное имя опциона является недействительным.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `extension_name` | `String` | Обязательный | Название вашего актива расширения как строки |
| `option_name` | `String` | Обязательный | Название варианта |

Подсказка имён компилятора — `extension_get_option_value(ext_name, option_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the value of the given option in the extension with the given name. The function will return undefined if the provided extension name is invalid.

`extension_name` — The name of your extension asset as a string

`option_name` — The name of the option to read

</details>

**Особенности применения**

- Этот код получает значение включённого опции в расширении My Extension.

[Карточка темы](../Темы/Asset_Management-Extensions.md#p-2a9d3245f370) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_option_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_option_value.htm)

## extension_get_options

`extension_get_options(extension_name)` → `Struct`

**Статус** — Pure=`true`.

Эта функция возвращает struct, содержащий все опции и их значения для расширения с указанным именем. Функция возвратит undefined, если указанное имя расширения недействительно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `extension_name` | `String` | Обязательный | Название вашего актива расширения как строки |

Подсказка имён компилятора — `extension_get_options(ext_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a struct containing all the options, and their values, for the extension with the given name. The function will return undefined if the provided extension name is invalid.

`extension_name` — The name of your extension asset as a string

</details>

**Особенности применения**

- Этот код получает опции struct для продления и читает значение от него.

[Карточка темы](../Темы/Asset_Management-Extensions.md#p-f6f7c411e60c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_options.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_options.htm)

## extension_get_version

`extension_get_version(extension_name)` → `String`

**Статус** — Pure=`true`.

Эта функция получает версию Update Assessment с указанным именем и возвращает ее как строки, оформленную как "major.minor.Review".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `extension_name` | `String` | Обязательный | Название расширения |

Подсказка имён компилятора — `extension_get_version(ext_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the version of an Extension Asset with the given name, and returns it as a string formatted as "major.minor.revision".

`extension_name` — The name of the extension

</details>

[Карточка темы](../Темы/Asset_Management-Extensions.md#p-95d8cc8013ff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_version.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Extensions/extension_get_version.htm)
