# Visual / Audio

[Все разделы](../Темы.md)

<a id="p-a8cfe2b1b22a"></a>

## Audio Actions

GameMaker имеет полный звуковой двигатель, основанный на форматах звука *.ogg, *.mp3 и *.wav. Звуки этих типов, добавленные в IDE, затем могут использоваться в вашей игре с использованием основных аудиодействий, указанных ниже.

Аудиовизуальная библиотека имеет следующие виды деятельности:

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Audio_Actions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Audio_Actions.htm)

<a id="p-05422a7502c2"></a>

## Get Audio Length

Это действие может быть использовано для извлечения длины звука в вашей игре. Вы поставляете звуковой ресурс для получения длины и целевой переменной для возврата значения тоже (или вы можете указать цель как переменную температуры, чтобы действие создает переменную для использования до конца события или сценария).

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс, необходимый для получения длины |
| Target | — | Целевая переменная для хранения обратной стоимости |

Пример Аудио Длина Код действия выше получает длину воспроизведения данного звукового ресурса и хранит его во временной местной переменной.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Length.htm)

<a id="p-02704a582efa"></a>

## Get Audio Loop End

Это действие получает конечное положение цикла данного звука и хранит его в переменной.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой актив или звуковой звук |
| Target | — | Название переменной, в которой хранится конец цикла |
| Temp | — | Должна ли переменная цели быть временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Loop_End.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Loop_End.htm)

<a id="p-906651763c55"></a>

## Get Audio Loop Start

Это действие используется для получения начальной точки цикла звука.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Здоровый ресурс |
| Target | — | Название переменной, в которой хранится состояние |
| Temp | — | Следует ли использовать переменную целевые показатели в качестве временной переменной (указать туман) |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Loop_Start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Loop_Start.htm)

<a id="p-f580dfb94306"></a>

## Get Audio Loop State

Это действие используется для получения состояния цикла звука. Вы подаете звук, сыгранный с Play Audio и целевые переменные, в которых хранится результат.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звук которого для получения состояния цикла |
| Target | — | Название переменной, в которой хранится состояние |
| Temp | — | Должна ли переменная цели быть временной переменной |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Loop_State.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Loop_State.htm)

<a id="p-b1e86ba34c4f"></a>

## Get Audio Pitch

Это действие позволит получить оттенок звукового ресурса, который вы поставляете. Относительная величина будет множителем для фактического зарегистрированного отрезка выборки, где значение 1 не является изменением.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс, чтобы получить бросок |
| Target | — | Цель для хранения возвратной скидки |

Вышеупомянутый код блока действий сначала получает поле для данного звука и хранит его во временной местной переменной.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Pitch.htm)

<a id="p-606dd437c9f5"></a>

## Get Audio Volume

Это действие возвращает объем данного звука. Вы выбираете звук от исследователя активов и даете целевую переменную для возврата значения объема (вы можете указать это как временную местную переменную).

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Здоровый ресурс для получения объема |
| Target | — | Целевая переменная для хранения возвратного объема |

Вышеупомянутый код блока действий проверяет глобальную переменную, чтобы узнать, true или false.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Audio_Volume.htm)

<a id="p-9789045898c1"></a>

## Get Master Volume

Это действие возвращает главный объем звуковой системы. Вы даете целевую переменную для возврата значения объема (вы можете указать это как временную местную переменную).

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Target | — | Целевая переменная для хранения возвратного объема |

Вышеупомянутый код блока действий проверяет глобальную переменную на предмет того, true или false.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Master_Volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Get_Master_Volume.htm)

<a id="p-ac425af80d84"></a>

## If Audio Is Paused

Это действие может быть использовано для проверки того, является ли объект любого звукового ресурса в данный момент приостановленным в вашей игре. Вы даете звуковой ресурс для проверки от Исследователя активов, и функция возвратит true, если он останавливается, и false, если нет, хотя если вы проверяете флаг "нет", то это обратно, и функция будет возвращена true, если звук не останавливается и false в противном случае.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс для проверки |

Следует отметить, что для добавления действий в блок "если" их следует сбрасывать на сторону действия, как показано ниже:

Если действия Audio Is Paused будут осуществляться сейчас, если "если" будет оцениваться до true, в то время как любые действия, сброшенные в другом месте, будут осуществляться после блока "if".

Если Audio Is Plained Пример Вышеупомянутый блок-код проверяет, не заторможен ли данный звук, и если он заглушен, то он снова его проигрывает.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/If_Audio_Is_Paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/If_Audio_Is_Paused.htm)

<a id="p-5ba43102c030"></a>

## If Audio Is Playing

Это действие может быть использовано для проверки того, играет ли объект любого звукового ресурса в настоящее время в вашей игре. Вы даете звуковой ресурс для проверки от исследователя актива, и функция возвратит true, если он играет, и false, если нет, хотя если вы проверяете флаг "нет", это обратно, и функция будет возвращена true, если звук не играет, и false иначе.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс для проверки |

Следует отметить, что для добавления действий в блок "если" их следует сбрасывать на сторону действия, как показано ниже:

Если Audio Is Play Action Actives, эти действия будут запущены, если "if" будет оцениваться до true, тогда как любые действия, которые будут сброшены в другом месте, будут осуществляться после блока "if".

Если Audio — это пример, то вышеизложенное блок-код проверяет, играет ли данный звук в настоящее время и если он есть, то это его прекращает.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/If_Audio_Is_Playing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/If_Audio_Is_Playing.htm)

<a id="p-c0f5c6bdda87"></a>

## Pause All Audio

Это действие может использоваться для остановки всех звуков, которые сейчас играют, но это не будет приостанавливать никаких звуков, которые будут воспроизведены после вызова. Вы можете начать их снова с использованием действия Повторить все звуки.

Разделы страницы — Action Syntax.

Вышеупомянутый блок-код будет проверять глобальную переменную, и если он оценит до true, то все звуки будут приостановлены, иначе они будут возобновлены.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Pause_All_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Pause_All_Audio.htm)

<a id="p-0d0143b93d0b"></a>

## Pause Audio

Это действие может использоваться для паузы выбранного звука, если он в настоящее время играет. Заметьте, если вы проиграли несколько вариантов объекта одного и того же звука, все они будут приостановлены, и это не затормозит никаких звуков, сыгранных после вызова действия.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс для остановки |

Вышеупомянутый код блока действий проверяет глобальную переменную, и если она оценивает до true, то данный звук задерживается, иначе он возобновляется.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Pause_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Pause_Audio.htm)

<a id="p-65f0210ff8af"></a>

## Play Audio

Это действие задаст данный звук. Вы выбираете звук из Исследователя активов и затем устанавливаете, хотите ли вы, чтобы звук был зациклен или нет (петляющий звук будет играть снова и снова между началом и конечными точками до остановки) настроив флаг "Loop".

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Здоровый актив, который нужно играть |
| Loop | — | Закругляться или нет (по умолчанию) |
| Target | — | Целевая переменная для хранения обратной стоимости |
| Gain | — | Стоимость множителя прибыли (по умолчанию 1). |
| Offset | — | Время (в секундах) установки начальной точки (по умолчанию 0). |
| Pitch | — | Множитель полей (по умолчанию 1). |

Кроме того, вы можете установить выигрыш, смещение (положение трека для начала игры) и поле для воспроизведения звука.

Конечная стоимость прибыли и мяча для проигрываемого звука является результатом стоимости прибыли и мяча для разумного актива.

Воспроизвести Audio Пример Вышеупомянутый блок-код проверки для кнопки мыши, и если один из них обнаружен, то проверьте глобальную переменную, чтобы убедиться, что это не true.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Play_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Play_Audio.htm)

<a id="p-e581a31767ac"></a>

## Resume All Audio

Это действие может быть использовано для возобновления всех ранее приостановленных звуков, которые были приостановлены с помощью Pause Audio или Pause All Audio. Это не повлияет на те звуки, которые не были приостановлены ранее.

Разделы страницы — Action Syntax.

Повторить все аудио-примеры. Вышеупомянутый код блока действий будет проверять глобальную переменную, и если он оценит до true, то все звуки будут приостановлены, в противном случае они будут возобновлены.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Resume_All_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Resume_All_Audio.htm)

<a id="p-809f7c20c9f2"></a>

## Resume Audio

Это действие может быть использовано для возобновления ранее приостановленного звука. Это может быть использовано на любом звуке, который был приостановлен с помощью Pause Audio или Pause All Audio, и не будет влиять на те звуки, которые не были приостановлены ранее.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс, чтобы возобновить игру |

Вышеупомянутый код блока действий будет проверять глобальную переменную, и если он оценит до true, то данный звук замедлится, иначе он будет возобновлен.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Resume_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Resume_Audio.htm)

<a id="p-2ed100ced361"></a>

## Set Audio Loop End

Это действие используется для определения конечной точки цикла звука.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой актив или пример объекта |
| Offset | — | Смещение дорожки (для конца цикла 0,0 указывает конец звука) |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Loop_End.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Loop_End.htm)

<a id="p-816b07b1eb1e"></a>

## Set Audio Loop Start

Это действие используется для установки точки начала цикла звука.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой актив или пример объекта |
| Offset | — | Смещение трассы (0,0 - начало звука) |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Loop_Start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Loop_Start.htm)

<a id="p-3567fb16129d"></a>

## Set Audio Loop State

Это действие используется для определения состояния цикла уже игрового звука, т.е.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звук, сыгранный с Play Audio, для определения состояния цикла |
| Loop | — | Прокрутить звук между началом и концом цикла или нет (true или false) |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Loop_State.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Loop_State.htm)

<a id="p-b38b6c3ceebd"></a>

## Set Audio Pitch

Это действие может быть использовано для установки звука. Вы поставляете звуковой актив с Asset Browser, и затем даете желаемую платформу, чтобы изменить его, и все другие объектные примеры звука, который вы играете, будут изменены.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Здоровый ресурс, который задаст нам планку |
| pitch | — | Подача звука (по умолчанию 1) |

Значение броска - это множитель, поскольку входное значение умножает текущую паузу на эту величину, поэтому значение по умолчанию 1 не меняется, в то время как значение менее 1 опускает бросок и больше 1 повышает бросок.

Вышеупомянутый код блока действий сначала получает поле для данного звука и хранит его во временной местной переменной.

ПРИМЕЧАНИЕ Приведенные выше зажимные значения представляют собой то, что GameMaker пытается зафиксировать диапазон, но это значение не гарантировано на всех целевых платформах. iOS, например, зажимы на (1/256-8), поэтому вам, возможно, потребуется экспериментировать на каждой целевой платформе и иметь различные версии звукового ресурса, каждый из которых предварительно переключен, если вы потребуете более высоких или низких октавных значений.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Pitch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Pitch.htm)

<a id="p-2e8c03bdfd4d"></a>

## Set Audio Position

С помощью этого действия вы можете установить звук, который можно начать с конкретного времени.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс для определения положения игры |
| Time | — | Время установки (в секундах) |

Вы даете звук, чтобы играть, и время начать, но это действие не будет играть звук для вас, оно просто установит игру для звука.

Положение устанавливается в секундах - вы можете использовать десятичные значения, и вы можете получить общую длину звука с помощью действия Get Audio Long.

Значения, выходящие за пределы звука, зажимаются до его длины.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Position.htm)

<a id="p-7cf4a18ed45f"></a>

## Set Audio Volume

С помощью этого действия вы можете установить объем данного звука. Вы выбираете звук из исследователя актива и затем устанавливаете значение объема.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Здоровый ресурс для определения объема |
| Volume | — | Новый объем звука (от 0 до 1, по умолчанию 1) |
| Time | — | Время, в течение которого объем исчезает (в миллисекундах). |

Поле "Time" контролирует, сколько времени требуется для изменения объема.

Пример звукового объема Приведенный выше код блока действий проверяет глобальную переменную на предмет того, true или false.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Audio_Volume.htm)

<a id="p-35d092242d10"></a>

## Set Master Volume

С таким действием вы можете установить объем для всей звуковой системы. Значение объема может быть от 0 (тихонько) до 1 (полный объем), и шкала линейна, так что значение 0,5 будет наполовину объемным.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Volume | — | Новый главный объем для всех звуков (от 0 до 1, по умолчанию 1) |

Включите главный объем Пример Вышеупомянутый код блока действий проверяет глобальную переменную на предмет того, true или false.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Master_Volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Set_Master_Volume.htm)

<a id="p-6156b37f2251"></a>

## Stop All Audio

Это действие может быть использовано для остановки всех аудио, которые сейчас играют (отметьте, что даже если звук будет обозначен как пауза, он будет остановлен с этой функцией и вы не сможете возобновить его позже).

Разделы страницы — Action Syntax.

Вышеупомянутый код блоков действий проверяет нажатие на кнопку мыши, и если один из них обнаружен, то проверяет глобальную переменную, чтобы убедиться, что это не true.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Stop_All_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Stop_All_Audio.htm)

<a id="p-65f4e8a8d2c3"></a>

## Stop Audio

Это действие может быть использовано для того, чтобы остановить звук от игры. Вы выбираете звук от исследователя актива, и все объектные примеры этого звука перестанут играть (так что если вы установили один и тот же звук для игры в трех различных событиях, то все они прекратятся).

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Sound | — | Звуковой ресурс, который нужно остановить |

Стоп Audio Пример Вышеупомянутый блок-код проверки кнопки мыши и если один из них обнаружен, то проверяйте глобальную переменную, чтобы убедиться, что это не true.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Stop_Audio.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Audio/Stop_Audio.htm)
