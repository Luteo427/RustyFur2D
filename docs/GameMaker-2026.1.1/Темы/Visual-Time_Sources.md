# Visual / Time Sources

[Все разделы](../Темы.md)

<a id="p-2eb0cda0ae53"></a>

## BPM to Seconds

Это действие принимает значение бит-в-мину, и возвращает длину каждого удара за секунды.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Value | — | Значение бит-в-мин. |
| Target | — | переменная для хранения возвратного значения секунды на бьiт |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

Это может быть использовано при создании источника времени для использования значения РПБ для источника времени.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/BPM_to_Seconds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/BPM_to_Seconds.htm)

<a id="p-e94864fd49f6"></a>

## Create Time Source

Это действие создает новый Источник времени и хранит его в переменной. Прочитайте источники времени для обзора.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Target | — | Вариация, в которой будет храниться новый источник времени |
| Parent | — | Источник времени: либо встроенный источник времени, либо обычай. |
| Period | — | Продолжительность источника времени, сколько времени нужно для его истечения |
| Units | — | Единицы измерения, указанные в (секции или рамки) |
| Callback | — | Метод или функция сценария звонить по истечении срока действия источника времени |
| Arguments | — | Интервал, содержащий аргументы для передачи функции вызова |
| Repetitions | — | Сколько раз источник времени должен работать в целом, или -1 для бесконечного повторения |
| Expiry Type | — | Тип истечения срока действия источника времени |

Это основано на функции time_source_create().

Вы должны использовать Источник времени для активации источника времени после его создания.

Вы должны уничтожить Источник времени, используя Источник времени Уничтожить, когда он вам больше не нужен.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Create_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Create_Time_Source.htm)

<a id="p-39c20a4b667d"></a>

## Destroy Time Source

Это действие разрушает данный Источник времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для уничтожения |

Нельзя уничтожить Источник времени, если у него есть дети.

Это проверяет, существует ли Источник времени, и если есть, то он уничтожает его.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Destroy_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Destroy_Time_Source.htm)

<a id="p-7ff35c03c280"></a>

## Get Children

Это действие возвращает массив, содержащий все детские источники времени для данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для детей |
| Target | — | Параметры для хранения массива |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

Полученный массив хранится в переменной цели.

Это позволяет детям получить источник времени и петлю через массив, чтобы уничтожить каждый источник времени ребенка.

В конце концов он уничтожает родительский Источник времени.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Children.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Children.htm)

<a id="p-d8c5acb5b012"></a>

## Get Parent

Это действие получает источник времени для данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени, чтобы получить родитель |
| Target | — | Вариация для хранения исходного источника времени |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

Возвращенное значение может быть идентификатором индивидуального источника времени или одного из встроенных источников времени в зависимости от того, как был создан данный источник времени.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Parent.htm)

<a id="p-74e9c5739c25"></a>

## Get Period

Для данного источника времени этот срок составляет более продолжительный период.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для получения периода |
| Target | — | переменная для хранения возвратной стоимости |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Period.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Period.htm)

<a id="p-294136bfa4df"></a>

## Get Reps Completed

Это действие позволяет получить количество повторений, которые этот источник времени закончил с момента его последнего перезапуска.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для получения заполненных сообщений |
| Target | — | переменная для хранения возвратной стоимости |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Reps_Completed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Reps_Completed.htm)

<a id="p-f6579d08cbf5"></a>

## Get Reps Remaining

Это действие получает количество повторений, которые оставил источник времени, пока он не прекратится.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для получения остальных представителей |
| Target | — | переменная для хранения возвратной стоимости |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Reps_Remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Reps_Remaining.htm)

<a id="p-37ff961f9f1e"></a>

## Get State

Это действие получает статус данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для получения статуса |
| Target | — | Изменчивость для хранения состояния |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_State.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_State.htm)

<a id="p-5bf19f573690"></a>

## Get Time Remaining

Это действие позволяет истечь время, оставшееся для данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для получения оставшегося времени |
| Target | — | переменная для хранения возвратной стоимости |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Time_Remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Time_Remaining.htm)

<a id="p-c0a8263ffa3f"></a>

## Get Units

Это действие позволяет получить тип единиц, используемых для данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для получения единиц |
| Target | — | переменная для хранения возвратной стоимости |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Units.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Get_Units.htm)

<a id="p-8af0bf185c29"></a>

## If Time Source Exists

Это действие позволяет вам контролировать другие действия, исходя из того, существует ли источник времени или нет.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для проверки |
| Not | — | Использовать это для осуществления связанных действий, если Источник времени отсутствует |

Это проверяет, существует ли Источник времени, и если есть, то он уничтожает его.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_Exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_Exists.htm)

<a id="p-03eb7d34bf39"></a>

## If Time Source Parent

Это действие позволяет вам контролировать другие действия, основанные на родстве данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для проверки родителя |
| Not | — | Включите это для изменения состояния |
| Parent | — | ID источника времени для сопоставления с материнской единицей ранее указанного источника времени |

Он проверяет, является ли Источник времени, указанный в "Parent" (или не является) родителем источника времени, указанного в "Time Source".

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_Parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_Parent.htm)

<a id="p-ade94dae8637"></a>

## If Time Source State

Это действие позволяет вам контролировать другие действия, основанные на состоянии данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для проверки состояния |
| Not | — | Включите это для изменения состояния |
| State | — | Государство источника времени |

Он проверяет, является ли "Статут времени Константа", приведенный в "Статуте" (или нет), состоянием Источника времени, приведённым в "Среднем времени".

Этот кодный блок в идеале будет запущен в Key Press.

Он проверяет, является ли состояние источника времени "активным", и в этом случае он делает паузу на источник времени.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_State.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_State.htm)

<a id="p-9feb25c5a881"></a>

## If Time Source Units

Это действие позволяет вам контролировать другие действия на основе единичного типа данного источника времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для проверки состояния |
| Not | — | Включите это для изменения состояния |
| Units | — | Группа источников времени |

Он проверяет, является ли единение источника времени, указанное в "единицах", (или нет) типом единицы источника времени, указанным в "Среднеземном Источнике".

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_Units.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/If_Time_Source_Units.htm)

<a id="p-c74b1f2ee593"></a>

## Pause Time Source

Это действие делает паузу на источник времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для остановки |

Вы можете возобновить его позже с помощью Источника времени &amp;quot; Начало &amp;quot; .

Этот кодный блок в идеале будет запущен в Key Press.

Он проверяет, является ли состояние источника времени "активным", и в этом случае он делает паузу на источник времени.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Pause_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Pause_Time_Source.htm)

<a id="p-4f119725704a"></a>

## Reconfigure Time Source

Это действие позволяет вам изменить настройки существующего источника времени, указанного в поле "Time Source".

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для изменения конфигурации |
| Period | — | Продолжительность источника времени, сколько времени нужно для его истечения |
| Units | — | Единицы измерения, указанные в (секции или рамки) |
| Callback | — | Метод звонка, когда истекает источник времени |
| Arguments | — | ТАБЛИЦА, содержащая аргументы для передачи функции вызова |
| Repetitions | — | ФАКУЛЬТАТИВНОЕ, сколько раз источник времени должен работать в целом или -1 для бесконечного повторения |
| Expiry Type | — | Тип истечения срока действия источника времени |

Здесь подаются те же параметры, что и в Create источник времени, за исключением родителя.

Он перезагрузит и отключит Источник времени, так что вам придется начать снова.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Reconfigure_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Reconfigure_Time_Source.htm)

<a id="p-f7b2f72051e0"></a>

## Reset Time Source

Это действие перезапускает данный Источник времени. Позже его можно начать вручную.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для перезагрузки |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Reset_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Reset_Time_Source.htm)

<a id="p-e2abff112d66"></a>

## Resume Time Source

Этот проект, который был проведен с использованием Papuse Time Source, должен был быть приостановлен.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для остановки |

Этот кодный блок в идеале будет запущен в Key Press.

Он проверяет, является ли состояние источника времени "активным", и в этом случае он делает паузу на источник времени.

Однако, если государство "запущено", оно возобновляет Источник времени.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Resume_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Resume_Time_Source.htm)

<a id="p-2661e3800e03"></a>

## Seconds to BPM

Это действие занимает длину бита за секунды и возвращает значение бит-в-мину.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Value | — | Значение секунды на бьiт |
| Target | — | Параметры для хранения возвратного ритма в минуту |
| Temp | — | Следует ли создавать переменную в качестве временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Seconds_to_BPM.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Seconds_to_BPM.htm)

<a id="p-c25e70881c0d"></a>

## Start Time Source

Это действие используется для запуска источника времени после его создания, остановки или остановки.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | Идентификатор источника времени для начала |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Start_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Start_Time_Source.htm)

<a id="p-3e5edf4e17d8"></a>

## Stop Time Source

Это действие останавливает источник времени. Позже его можно начать вручную.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Time Source | — | ID источника времени для остановки |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Stop_Time_Source.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Stop_Time_Source.htm)

<a id="p-80521a29af29"></a>

## Time Source Actions

На этой странице перечислены GML Visual действия, имеющиеся для источников времени.

В отношении источников времени в GML Visual году можно принять следующие меры:

Для пересчета сроков предусматриваются следующие меры:

При принятии решений с использованием источников времени используются следующие константы:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Time_Sources_%28GML_Visual%29.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Time_Sources/Time_Sources_%28GML_Visual%29.htm)
