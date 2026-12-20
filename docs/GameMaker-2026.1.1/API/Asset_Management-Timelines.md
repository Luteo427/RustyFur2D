# Asset Management / Timelines

[Алфавитный указатель](../Функции.md)

## timeline_add

`timeline_add()` → `Asset.GMTimeline`

**Статус** — Pure=`false`.

С помощью функции можно добавить новую (пустоту) временную линию в вашу игру. Вы должны обязательно использовать функцию timeline_delete(), когда вы больше не хотите, чтобы она предотвращала любую возможную утечку памяти. Чтобы добавить моменты к времени, созданному таким образом, смотрите функцию timeline_moment_add_script().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can add a new (empty) time line into your game. You should make sure to use the function timeline_delete() whenever you no longer wish it to prevent any possible memory leaks. To add moments to a timeline created in this way, see the function timeline_moment_add_script().

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-d5b5cfde6a2a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_add.htm)

## timeline_clear

`timeline_clear(ind)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно очистить конкретную временную линию "моментов", удалить все коды и действия для этой временной линии и оставить пустой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Указатель временных рамок, который должен быть очищен. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear a specific time line of "moments", removing all codes and actions for that time line and leaving it empty.

`ind` — The index of the time line to clear.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-c829faff55c2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_clear.htm)

## timeline_delete

`timeline_delete(ind)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет указанную временную линию из вашей игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Указатель временной линии, подлежащий исключению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function delete the given time line from your game.

`ind` — The index of the time line to delete.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-7925806c78c5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_delete.htm)

## timeline_exists

`timeline_exists(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли временная линия (возвращение true) или нет (возвращение false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Индекс временной линии, на который необходимо проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check and see whether a time line exists (returns true) or not (returns false).

`ind` — The index of the time line to check for.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-52a30346126d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_exists.htm)

## timeline_get_name

`timeline_get_name(ind)` → `String`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения названия временной линии как строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Индекс временной линии для проверки названия. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the name of a time line as a string.

`ind` — The index of the time line to check the name of.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-5ea6e2948409) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_get_name.htm)

## timeline_max_moment

`timeline_max_moment(ind)` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит значение момента, в котором график выполняет свои окончательные действия.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Индекс времени, чтобы получить последний момент. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the value of the moment in which the timeline performs its final action.

`ind` — The index of the timeline to get the last moment of.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-79e7bad76db8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_max_moment.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_max_moment.htm)

## timeline_moment_add_script

`timeline_moment_add_script(ind, step, script)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно динамическо добавить функцию сценария в временные линии на любой заданной "момент" в пределах этой временной линии, где "момент" является эквивалентом одной игры тика (или шага).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Индекс временной линии, добавляющий к нему момент. |
| `step` | `Real` | Обязательный | Момент (шаг) добавить. |
| `script` | `Asset.GMScript,Function` | Обязательный | Индекс функции сценария, который должен добавить в момент. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can dynamically add a script function to Timelines at any given "moment" within that time line, where a "moment" is the equivalent of one game tick (or step).

`ind` — The index of the time line to add a moment to.

`step` — The moment (step) to add to.

`script` — The index of the script function to add into the moment.

</details>

**Особенности применения**

- Таким образом, вы можете создать новую временную линию с использованием функции timeline_add и добавить различные модели поведения в любой точке, или просто модифицировать ранее созданный ресурс временной линии с новым поведением.

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-faec852ecb4e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_add_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_add_script.htm)

## timeline_moment_clear

`timeline_moment_clear(ind, step)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить конкретный момент любой ранее определенной временной линии всех кодов и действий.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Указатель временных рамок, который должен быть очищен. |
| `step` | `Real` | Обязательный | Момент, чтобы прояснить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear a specific moment of any previously defined time line of all codes and actions.

`ind` — The index of the time line to clear.

`step` — The moment to clear.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-4995737d76e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_moment_clear.htm)

## timeline_size

`timeline_size(ind)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить общее количество активных моментов для временной линии ( &amp;quot; активный &amp;quot; момент - это момент, который имеет GML Code или GML Visual добавленный к нему).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMTimeline` | Обязательный | Индекс времени получает информацию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the total number of active moments for a timeline (an "active" moment is one which has GML Code or GML Visual added to it).

`ind` — The index of the timeline get the information from.

</details>

[Карточка темы](../Темы/Asset_Management-Timelines.md#p-163e4b5f0116) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Timelines/timeline_size.htm)
