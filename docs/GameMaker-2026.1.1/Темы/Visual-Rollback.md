# Visual / Rollback

[Все разделы](../Темы.md)

<a id="p-22d2a24595b5"></a>

## Create Rollback Game

**Архив.** Rollback удалён в версии 2026.1. Это действие создает новую многопользовательскую игру. Для начала игры нужно количество игроков, которые должны быть подключены, и факультативно позволяет вам отключить Sync Test.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Count of players | — | Количество игроков, которые должны быть подключены к игре, чтобы начать. |
| Sync test | — | Указывает, следует ли включить синхоидное испытание и можно ли его использовать по умолчанию. |
| Region | — | В нем указывается регион, где будет создана виртуальная комната. |

Когда сверкает с Sync, система ждёт, когда к ней присоединится определенное количество игроков, прежде чем начать игру.

В настоящее время в одной игре можно играть до 4 игроков.

TIP Вы можете факультативно заставить игру начать до того, как все игроки присоединятся к ней, запуская Start Game.

ПРЕДУПРЕЖДЕНИЕ: В этом действии не рекомендуется устанавливать по умолчанию область, если только вы не позволите игроку выбрать ее через меню.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Create_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Create_Game.htm)

<a id="p-e5572606c1c3"></a>

## Define Input (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Эта функция используется для определения заказных входных данных для всех игроков. Она принимает пару входных/вводимых данных, где вход является названием входных данных, а значение — привязкой к вводимых константе.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Input | — | Название входных данных для определения |
| Value | — | Константа ввода (см. |

Чтобы узнать, как отбирать заказные вводные данные, смотрите таможню контроля.

В случае использования эта функция должна выполняться до момента присоединения/создания.

Найдите случайный пример. Вышеупомянутое действие определяет входной огонь, левый, правый, вверх и вниз для всех игроков.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Input.htm)

<a id="p-af02930f27ef"></a>

## Define Input Frame Delay (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие определяет фиксированную задержку в работе локальных игроков.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Delay | — | Значение задержки при использовании |

По умолчанию, ваша игра будет использовать адаптивную задержку ввода, которая основана на запоздалости между игроками.

Это не рекомендуется менять, если только ты не знаешь, что делаешь.

Указанный показатель задержки должен соответствовать количеству кадров.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Input_Frame_Delay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Input_Frame_Delay.htm)

<a id="p-440edaaeb508"></a>

## Define Mock Input (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие может быть использовано во время синхоза для выделения временного ввода "мока" для указанного игрока. Это блокирует органы управления, определенные для игрока, и любой случайный ввод из синца теста.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Player ID | — | Номер игрока, который получает этот имитационный набор ввода |
| Input | — | Название входных данных для определения |
| Value | — | Константа ввода (см. |

Найдите случайный пример. Вышеупомянутое действие определяет имитирующий входной огонь, левый, правый, вверх и вниз для игрока 1.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Mock_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Mock_Input.htm)

<a id="p-1d507ae5d2dc"></a>

## Define Player (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие говорит системе Rollback объект, который должен быть использован для игроков. Это факультативно, и когда она используется, система автоматически создаст объект-образцы для игроков, которые соединяют, и уничтожит объект-образцы для игроков, которые разъединяют.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Object | — | Объект, который будет использоваться для шаблонов игрока |
| Layer | — | ФАКУЛЬТАТИВНО Название слоя, в котором будут создаваться примеры объекта игрока. &amp;quot; Объекты &amp;quot; по умолчанию (когда значение не указано). |

Вы можете указать слой, где будут созданы объекты игрока.

Информацию о создании игры с этой функцией или без нее см. в Oпределении объекта игрока.

В случае использования эта функция должна выполняться до присоединения/начала действия.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Player.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Define_Player.htm)

<a id="p-8f3ddedc0993"></a>

## Display Events (Rollback)

**Архив.** Rollback удалён в версии 2026.1. По умолчанию, когда вы запускаете игру, вы видите отладочные сообщения в верхнем левом углу вашей игры, демонстрируя события с участием нескольких игроков. Вы можете отключить или перезапустить эти сообщения с помощью этого действия.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Enable | — | Включить или отключить дисплей события |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Display_Events.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Display_Events.htm)

<a id="p-127f96751653"></a>

## Get Rollback Info

**Архив.** Rollback удалён в версии 2026.1. Эта функция возвращает struct, содержащий информацию о игроке. Она должна использоваться только при управлении объектами игрока вручную.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Player ID | — | Идентификатор игрока, чтобы получить информацию |
| Target | — | Изменчивость, в которой должен храниться возвращенный struct |

Информацию о содержимом возвращенной строки см.: verback_get_info

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Get_Info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Get_Info.htm)

<a id="p-ce4441800987"></a>

## Get Input (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие возвращает struct, содержащий входные значения для игрока. Он использует факультативный аргумент, указывающий ID игрока, для которого вводимые значения будут возвращены.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Player ID | — | Идентификатор игрока для получения ввода |
| Target | — | Изменчивость, в которой должен храниться возвращенный struct |

Рекомендуется использовать Fif Key Down (Rollback), If Key Pressed (Rollback) и If Key Up (Rollback) для проверки входных данных в мультиплейере.

При использовании в примере объекта игрока, который был создан фирмой Player Player (Rollback), вам не нужно указывать идентификатор игрока, так что вы можете просто указать player_id.

При использовании в любом другом случае объекта, или в случае объекта игрока, который был создан вручную, вы должны указать идентификатор игрока.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Get_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Get_Input.htm)

<a id="p-14ca88b5ac94"></a>

## Get Player Prefs (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие получает преференции, установленные для данного идентификатора игрока, и применяет их к переменной "Целевой".

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Player ID | — | ФАКУЛЬТАТИВНЫЙ ИД игрока, которому возвращены предпочтения. |
| Target | — | Параметры, где будут храниться предпочтения игрока |

Если идентификатор игрока не указан, то действие должно быть названо внутри примера объекта игрока, и в этом случае предпочтения для этого игрока будут возвращены.

Вы также можете воспользоваться параметром объекта player_prefs.

Это действие возвращает последние предпочтения, которые были синхронизированы для данного игрока, так что установление предпочтений не будет немедленно обновлять преференции, которые эта функция возвращает.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Get_Player_Prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Get_Player_Prefs.htm)

<a id="p-b4450f785318"></a>

## If Key Down (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие проверяет, имеется ли данный вход для текущего игрока.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Input | — | Название ввода для проверки |
| Not | — | Проверить, не удерживается ли входная информация |

Он позволяет вам прикреплять действия справа, которые работают только тогда, когда найдена указанная информация.

Найти случайный пример числа Вышеупомянутые действия перемещают игрока влево или вправо в зависимости от входа.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Key_Down_%28Rollback%29.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Key_Down_%28Rollback%29.htm)

<a id="p-cf7a6e9b9999"></a>

## If Key Pressed (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие проверяет, был ли данный вход только что нажат на текущего игрока.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Input | — | Название ввода для проверки |
| Not | — | Проверить, не было ли это нажатием на вход |

Он позволяет вам прикреплять действия справа, которые работают только тогда, когда найдена указанная информация.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Key_Pressed_%28Rollback%29.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Key_Pressed_%28Rollback%29.htm)

<a id="p-38eea36c2983"></a>

## If Key Up (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Этот акт проверяет, был ли данный ввод только что выпущен для текущего игрока.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Input | — | Название ввода для проверки |
| Not | — | Проверить, не было ли ввода выпущено |

Он позволяет вам прикреплять действия справа, которые работают только тогда, когда найдена указанная информация.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Key_Up_%28Rollback%29.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Key_Up_%28Rollback%29.htm)

<a id="p-9a1c3ed6dad2"></a>

## If Rollback Event Fired

**Архив.** Rollback удалён в версии 2026.1. Это действие используется в событии "Во время разворота", чтобы проверить, какое событие было снято.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Event | — | Проверьте поворот |
| Not | — | Проверить, не было ли это событие произведено (значит, что для всех других случаев стрельба будет составлять true) |

Он позволяет вам прикреплять действия справа, которые движутся только после того, как было произведено увольнение.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Rollback_Event_Fired.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/If_Rollback_Event_Fired.htm)

<a id="p-8ec3b174ac79"></a>

## Join Rollback Game

**Архив.** Rollback удалён в версии 2026.1. Это действие пытается присоединиться к игре. Вы должны быть на URL, который содержит идентификатор виртуальной комнаты для присоединения.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Not | — | Если не будет скреплена комната, то это приведет к любым прилагательным действиям. |

Если будет скреплено помещение, то будут предприняты любые действия, связанные с этим действием.

Когда новый игрок вступает в игру, в которой вы уже присутствуете, происходит событие Rollback.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Join_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Join_Game.htm)

<a id="p-51f13ecec928"></a>

## Leave Rollback Game

**Архив.** Rollback удалён в версии 2026.1. Это действие оставляет игру, которая в настоящее время продолжается.

Разделы страницы — Action Syntax.

Когда игрок покидает игру, в которой вы присутствуете, происходит событие Rollback.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Leave_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Leave_Game.htm)

<a id="p-e7950a697f2d"></a>

## Rollback Multiplayer Actions

**Архив.** Rollback удалён в версии 2026.1. Для создания многопользовательских игр используют систему Rollback GameMaker.

Для мультиплеера &amp;quot; Rollback &amp;quot; предусмотрены следующие меры:

Вводные данные см.: Rollback Multilipleer Список переменных, используемых в системе Rollback, см.: Rollback Modiums

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Rollback_Actions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Rollback_Actions.htm)

<a id="p-e45d54a384c4"></a>

## Send Message (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие используется для отправки струн-сообщения другим игрокам.

**Команды и элементы**

- **How to Use?** — Это мероприятие должно использоваться на местном уровне, и поэтому оно будет осуществляться в результате местных затрат, а не вводимых ресурсов.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Message | — | Сообщение, которое нужно послать, как нитка. |
| To | — | ФАКУЛЬТАТИВНЫЙ ID игрока, которому будет отправлено сообщение. |

Вы указываете строку для отправки, с максимальным размером 128 байтов.

Когда второй аргумент не указан, сообщение направляется всем игрокам, включая отправителя.

Вы можете указать имя игрока во втором аргументе, который будет получать сообщение.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Send_Message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Send_Message.htm)

<a id="p-02cb47cbfe56"></a>

## Set Player Prefs (Rollback)

**Архив.** Rollback удалён в версии 2026.1. После разрешительных предпочтений это действие используется для установления предпочтений для местного игрока. Это означает, что функция должна опираться на местные вводимые данные, а не на данные, полученные в процессе &amp;quot; Коллбэка &amp;quot; .

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Prefs | — | Предпочтения, которые нужно установить для местного игрока. |

Предпочтения могут быть любого рода.

Когда любой игрок устанавливает свои предпочтения, каждый в игре получает "Rollback" событие.

Если используется, эта функция должна быть включена до начала игры.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Set_Player_Prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Set_Player_Prefs.htm)

<a id="p-74112f52d8ec"></a>

## Start Rollback Game

**Архив.** Rollback удалён в версии 2026.1. Это действие заставляет текущую многопользовательскую игру начать, прежде чем все игроки присоединятся. Вы должны сначала создать многопользовательскую игру с использованием Create Rollback Game.

Разделы страницы — Action Syntax.

Обычно система ждёт, пока все игроки присоединятся к ней, прежде чем автоматически начать игру.

Вы можете позвонить в Manual Start, чтобы заставить Rollback ждать этого звонка даже после того, как все игроки присоединятся.

Проведение этого мероприятия приведет к началу работы.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Start_Game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Start_Game.htm)

<a id="p-426db46926b4"></a>

## Sync On Frame (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Эти действия проверяют, синхронизированы ли все игроки в текущей системе, что означает, что их состояние основано не на прогнозах, а на фактических данных, полученных от них. В таком случае, он возвращает true.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Target | — | переменная, в которой хранится возвращенное значение (true или false) |

Если игроки не синхронизированы на текущей рамке, он возвращает false и пытается синхронизировать всех игроков.

Попытка синхронизировать игроков с этим действием может вызвать замерзание.

Вместо этого используй его как манёвр.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Sync_On_Frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Sync_On_Frame.htm)

<a id="p-5007df43ce70"></a>

## Use Manual Start (Rollback)

**Архив.** Rollback удалён в версии 2026.1. По умолчанию, игра с несколькими игроками автоматически начинается, когда все игроки присоединяются.

Разделы страницы — Action Syntax.

Назвать это действие отключает это поведение, так что игра ждёт вас, чтобы начать это вручную.

В случае использования эта мера должна осуществляться до присоединения/создания.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Use_Manual_Start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Use_Manual_Start.htm)

<a id="p-d605c5a3b8d6"></a>

## Use Player Prefs (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Это действие позволяет игрокам преференции и позволяет вам устанавливать стандартные предпочтения для всех игроков.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Default Prefs | — | ФАКУЛЬТАТИВНОЕ ПРЕДпочтение для всех игроков. |

Предпочтения по умолчанию могут быть любого типа.

Запустить это действие отключит автозапуск, так что вам нужно начать игру вручную.

В случае использования эта мера должна осуществляться до присоединения/создания.

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Use_Player_Prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Use_Player_Prefs.htm)

<a id="p-55f01d0825c9"></a>

## Use Random Input (Rollback)

**Архив.** Rollback удалён в версии 2026.1. Когда вы играете в игру с использованием Sync Test, все «дистанты» получают случайные значения для их определенных входных данных в качестве основного способа тестирования. Вы можете отключить или изменить это поведение с помощью этого действия.

Разделы страницы — Action Syntax.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| Enabled | — | Введите или отключите случайный ввод для дистанционных игроков во время тестирования |

[Руководство](https://manual.gamemaker.io/lts/en/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Use_Random_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Drag_And_Drop/Drag_And_Drop_Reference/Rollback/Use_Random_Input.htm)
