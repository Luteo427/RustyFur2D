# Time Sources

[Алфавитный указатель](../Функции.md)

## call_cancel

`call_cancel(handle)` → `Undefined`

**Статус** — Pure=`false`.

Отменяет отсроченный звонок, установленный на call_later().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.TimeSource` | Обязательный | Идентификатор звонка для отмены |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Cancels a delayed call set up by call_later().

`handle` — The handle of the call to cancel

</details>

[Карточка темы](../Темы/Time_Sources.md#p-72016a8ec0f2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/call_cancel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/call_cancel.htm)

## call_later

`call_later(period, units, callback, [repeat])` → `Id.TimeSource`

**Статус** — Pure=`false`.

Принимает звонок после указанного времени. Возвращает идентификатор, который может быть использован для отмены звонка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `period` | `Real` | Обязательный | Сколько времени ждать, прежде чем призвать обратно |
| `units` | `Constant.TimeSourceUnits` | Обязательный | Единицы измерения периода |
| `callback` | `Function` | Обязательный | Повторный звонок |
| `repeat` | `Bool` | Необязательный | Будет ли это повторяться бесконечно |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Invokes a callback after the specified time. Returns a handle which can be used to cancel the call.

`period` — How long to wait before invoking the callback

`units` — The units that the period is measured in

`callback` — The callback to be invoked

`repeat` — Whether this should repeat indefinitely

</details>

**Особенности применения**

- ИМПОРТЕНТ Хотя эта функция возвращает источник времени, она не может использоваться с функциями источника времени, поскольку источники времени, используемые звонком_позже и звонком_канселем, являются "невидимыми" - они не будут появляться как дети каких-либо встроенных источников времени и не могут использоваться с другими функциями источника времени. Однако они включены в число источников времени, возвращенных дебютным_event("ResourceCunts").
- Заметьте, что вам не нужно убирать этот Источник Времени самостоятельно, поскольку GameMaker удалит его из памяти, когда он больше не понадобится.
- Для отмены функции обратной связи см. call_cancel.

[Карточка темы](../Темы/Time_Sources.md#p-4aaf18aa606f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/call_later.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/call_later.htm)

## time_bpm_to_seconds

`time_bpm_to_seconds(bpm)` → `Real`

**Статус** — Pure=`true`.

Преобразование частоты в бит-минус в эквивалентный период в секунды.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bpm` | `Real` | Обязательный | Сумма, подлежащая преобразованию |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Converts a frequency in beats-per-minute to its equivalent period in seconds.

`bpm` — The value to be converted

</details>

**Особенности применения**

- Это может быть использовано при создании источника времени для использования значения РПБ для источника времени.
- Этот код преобразует значение 90 РПБ в секунды, и использует его для создания источника времени, который работает бесконечно.
- На каждом ритме он печатает сообщение "BEAT!" в журнал вывода.

[Карточка темы](../Темы/Time_Sources.md#p-5183a97ddfec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_bpm_to_seconds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_bpm_to_seconds.htm)

## time_seconds_to_bpm

`time_seconds_to_bpm(seconds)` → `Real`

**Статус** — Pure=`true`.

Переводится через секунды в эквивалентную частоту в секунду.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `seconds` | `Real` | Обязательный | Сумма, подлежащая преобразованию |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Converts a period in seconds to its equivalent frequency in beats-per-minute.

`seconds` — The value to be converted

</details>

**Особенности применения**

- Эта функция получает период источника времени, конвертирует его в РПБ и печатает значение в журнал вывода.
- Этот код следует примеру time_bpm_to_seconds().

[Карточка темы](../Темы/Time_Sources.md#p-b89d7cffee45) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_seconds_to_bpm.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_seconds_to_bpm.htm)

## time_source_create

`time_source_create(parent, period, units, callback, [args], [reps], [expiry_type])` → `Id.TimeSource`

**Статус** — Pure=`false`.

Создаёт новый источник времени, возвращает свой индекс.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `parent` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Исходный источник времени |
| `period` | `Real` | Обязательный | Период использования источника времени |
| `units` | `Constant.TimeSourceUnits` | Обязательный | Единицы измерения периода |
| `callback` | `Function` | Обязательный | Повторный звонок, который должен быть использован при истечении срока действия источника времени |
| `args` | `Array` | Необязательный | Аргументы, которые следует передать на ответ |
| `reps` | `Real` | Необязательный | Число повторений, которые должен выполнить источник времени |
| `expiry_type` | `Constant.TimeSourceExpiryType` | Необязательный | Тип истечения срока действия источника времени |

Подсказка имён компилятора — `time_source_create(parent,period,units,callback,[args],[reps],[expiryType])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a new time source, returning its index.

`parent` — The parent of the time source

`period` — The period of the time source

`units` — The units that the period is measured in

`callback` — The callback to be invoked when the time source expires

`args` — The arguments to be passed to the callback

`reps` — The number of repetitions the time source should perform

`expiry_type` — The expiry type of the time source

</details>

**Особенности применения**

- Создание нового источника времени не начинается автоматически; вы должны позвонить time_source_start(), чтобы активировать его.
- Новый Источник времени работает только один раз, если не указано повторение (читается ниже).
- Вы должны уничтожить Источник времени, используя time_source_destroy(), когда он вам больше не нужен.

[Карточка темы](../Темы/Time_Sources.md#p-baa3e96daabe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_create.htm)

## time_source_destroy

`time_source_destroy(id, [destroy_tree])` → `Undefined`

**Статус** — Pure=`false`.

Уничтожает источник времени, если у него нет детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |
| `destroy_tree` | `Bool` | Необязательный | Уничтожить ли всех детей источника времени? |

Подсказка имён компилятора — `time_source_destroy(id, [destroyTree])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Destroys the time source, as long as it has no children.

`id` — The index of the time source

`destroy_tree` — Whether to destroy all of the children of the time source too

</details>

**Особенности применения**

- Вы не можете использовать эту функцию, чтобы уничтожить встроенные источники времени time_source_global и time_source_game.
- Код событий Create создает новый Источник времени, который истекает один раз в секунду и повторяется бесконечно.
- Код события Clean Up уничтожает Источник времени, поскольку он не понадобится после уничтожения объекта.

[Карточка темы](../Темы/Time_Sources.md#p-9cbd35097f0e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_destroy.htm)

## time_source_exists

`time_source_exists(id)` → `Bool`

**Статус** — Pure=`true`.

Возвращение true, если данный индекс соответствует существующему источнику времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns true if the given index corresponds to an existing time source.

`id` — The index of the time source

</details>

**Особенности применения**

- Если источник времени был уничтожен, он возвратит false, однако, если Источник времени был остановлен или он просто истек, он будет существовать, что означает, что эта функция возвращает true.
- Этот код проверяет, существует ли источник времени.
- В таком случае, он уничтожает Источник времени.

[Карточка темы](../Темы/Time_Sources.md#p-19ade65f7975) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_exists.htm)

## time_source_get_children

`time_source_get_children(id)` → `Array[Id.TimeSource]`

**Статус** — Pure=`true`.

Возвращает массив, содержащий все индексы детей этого источника времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns an array containing all of the indexes of the children of this time source.

`id` — The index of the time source

</details>

**Особенности применения**

- Этот код проходит через всех детей Источника времени и уничтожает их по отдельности.
- В конце концов, он уничтожает родительский Источник времени.

[Карточка темы](../Темы/Time_Sources.md#p-0c7f3b97af10) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_children.htm)

## time_source_get_parent

`time_source_get_parent(id)` → `Id.TimeSource`

**Статус** — Pure=`true`.

Возвращает индекс родителя этого источника времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the index of the parent of this time source.

`id` — The index of the time source

</details>

**Особенности применения**

- Возвращенное значение может быть заказным источником времени или одним из встроенных источников времени в зависимости от того, как был создан данный источник времени.
- Этот код получает родитель источника времени и хранит его в местной переменной.

[Карточка темы](../Темы/Time_Sources.md#p-f8a63550dc2e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_parent.htm)

## time_source_get_period

`time_source_get_period(id)` → `Real`

**Статус** — Pure=`true`.

Возвращает период времени, измеряемый в его собственных единицах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the period of the time source, measured in its own units.

`id` — The index of the time source

</details>

**Особенности применения**

- Это значение за период будет выражаться в единицах, установленных для источника времени (секции или рамки).

[Карточка темы](../Темы/Time_Sources.md#p-81be0413056f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_period.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_period.htm)

## time_source_get_reps_completed

`time_source_get_reps_completed(id)` → `Real`

**Статус** — Pure=`true`.

Возвращает количество повторений, которые источник времени уже завершил.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the number of repetitions the time source has completed so far.

`id` — The index of the time source

</details>

[Карточка темы](../Темы/Time_Sources.md#p-8fa2236af542) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_completed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_completed.htm)

## time_source_get_reps_remaining

`time_source_get_reps_remaining(id)` → `Real`

**Статус** — Pure=`true`.

Возвращает количество повторений, которые источник времени оставил для заполнения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the number of repetitions the time source has left to complete.

`id` — The index of the time source

</details>

**Особенности применения**

- Функция будет возвращена undefined, если источник времени работает бесконечно, или если он встроенный Источник времени.

[Карточка темы](../Темы/Time_Sources.md#p-bcf1b0274fb0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_remaining.htm)

## time_source_get_state

`time_source_get_state(id)` → `Constant.TimeSourceState`

**Статус** — Pure=`true`.

Возвращает текущее активное состояние источника времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the current active state of the time source.

`id` — The index of the time source

</details>

**Особенности применения**

- Когда космический ключ нажат, этот код получит состояние Источника времени.
- Когда государство будет активно, он остановит Источник времени, и когда он задержится, он возобновит его.

[Карточка темы](../Темы/Time_Sources.md#p-862beb1a2548) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_state.htm)

## time_source_get_time_remaining

`time_source_get_time_remaining(id)` → `Real`

**Статус** — Pure=`true`.

Возвращает время, оставшееся до следующего истечения срока действия источника времени, измеряемого в его собственных единицах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the time left before the next expiry of the time source, measured in its own units.

`id` — The index of the time source

</details>

**Особенности применения**

- Это значение времени будет выражаться в единицах, установленных для источника времени (секции или рамки).

[Карточка темы](../Темы/Time_Sources.md#p-d97babbba3ff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_time_remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_time_remaining.htm)

## time_source_get_units

`time_source_get_units(id)` → `Constant.TimeSourceUnits`

**Статус** — Pure=`true`.

Возвращает единицы, в которых измеряется источник времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the units that the time source is measuring in.

`id` — The index of the time source

</details>

[Карточка темы](../Темы/Time_Sources.md#p-54e39b9b3c85) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_units.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_units.htm)

## time_source_pause

`time_source_pause(id)` → `Undefined`

**Статус** — Pure=`false`.

Остановит источник времени и всех своих детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Pauses the time source and all of its children.

`id` — The index of the time source

</details>

**Особенности применения**

- Когда космический ключ нажат, этот код получит состояние Источника времени.
- Когда государство будет активно, он остановит Источник времени, и когда он задержится, он возобновит его.

[Карточка темы](../Темы/Time_Sources.md#p-194073848651) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_pause.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_pause.htm)

## time_source_reconfigure

`time_source_reconfigure(id, period, units, callback, [args], [reps], [expiry_type])` → `Undefined`

**Статус** — Pure=`false`.

Перезагрузить и перестроить источник времени, дополнительно перезапустить всех детей источника времени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |
| `period` | `Real` | Обязательный | Период использования источника времени |
| `units` | `Constant.TimeSourceUnits` | Обязательный | Единицы измерения периода |
| `callback` | `Function` | Обязательный | Повторный звонок, который должен быть использован при истечении срока действия источника времени |
| `args` | `Array` | Необязательный | Аргументы, которые следует передать на ответ |
| `reps` | `Real` | Необязательный | Число повторений, которые должен выполнить источник времени |
| `expiry_type` | `Constant.TimeSourceExpiryType` | Необязательный | Тип истечения срока действия источника времени |

Подсказка имён компилятора — `time_source_reconfigure(id,period,units,callback,[args],[reps],[expiryType])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Resets and reconfigures the time source, additionally resets all of the time source's children.

`id` — The index of the time source

`period` — The period of the time source

`units` — The units that the period is measured in

`callback` — The callback to be invoked when the time source expires

`args` — The arguments to be passed to the callback

`reps` — The number of repetitions the time source should perform

`expiry_type` — The expiry type of the time source

</details>

**Особенности применения**

- Вы указываете существующий Источник времени, а затем устанавливаете свойства, которые также установлены в time_source_create(), кроме родителя.
- Указанный источник времени будет перезапущен и выключен, и его необходимо будет начать заново.
- Это создает новую функцию, которая изменяет отсрочку нереализованного происхождения, используемую для врагов игры.

[Карточка темы](../Темы/Time_Sources.md#p-f23baae0132e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_reconfigure.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_reconfigure.htm)

## time_source_reset

`time_source_reset(id)` → `Undefined`

**Статус** — Pure=`false`.

Перезагрузить источник времени и всех своих детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Resets the time source and all of its children.

`id` — The index of the time source

</details>

**Особенности применения**

- После вызова на эту функцию вам нужно будет снова запустить Источник времени, чтобы отсчёт был отсчёт.
- Этот код перезагрузит указанный Источник времени, когда начнется новая комната, и затем снова запустит Источник времени.

[Карточка темы](../Темы/Time_Sources.md#p-d7add053ffd9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_reset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_reset.htm)

## time_source_resume

`time_source_resume(id)` → `Undefined`

**Статус** — Pure=`false`.

Возобновление работы с источником времени и всеми своими детьми.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Resumes a time source and all of its children.

`id` — The index of the time source

</details>

**Особенности применения**

- Когда космический ключ нажат, этот код получит состояние Источника времени.
- Когда государство будет активно, он остановит Источник времени, и когда он задержится, он возобновит его.

[Карточка темы](../Темы/Time_Sources.md#p-27561f555d2d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_resume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_resume.htm)

## time_source_start

`time_source_start(id)` → `Undefined`

**Статус** — Pure=`false`.

Запуск/восстановление источника времени и всех его детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource,Constant.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Starts/Resumes the time source and all of its children.

`id` — The index of the time source

</details>

**Особенности применения**

- Данный Источник времени может быть новым источником времени, который никогда не был запущен, был приостановлен, остановлен или истек без повторения.
- Эта функция будет "мягко перезагрузить" данный Источник времени, переопределив его срок действия и сохранив значения, которые были для него установлены.
- В этом примере мы хотим, чтобы объект уничтожал 300 кадров позже.

[Карточка темы](../Темы/Time_Sources.md#p-58892a06ae9b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_start.htm)

## time_source_stop

`time_source_stop(id)` → `Undefined`

**Статус** — Pure=`false`.

Остановляет источник времени и всех своих детей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.TimeSource` | Обязательный | Индекс источника времени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Stops the time source and all of its children.

`id` — The index of the time source

</details>

[Карточка темы](../Темы/Time_Sources.md#p-b43665f2ac1d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_stop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_stop.htm)
