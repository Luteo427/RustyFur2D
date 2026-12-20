# Time Sources

[Все разделы](../Темы.md)

<a id="p-d4a1b700eba5"></a>

## Built-In Time Sources

Для своего конкретного источника времени вы можете использовать Global Time Source или Game Time Source как родителя. Оба источника времени доступны во всем мире.

Разделы страницы — Order, States.

Global Time Source работает вне основной игре, а Game Time Source — в рамках игровой петли.

Выбор между Global/Game не влияет на то, влияют ли источники времени на рамку игры; это будет зависеть от используемого вами устройства.

Источники времени, наследуемые из Global Time Source, обрабатываются до Game Time Source.

ПРИМЕЧАНИЕ Более подробную информацию см. в &amp;quot; Указе о событиях &amp;quot; .

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/Built_In_Time_Sources.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/Built_In_Time_Sources.htm)

<a id="p-b569055608e5"></a>

## Time Source Expiry Types

Источники времени, использующие секунды в качестве единицы, не всегда могут истечь на рамке игры. Они могут истечь после обработки рамки игры, но до того, как новая рамка сможет начать обработку.

Однако, ответный звонок для источника времени может быть запущен только на игровой рамке, так что срок действия источника времени контролируется, когда он работает, на случай, если он заканчивается в середине двух рам.

При использовании time_source_expire_nearest ответный сигнал для источника времени будет направлен на раму, которая ближе всего к сроку его действия, которая может быть рамкой перед ним или рамой после него.

При использовании time_source_expire_after ответный сигнал для источника времени всегда будет работать на кадре после истечения срока его действия.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/Time_Source_Expiry_Types.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/Time_Source_Expiry_Types.htm)

<a id="p-cf3e8286bf25"></a>

## Time Source States

Источник времени может иметь состояние, которое может быть любой из констант выше. По умолчанию для вновь созданного Источника времени time_source_state_initial.

Состояние может быть изменено с помощью time_source_start(), time_source_stop() и time_source_pause().

Состояние источника времени возвращается с использованием time_source_get_state().

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/Time_Source_States.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/Time_Source_States.htm)

<a id="p-5a28a6ea9962"></a>

## Time Source Units

Эти константы используются в time_source_create() и time_source_reconfigure() для установки единиц, используемых для периода источника времени, и возвращаются на time_source_get_units().

Если вы используете секунды, ваш Источник времени будет работать независимо от рамки игры.

Если вы используете рамки, ваш Источник времени будет зависеть от рамки игры.

Вы также можете использовать BPM (beats-per-mine) как единицу, позвонив time_bpm_to_seconds(), чтобы преобразовать ваше значение BPM в период в секунды, а затем используя time_source_units_seconds в качестве единицы.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/Time_Source_Units.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/Time_Source_Units.htm)

<a id="p-4e9e927b2a83"></a>

## Time Sources

"Time Source" — это специально созданный таймер. Он работает в течение определенного периода времени, и в конце он истекает.

Разделы страницы — How to Use Time Sources?, Built-In Time Sources, Simple Timers, Function List, Constants.

Источник времени (TS) может звонить по заказу ("задний вызов") в срок.

Также он может повторять определенное количество раз или навсегда.

Create и запустить источник времени, который называет заказный метод:

Несмотря на то, что источники времени могут истечь в любой момент, GameMaker будет «знать» об этом только тогда, когда источники времени будут обновлены/задержаны», что происходит между Begin Step и Step событиями для всех источников времени. В данный момент функции обратной связи будут также выполняться для тех источников времени, срок действия которых истек или истекает (в зависимости от их типа).

ПРИМЕЧАНИЕ Вы не можете использовать функции источника времени с идентификаторами источника времени, используемыми для этих функций. Дополнительная информация приведена в документе call_later.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/Time_Sources.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/Time_Sources.htm)

<a id="p-72016a8ec0f2"></a>

## call_cancel

Эта функция отменяет функцию обратного вызова, которая была начата ранее на call_later.

[Сигнатура и параметры call_cancel](../API/Time_Sources.md#call_cancel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/call_cancel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/call_cancel.htm)

<a id="p-4aaf18aa606f"></a>

## call_later

Эта функция инициирует функцию обратной связи после указанного времени или через определенный интервал. Она делает это, создавая источник времени (см. источники времени).

[Сигнатура и параметры call_later](../API/Time_Sources.md#call_later)

Разделы страницы — Period, Unit, Callback, Loop.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/call_later.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/call_later.htm)

<a id="p-5183a97ddfec"></a>

## time_bpm_to_seconds

Эта функция принимает значение бит-в-мин. и возвращает длину каждого бита в секунды.

[Сигнатура и параметры time_bpm_to_seconds](../API/Time_Sources.md#time_bpm_to_seconds)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_bpm_to_seconds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_bpm_to_seconds.htm)

<a id="p-b89d7cffee45"></a>

## time_seconds_to_bpm

Эта функция берет длину бита в секундах и возвращает значение бит-в-мину.

[Сигнатура и параметры time_seconds_to_bpm](../API/Time_Sources.md#time_seconds_to_bpm)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_seconds_to_bpm.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_seconds_to_bpm.htm)

<a id="p-baa3e96daabe"></a>

## time_source_create

Эта функция создает новый Источник времени. Прочитайте источники времени для обзора.

[Сигнатура и параметры time_source_create](../API/Time_Sources.md#time_source_create)

Разделы страницы — Parent Time Source, Period, Unit, Callback &amp; Args, Repetitions, Expiry Type.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_create.htm)

<a id="p-9cbd35097f0e"></a>

## time_source_destroy

Эта функция уничтожит указанный Источник времени. Вы можете факультативно указать, следует ли также исключить все детские источники времени под ним.

[Сигнатура и параметры time_source_destroy](../API/Time_Sources.md#time_source_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_destroy.htm)

<a id="p-19ade65f7975"></a>

## time_source_exists

Эта функция возвращает, содержит ли указанная переменная источник времени.

[Сигнатура и параметры time_source_exists](../API/Time_Sources.md#time_source_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_exists.htm)

<a id="p-0c7f3b97af10"></a>

## time_source_get_children

Для данного источника времени эта функция возвращает массив, содержащий идентификаторы его детей.

[Сигнатура и параметры time_source_get_children](../API/Time_Sources.md#time_source_get_children)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_children.htm)

<a id="p-f8a63550dc2e"></a>

## time_source_get_parent

Эта функция возвращает Источник времени данного источника времени.

[Сигнатура и параметры time_source_get_parent](../API/Time_Sources.md#time_source_get_parent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_parent.htm)

<a id="p-81be0413056f"></a>

## time_source_get_period

Эта функция возвращает значение периода, установленное для данного источника времени.

[Сигнатура и параметры time_source_get_period](../API/Time_Sources.md#time_source_get_period)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_period.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_period.htm)

<a id="p-8fa2236af542"></a>

## time_source_get_reps_completed

Эта функция возвращает количество повторений, которые закончил источник времени с момента последнего перезапуска. Это число раз, когда он истек и выполнил свой метод обратной связи.

[Сигнатура и параметры time_source_get_reps_completed](../API/Time_Sources.md#time_source_get_reps_completed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_completed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_completed.htm)

<a id="p-bcf1b0274fb0"></a>

## time_source_get_reps_remaining

Эта функция возвращает количество повторений, которые оставил источник времени до полной остановки.

[Сигнатура и параметры time_source_get_reps_remaining](../API/Time_Sources.md#time_source_get_reps_remaining)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_reps_remaining.htm)

<a id="p-862beb1a2548"></a>

## time_source_get_state

Эта функция возвращает состояние данного источника времени.

[Сигнатура и параметры time_source_get_state](../API/Time_Sources.md#time_source_get_state)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_state.htm)

<a id="p-d97babbba3ff"></a>

## time_source_get_time_remaining

Эта функция возвращает время, оставшееся до истечения срока действия данного источника времени, и выполняет свой метод обратной связи.

[Сигнатура и параметры time_source_get_time_remaining](../API/Time_Sources.md#time_source_get_time_remaining)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_time_remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_time_remaining.htm)

<a id="p-54e39b9b3c85"></a>

## time_source_get_units

Эта функция возвращает единицы, установленные для данного источника времени. Значение периода для источника времени выражается в этих единицах.

[Сигнатура и параметры time_source_get_units](../API/Time_Sources.md#time_source_get_units)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_units.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_get_units.htm)

<a id="p-194073848651"></a>

## time_source_pause

Эта функция задерживает источник времени. Источник времени должен быть активен, когда эта функция называется.

[Сигнатура и параметры time_source_pause](../API/Time_Sources.md#time_source_pause)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_pause.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_pause.htm)

<a id="p-f23baae0132e"></a>

## time_source_reconfigure

Эта функция используется для изменения основных свойств источника времени, не создавая совершенно нового.

[Сигнатура и параметры time_source_reconfigure](../API/Time_Sources.md#time_source_reconfigure)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_reconfigure.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_reconfigure.htm)

<a id="p-d7add053ffd9"></a>

## time_source_reset

Эта функция перезапускает источник времени, перестраивая его таймер и информацию о повторении.

[Сигнатура и параметры time_source_reset](../API/Time_Sources.md#time_source_reset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_reset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_reset.htm)

<a id="p-27561f555d2d"></a>

## time_source_resume

Эта функция возобновляет данный Источник времени и его детей. Данный Источник времени должен был быть ранее приостановлен с использованием time_source_pause().

[Сигнатура и параметры time_source_resume](../API/Time_Sources.md#time_source_resume)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_resume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_resume.htm)

<a id="p-58892a06ae9b"></a>

## time_source_start

Эта функция начинается с данного источника времени, изменяя его состояние до time_source_state_active.

[Сигнатура и параметры time_source_start](../API/Time_Sources.md#time_source_start)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_start.htm)

<a id="p-b43665f2ac1d"></a>

## time_source_stop

Эта функция останавливает указанный Источник времени и перезапускает его таймер. Вы не можете остановить источник времени, который либо не начал, либо находится в законченном состоянии.

[Сигнатура и параметры time_source_stop](../API/Time_Sources.md#time_source_stop)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Time_Sources/time_source_stop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Time_Sources/time_source_stop.htm)
