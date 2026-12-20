# Garbage Collection

[Алфавитный указатель](../Функции.md)

## gc_collect

`gc_collect()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно активировать автоматический менеджер памяти, принуждая его работать в конце текущего рама (шага). Стоит отметить, что автоматический менеджер памяти не должен быть активирован, чтобы это сработало.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can trigger the garbage collector, forcing it to run at the end of the current frame (step). It is worth noting that the garbage collector does not need to be active for this to work.

</details>

[Карточка темы](../Темы/Garbage_Collection.md#p-5d91e934276f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_collect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_collect.htm)

## gc_enable

`gc_enable(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно включить или отключить автоматический менеджер памяти. Назвать функцию true, как это позволяет аргумент, и использовать false отключает её (не рекомендуется). Она включена по умолчанию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | включить (true) или отключить (false) автоматический менеджер памяти. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable the garbage collector. Calling the function with true as the argument enables it and using false disables it (not recommended). It is enabled by default.

`enable` — enable (true) or disable (false) the garbage collector.

</details>

[Карточка темы](../Темы/Garbage_Collection.md#p-6815b1944756) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_enable.htm)

## gc_get_stats

`gc_get_stats()` → `Struct.GCStats`

**Статус** — Pure=`true`.

С помощью функции можно получить информацию о текущем состоянии автоматического управления памятью.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve information about the current state of the garbage collector.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на целевой платформе HTML5 сбор мусора осуществляется двигателем JavaScript, и поэтому переменные участников в вышеназванном struct будут содержать 0, если эта функция будет использоваться на этой платформе.
- При использовании этой функции просьба иметь в виду, что информация, полученная по объектам, обновляется только после завершения обработки полного поколения, которая может потребовать нескольких рамок в зависимости от сроков (более подробную информацию о сроках построения).

[Карточка темы](../Темы/Garbage_Collection.md#p-1d44ed5378a3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_stats.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_stats.htm)

## gc_get_target_frame_time

`gc_get_target_frame_time()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущее целевое значение рам для автоматического менеджера памяти. Значение возвращено в микросекундах (где 1 000 000 микросекунд равняется одной секунде), а целевое время по умолчанию равно 100 микросекундам. Если вы хотите изменить это значение, вы должны использовать функцию gc_target_frame_time().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the current target frame value for the garbage collector. The value returned is in microseconds (where 1,000,000 microseconds equals one second) and the default target frame time is 100 microseconds. If you wish to change this value then you should use the function gc_target_frame_time().

</details>

[Карточка темы](../Темы/Garbage_Collection.md#p-e0fb13696470) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_target_frame_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_get_target_frame_time.htm)

## gc_is_enabled

`gc_is_enabled()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включен ли автоматический менеджер памяти.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if the garbage collector is enabled or not.

</details>

[Карточка темы](../Темы/Garbage_Collection.md#p-b0e943e62596) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_is_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_is_enabled.htm)

## gc_target_frame_time

`gc_target_frame_time(time)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно указать автоматическому менеджеру памяти, что она должна быть нацелена на то, чтобы потратить не больше времени, указанного в заголовке каждой рамки. Функция принимает время, указанное в микросекундах (где 1 000 000 микросекунд равняется одной секунде), и целевое время по умолчанию составляет 100 микросекунд.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `time` | `Real` | Обязательный | Целевое время - в микросекундах - что автоматический менеджер памяти должен работать каждый кадр |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can indicate to the garbage collector that it should aim to spend no more than the time specified running each frame. The function takes a time value specified in microseconds (where 1,000,000 microseconds equals one second) and the default target frame time is 100 microseconds.

`time` — The target time - in microseconds - that the garbage collector should work each frame

</details>

**Особенности применения**

- В зависимости от признака значения автоматический менеджер памяти будет работать в другом режиме:
- Просьба учесть, что это просто целевая величина, поскольку некоторые операции все еще должны осуществляться полностью в одном блоке и иногда могут занимать больше времени, чем целевой срок.
- Чтобы полностью отключить коллекционер использует функцию gc_enable.

[Карточка темы](../Темы/Garbage_Collection.md#p-ecfde031b3e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/gc_target_frame_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/gc_target_frame_time.htm)

## weak_ref_alive

`weak_ref_alive(weak_ref)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить слабую ссылку на struct, чтобы убедиться, что она все еще "жива" или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `weak_ref` | `Struct.WeakRef` | Обязательный | Слабая ссылка на struct, которую вы хотите проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the weak reference to a struct to see if it is still "alive" or not.

</details>

[Карточка темы](../Темы/Garbage_Collection.md#p-9cd04ac234bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_alive.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_alive.htm)

## weak_ref_any_alive

`weak_ref_any_alive(weak_ref, [index], [length])` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить слабую ссылку на различные строки, чтобы убедиться, что они все еще "живы" или нет. Обратите внимание, что если вы поставляете массив, где любое из значений не является слабым, функция возвратит undefined.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `weak_ref` | `Array[Struct.WeakRef]` | Обязательный | Слабая ссылка на struct, которую вы хотите проверить. |
| `index` | `Real` | Необязательный | Индекс в массиве, чтобы начать проверку |
| `length` | `Real` | Необязательный | ФАКУЛЬТАТИВНО! Количество позиций из данного индекса для проверки |

Подсказка имён компилятора — `weak_ref_any_alive(array,[index],[length])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the weak reference to various structs to see if it they are still "alive" or not. Note that if you supply an array where any of the values are not a weak references, the function will return undefined.

`weak_ref` — The weak reference to the struct you want to check.

`index` — OPTIONAL! The index into the array to start checking from

`length` — OPTIONAL! The number of positions from the given index to check

</details>

**Особенности применения**

- Обратите внимание, что в функции также используются два факультативных аргумента, когда первый позволяет вам представить первоначальный индекс в массиве для проверки, а также аргумент для определения числа позиций (длины) из этого индекса для проверки.

[Карточка темы](../Темы/Garbage_Collection.md#p-55dfd461d5e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_any_alive.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_any_alive.htm)

## weak_ref_create

`weak_ref_create(struct_to_track)` → `Struct.WeakRef`

**Статус** — Pure=`false`.

С помощью функции можно проверить слабую ссылку на struct, чтобы убедиться, что она все еще "жива" или нет. Обратите внимание, что если вы предлагаете значение, которое не является слабым, то функция возвратит undefined.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `struct_to_track` | `Struct` | Обязательный | struct, которые вы хотите создать слабое название для |

Подсказка имён компилятора — `weak_ref_create(thing_to_track)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check the weak reference to a struct to see if it is still "alive" or not. Note that if you supply a value that is not a weak reference, the function will return undefined.

`struct_to_track` — The struct that you want to create a weak reference for

</details>

[Карточка темы](../Темы/Garbage_Collection.md#p-d7db5df091ae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Garbage_Collection/weak_ref_create.htm)
