# Rollback

[Все разделы](../Темы.md)

<a id="p-b18c549c7337"></a>

## Create a Multiplayer Game

**Архив.** Rollback удалён в версии 2026.1. Эта страница позволит вам пройти через детализированные этапы создания вашей первой многоплеера игры. Для информации о системе Rollback, прочитайте "Rollback System".

Разделы страницы — Project Set-Up, Starting the Game, Moving Players, Player Locations, Online Connection, Inviting Players, Leaving a Room, Game Logic, Major Events, Further Reading.

Начинайте новый проект, и создайте спрайт для вашего объекта игрока.

Идите и поместите obj_game в комнату.

Добавить Create событие к obj_game и записать в него следующий код:

ПРИМЕЧАНИЕ, если вы используете GML Visual, используйте соответствующие действия.

ПРИМЕЧАНИЕ: В данный момент можно создавать игры только для до 4 игроков.

В левом, правом, вверху, вниз, Z, X, C, пространстве. Это указывает на то, удерживается ли ключ. *_нажатый и *выпущенный варианты также предоставляются.

TIP Вы можете начать игру до того, как игроки присоединятся к команде rollback_start_game(). Если вы позвоните rollback_use_manual_start(), то игра будет ждать, когда вы начнете её вручную даже после того, как все игроки присоединятся.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Creating_Multiplayer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Creating_Multiplayer.htm)

<a id="p-94f89fb57852"></a>

## Defining Inputs

**Архив.** Rollback удалён в версии 2026.1. Ввод управляется системой Rollback, так что он может быть должным образом синхронизирован между игроками. Вход для игрока может быть извлечен с помощью rollback_get_input(), который возвращает struct, содержащий входные данные для игрока.

Разделы страницы — Default Inputs, Input Variants, Custom Controls, Defining, Constants, Multiple Controls, Mock Input, Further Reading.

По умолчанию вы получите следующие ключи в входе struct:

Настройка на входе в клавиши стрелок.

Каждая определённая клавиатура считывается с помощью keyboard_check(), которая получает, удерживается ключ или нет.

ПРИМЕЧАНИЕ Вы не можете привязать одну и ту же константу ввода к нескольким входным данным, например, конкретное входное значение (скажем, mb_left или rad("A")) может использоваться только один раз по всему входу struct.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Defining_Inputs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Defining_Inputs.htm)

<a id="p-ef6105761a14"></a>

## Rollback Constraints

**Архив.** Rollback удалён в версии 2026.1. Система обратной связи имеет некоторые ограничения, о которых вы должны знать.

Разделы страницы — Browser Support, Rooms, Event Order, Destroy event, State Management, State Before Rollback Start, Global State, Draw Event State, Time Variables, Instance References, Lost Instance References, Random Numbers, Seeds, Further Reading.

Multilater использует вебТранспортный API, который может не поддерживаться на всех браузерах.

Вы можете менять комнаты, пока игра с участием нескольких игроков активна, если все игроки подключены.

Изменение комнаты вызовет снова процесс синхронизации.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Constraints.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Constraints.htm)

<a id="p-20346c3992ce"></a>

## Rollback Errors

**Архив.** Rollback удалён в версии 2026.1. При работе с системой Rollback могут происходить определенные ошибки. Эти ошибки являются ошибками Runner, и поэтому они показаны во время игры:

В нижеследующей таблице перечислены возможные ошибки, которые вы можете получить при работе с системой возврата, и описание.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Errors.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Errors.htm)

<a id="p-3ab8c89d133d"></a>

## Rollback Events

**Архив.** Rollback удалён в версии 2026.1. Есть два события, связанных с "Второй"

Разделы страницы — Rollback Start, Rollback Event.

Это событие начинается, когда все игроки подключены и началась игра с участием нескольких игроков.

В рамках этого события вы получите struct под названием rollback_event_param, который содержит все соответствующие значения для события:

Вы должны использовать это событие только в объекте менеджера игры, а не в объекте игрока, так как rollback_event_param.player_id всегда будет идентификатором вашего главного местного игрока и НЕ Идентификацией объекта игрока, который может вызвать событие.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Events.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Events.htm)

<a id="p-92f9d4f260d0"></a>

## Rollback Functions

**Архив.** Rollback удалён в версии 2026.1. Для начала, присоединения или выхода из игры с участием нескольких игроков используются следующие функции:

Для определения и получения информации для игры используются следующие функции:

В ходе активной игры предусматриваются следующие функции:

Для проведения испытаний или для создания возможностей/отрицательных характеристик, связанных с испытанием, используются следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/Rollback_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/Rollback_Functions.htm)

<a id="p-86bccf6d8ae2"></a>

## rollback_chat

**Архив.** Rollback удалён в версии 2026.1. Эта функция используется для отправки струн-сообщения другим игрокам.

Обозначение в руководстве — `rollback_chat(message, [to])`.

Разделы страницы — How to Use?.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| message | String | Сообщение, которое нужно послать, как нитка. |
| to | Real | ФАКУЛЬТАТИВНЫЙ ID игрока, которому будет отправлено сообщение. |

Вы указываете строку для отправки, с максимальным размером 128 байтов.

Когда второй аргумент не указан, сообщение направляется всем игрокам, включая отправителя.

Вы можете указать имя игрока во втором аргументе, который будет получать сообщение.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_chat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_chat.htm)

<a id="p-c0e5452f8453"></a>

## rollback_create_game

**Архив.** Rollback удалён в версии 2026.1. Эта функция содержит новую многопользовательскую игру. Для начала игры нужно количество игроков, которые должны быть подключены, и факультативно позволяет вам отключить Sync Test.

Обозначение в руководстве — `rollback_create_game(num_players, [enable_sync_test, region])`.

Разделы страницы — Getting region names.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| num_players | Real | Количество игроков, которые должны быть подключены к игре, чтобы начать. |
| enable_sync_test | Boolean | ФАКУЛЬТАТИВНО Указывает, следует ли включить Синк-тест, и составляет true по умолчанию. |
| region | String | ФАКУЛЬТАТИВНО Описывает регион по умолчанию, где будет создана виртуальная комната. |

При отключении Sync Test система ждёт num_players игрока, прежде чем начать игру.

В настоящее время в одной игре можно играть до 4 игроков.

TIP Вы можете факультативно заставить игру начать до того, как все игроки присоединятся, позвонив rollback_start_game().

ПРЯМАЯ. Не рекомендуется устанавливать по умолчанию область в этой функции, если только вы не позволите игроку выбрать её через меню.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_create_game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_create_game.htm)

<a id="p-a6e6d1b9d693"></a>

## rollback_define_input

**Архив.** Rollback удалён в версии 2026.1. Эта функция используется для определения заказных входных данных для всех игроков. Она принимает struct, который должен содержать все вводимые данные с их установленными входных константами.

Обозначение в руководстве — `rollback_define_input(input_struct)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| input_struct | Struct | A struct, содержащий входные имена в качестве переменных, а их данные в качестве значений. |

Чтобы узнать, как отбирать заказные вводные данные, смотрите таможню контроля.

В случае использования эта функция должна выполняться до включения/создания функции.

Вышеизложенные коды определяют вкладываемые в заказ ресурсы для всех игроков.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_input.htm)

<a id="p-63a389c45734"></a>

## rollback_define_input_frame_delay

**Архив.** Rollback удалён в версии 2026.1. Эта функция определяет фиксированную задержку в работе локальных игроков.

Обозначение в руководстве — `rollback_define_input_frame_delay(frames)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| frames | Real | Количество фреймов для установки в качестве фиксированной задержки ввода, или -1 для перенастраивания в по умолчанию. |

По умолчанию, ваша игра будет использовать адаптивную задержку ввода, которая основана на запоздалости между игроками.

Это не рекомендуется менять, если только ты не знаешь, что делаешь.

Указанный показатель задержки должен соответствовать количеству кадров.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_input_frame_delay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_input_frame_delay.htm)

<a id="p-a72650b40783"></a>

## rollback_define_mock_input

**Архив.** Rollback удалён в версии 2026.1. Эта функция может использоваться во время синхоза для выделения временного ввода "мука" для указанного игрока. Это блокирует органы управления, определенные для игрока, и любой случайный ввод из синца теста.

Обозначение в руководстве — `rollback_define_mock_input(player_id, input_struct)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| player_id | Real | Идентификатор игрока, который должен присвоить имитационный ввод. |
| input_struct | Struct | A struct, содержащий входные имена в качестве переменных, а их данные в качестве значений. |

Информацию о его использовании см. Mock Introduction.

В этом коде сначала определяются вводимые данные для игроков.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_mock_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_mock_input.htm)

<a id="p-aff4f98f50be"></a>

## rollback_define_player

**Архив.** Rollback удалён в версии 2026.1. Эта функция определяет объект, который должен использоваться для игроков в мультиплейере. Это факультативно, и при его использовании система автоматически создаст объект-образцы для игроков, которые соединяют, и уничтожит объект-образцы для игроков, которые разъединяют.

Обозначение в руководстве — `rollback_define_player(object, [layer_name])`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| object | Object Asset | Объект, который будет использоваться для создания объектов игрока. |
| layer_name | String | ФАКУЛЬТАТИВНО Название слоя, в котором будут созданы примеры объекта игрока. |

По умолчанию, это создает примеры объектов игрока в «объективных случаях», которые должны существовать в вашей комнате игры.

Информацию о создании игры с этой функцией или без нее см. в Oпределении объекта игрока.

Каждый экземпляр объекта, созданный с этой функцией, получает переменные объекта, перечисленные на этой странице.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_player.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_define_player.htm)

<a id="p-57f3c725175b"></a>

## rollback_display_events

**Архив.** Rollback удалён в версии 2026.1. По умолчанию, когда вы запускаете игру, вы видите отладочные сообщения в верхнем левом углу вашей игры, демонстрируя события мультиплеера по мере их возникновения. Вы можете отключить эти сообщения, назвав эту функцию false в качестве аргумента, и дать им возможность снова указать true.

Обозначение в руководстве — `rollback_display_events(enabled)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| enabled | Boolean | Уточняет, следует ли открывать дисплей (true) или отключать (false). |

Вышеупомянутый код не позволяет показывать события.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_display_events.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_display_events.htm)

<a id="p-491d3e4a62bb"></a>

## rollback_get_info

**Архив.** Rollback удалён в версии 2026.1. Эта функция возвращает struct, содержащий информацию о игроке. Она должна использоваться только при управлении объектами игрока вручную.

Обозначение в руководстве — `rollback_get_info(player_id)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| player_avatar_url | String | URL указывает на аватарный образ игрока |
| player_avatar_sprite | Sprite Asset | Спрайтировать изображение, содержащее аватар игрока |
| player_name | String | Имя игрока |
| player_type | String | Говорит, подписан ли игрок на GX.games или нет будет "Gest" для приглашенных пользователей, и "пользователь" для подписывающихся пользователей |
| player_user_id | String | Идентификатор игрока на GX.games |
| player_prefs | Any | Предпочтения, установленные для игрока |
| player_id | Real | Идентификатор игрока, за которым будет возвращена информация. |

Функция принимает ID игрока в качестве аргумента и возвращает struct со следующими переменными:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_get_info.htm)

<a id="p-83748227c3aa"></a>

## rollback_get_input

**Архив.** Rollback удалён в версии 2026.1. Эта функция возвращает struct, содержащий входные значения для игрока. Для этого используется факультативный аргумент, указывающий ID игрока, для которого будут возвращены вводимые данные.

Обозначение в руководстве — `rollback_get_input(player_id)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| player_id | Real | ID игрока, за который будут возвращены входные данные. |

При использовании в примере объекта игрока, который был создан на rollback_define_player(), вам не нужно указывать идентификатор игрока, так что вы можете назвать эту функцию без каких-либо аргументов.

При использовании в любом другом случае объекта, или в случае объекта игрока, который был создан вручную, вы должны указать идентификатор игрока.

Информацию о том, какие вводимые данные возвращаются и как их можно изменить, см. в определении входных данных.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_get_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_get_input.htm)

<a id="p-ffb607e48960"></a>

## rollback_get_player_prefs

**Архив.** Rollback удалён в версии 2026.1. Эта функция возвращает преференции, установленные для данного идентификатора игрока.

Обозначение в руководстве — `rollback_get_player_prefs([player_id])`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| player_id | Real | ФАКУЛЬТАТИВНЫЙ ИД игрока, которому возвращены предпочтения. |

Если идентификатор игрока не указан, функция должна быть названа внутри примера объекта игрока, и в этом случае предпочтения для этого игрока будут возвращены.

Вы также можете воспользоваться параметром объекта player_prefs.

Эта функция возвращает последние предпочтения, которые были синхронизированы для данного игрока, поэтому установление предпочтений не будет немедленно обновлять преференции, которые эта функция возвращает.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_get_player_prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_get_player_prefs.htm)

<a id="p-1d3388c43116"></a>

## rollback_join_game

**Архив.** Rollback удалён в версии 2026.1. Эта функция пытается присоединиться к игре. Вы должны быть на URL, в котором содержится идентификатор виртуальной комнаты для присоединения.

Обозначение в руководстве — `rollback_join_game([dry_run])`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| dry_run | Boolean | Отключено по умолчанию (false). |

Если комната была объединена, она возвращает true, и если не была включена в игру, она возвращает false.

Когда новый игрок вступает в игру, в которой вы уже присутствуете, происходит событие Rollback.

Аргумент dry_run является факультативным, и когда он установлен на true, он позволяет вам выполнять функцию без фактического присоединения к игре.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_join_game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_join_game.htm)

<a id="p-4a468a552272"></a>

## rollback_leave_game

**Архив.** Rollback удалён в версии 2026.1. Эта функция оставляет текущую многопользовательскую сессию, позволяя игроку вновь присоединиться к новой игре или создать новую игру.

Обозначение в руководстве — `rollback_leave_game()`.

Разделы страницы — Avoiding Errors, Triggered Event.

Когда хозяин комнаты уходит, собственность этой комнаты передается другому игроку, так что игра может продолжаться.

После ухода игрока из мультиплеера, GameMaker продолжает выполнять все игровые коды, однако он возвращается в состояние "до запуска", где вы не можете создать или модифицировать регулируемые объекты.

Это означает, что вам нужно вручную уничтожить ваши объекты игрока при выходе из игры, и сделать паузу любой другой логике игры с использованием rollback_game_running в состоянии, чтобы избежать ошибок.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_leave_game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_leave_game.htm)

<a id="p-c716dc8ad421"></a>

## rollback_set_player_prefs

**Архив.** Rollback удалён в версии 2026.1. После разрешительных предпочтений эта функция используется для установления предпочтений для местного игрока. Это означает, что функция должна опираться на местные вводимые данные, а не на данные, полученные в процессе &amp;quot; Коллбэка &amp;quot; .

Обозначение в руководстве — `rollback_set_player_prefs(preferences)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| preferences | Any | Предпочтения, которые нужно установить для местного игрока. |

Предпочтения могут быть любого рода.

Когда любой игрок устанавливает свои предпочтения, каждый в игре получает "Rollback" событие.

Если используется, эта функция должна быть включена до начала игры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_set_player_prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_set_player_prefs.htm)

<a id="p-b6fa1ccfb551"></a>

## rollback_start_game

**Архив.** Rollback удалён в версии 2026.1. Эта функция заставляет текущую многопользовательскую игру начинать, прежде чем все игроки присоединятся. Вы должны сначала создать многопользовательскую игру с использованием rollback_create_game().

Обозначение в руководстве — `rollback_start_game()`.

Обычно система ждёт, пока все игроки присоединятся к ней, прежде чем автоматически начать игру.

Вы можете позвонить rollback_use_manual_start(), чтобы заставить Rollback ждать эту функцию даже после того, как все игроки присоединятся.

Назвать эту функцию вызовет запуск запуска.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_start_game.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_start_game.htm)

<a id="p-ffa575645d00"></a>

## rollback_sync_on_frame

**Архив.** Rollback удалён в версии 2026.1. Эта функция проверяет, все ли игроки синхронизированы в текущей системе, что означает, что их состояние основано не на прогнозах, а на фактических данных, полученных от них. В таком случае она возвращает true.

Обозначение в руководстве — `rollback_sync_on_frame()`.

Если игроки не синхронизированы на текущей рамке, он возвращает false и пытается синхронизировать всех игроков.

Попытка синхронизировать игроков с этой функцией может вызвать замерзание.

Вместо этого используй его как манёвр.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_sync_on_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_sync_on_frame.htm)

<a id="p-a3a48f2a477a"></a>

## rollback_use_manual_start

**Архив.** Rollback удалён в версии 2026.1. По умолчанию, игра с несколькими игроками автоматически начинается, когда все игроки присоединяются.

Обозначение в руководстве — `rollback_use_manual_start()`.

Назвать эту функцию отключено, так что игра ждёт, когда вы запустите её вручную.

В случае использования эта функция должна выполняться до включения/создания функции.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_use_manual_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_use_manual_start.htm)

<a id="p-309c84cc8636"></a>

## rollback_use_player_prefs

**Архив.** Rollback удалён в версии 2026.1. Эта функция позволяет игрокам преференции и устанавливает стандартные предпочтения для всех игроков.

Обозначение в руководстве — `rollback_use_player_prefs([default])`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| default | Any | ФАКУЛЬТАТИВНОЕ ПРЕДпочтение для всех игроков. |

Предпочтения по умолчанию могут быть любого типа.

Назвать эту функцию отключит автозапуск, так что вам нужно начать игру вручную.

В случае использования эта функция должна выполняться до включения/создания функции.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_use_player_prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_use_player_prefs.htm)

<a id="p-0b13eab950d1"></a>

## rollback_use_random_input

**Архив.** Rollback удалён в версии 2026.1. Когда вы играете в игру с использованием Sync Test, все «дистантные» игроки получают случайные значения для их определенных входных данных в качестве основного способа проверки. Вы можете отключить это поведение, назвав эту функцию false в качестве аргумента, и дать возможность снова, определив true.

Обозначение в руководстве — `rollback_use_random_input(enabled)`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| enabled | Boolean | Указывает, следует ли допускать случайные вводимые данные (на самом деле) или же они должны быть отключены (нарушены). |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_use_random_input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Functions/rollback_use_random_input.htm)

<a id="p-6142636ac0b1"></a>

## Rollback Multiplayer

**Архив.** Rollback удалён в версии 2026.1. Rollback multilater в GameMaker позволяет вам быстро установить и создать сетевую многоплеерную игру для цели GX.games.

Разделы страницы — Getting Started.

Эта функция использует серверы GX для подключения игроков и синхронизации ввода, поэтому разработчик не требует установки сервера для запуска новой онлайн-игр.

Хотя онлайн-функции могут использоваться только с целью GX.games, вы можете использовать "Sync Test" для проверки вашей многопользовательской игры на месте, при этом случайные или имитирующие входные данные будут применяться к другим игрокам.

Прочитай Create игру мультиплеера и следуй шагам, чтобы создать свой первый многопользовательский проект.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Multiplayer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Multiplayer.htm)

<a id="p-9354e70afd1b"></a>

## Player Preferences

**Архив.** Rollback удалён в версии 2026.1. Вы можете позволить каждому игроку выбрать персонаж или настроить его свойства. Такие свойства могут быть установлены как "доброжелатели игрока".

Разделы страницы — How To Use Preferences, Rollback Event, Start Condition, Data Types and Limit.

Во-первых, использовать преференции по телефону rollback_use_player_prefs()/ Использовать Player Prefs (Rollback).

Как только вы назовёте эту функцию, "автозапуск" отключен, что означает, что игра не начнется даже когда все игроки присоединятся, и вам придется начать её вручную с rollback_start_game() / Начните игру Rollback.

Перед началом игры вы можете установить предпочтения игрока, позвонив клиенту этого игрока rollback_set_player_prefs()/Set Player Prefs (Rollback).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Preferences.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Preferences.htm)

<a id="p-d47dfe6b3c2e"></a>

## Rollback System

**Архив.** Rollback удалён в версии 2026.1. После изучения игры в мультиплеера Create у вас могут возникнуть вопросы о том, как работает система Rollback. Эта страница имеет целью расширить ее.

Разделы страницы — What is Rollback?, Determinism, How does it work?, So... what's the difference?, What is state, then?, Managed Objects, Sync Test, Random and Mock Input, Developing Multiplayer Effectively, Defining A Player Object, Automatic Creation of Player Instances, Manual Creation of Player Instances, Keep Player Instances Alive, Single Player, Manual vs. Auto Start, Further Reading.

Легко испытывать отставание в онлайн-играх.

Для уменьшения последствий отставания используются прогнозы.

Когда предсказание правильно, вы не испытываете задержки, и ваша игра чувствуется гораздо более восприимчивой.

Что такое клиент? "клиент" - это игрок в вашей игре, и он ссылается на их копию игры, которая работает на их машине.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_System.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_System.htm)

<a id="p-dae239dc937f"></a>

## Rollback Variables

**Архив.** Rollback удалён в версии 2026.1. Система обратной связи предусматривает следующие переменные:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/Rollback_Variables.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/Rollback_Variables.htm)

<a id="p-cb81603c68f0"></a>

## managed

**Архив.** Rollback удалён в версии 2026.1. Эта переменная, только считываемая, возвращает, управляется ли нынешняя ситуация (верно) или нет (ложно).

Более подробную информацию об управляемых объектах см. в документе: Управленные объекты

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/managed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/managed.htm)

<a id="p-be7d60a9e944"></a>

## player_name

**Архив.** Rollback удалён в версии 2026.1. Эта переменная хранит имя текущего объекта игрока.

Эта переменная существует только в примерах объектов игрока, созданных на rollback_define_player(), и отличается для каждого игрока.

Гостевые игроки вернут имя владельца.

Это нарисует имя игрока 100px над его объектным примером, с фокус-средним расположением.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_.htm)

<a id="p-1eb44b75fa73"></a>

## player_avatar_sprite

**Архив.** Rollback удалён в версии 2026.1. Эта переменная хранит изображение текущего объекта игрока.

Эта переменная существует только в примерах объектов игрока, созданных на rollback_define_player(), и отличается для каждого игрока.

Гостевые игроки будут отображать изображение спрайта.

Это показывает аватар объекта игрока, запускающего код, в области 64x64, 256px над объектом.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_avatar_s.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_avatar_s.htm)

<a id="p-d2236431b0ac"></a>

## player_avatar_url

**Архив.** Rollback удалён в версии 2026.1. Эта переменная хранит URL в аватаре игрока, который может быть загружен с помощью sprite_add().

Вы можете использовать player_avatar_sprite, у которого уже загружен спрайт.

Эта переменная существует только в примерах объектов игрока, созданных на rollback_define_player(), и отличается для каждого игрока.

Гостевые игроки будут отображать изображение спрайта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_avatar_url.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_avatar_url.htm)

<a id="p-2be3d41e171a"></a>

## player_id

**Архив.** Rollback удалён в версии 2026.1. Когда вы используете rollback_define_player() для определения объекта игрока, система автоматически создает экземпляр объекта для каждого игрока. Каждый экземпляр объекта получает player_id переменную, которая хранит идентификатор этого игрока.

Этот идентификатор начинается с 0, который изначально является самим носителем.

Если вы не используете rollback_define_player(), то эта переменная не будет создана для каких-либо объектов.

Вышеупомянутый код меняет положение X объекта игрока на основе его идентификатора.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_id.htm)

<a id="p-1d01dad91aba"></a>

## player_local

**Архив.** Rollback удалён в версии 2026.1. Когда вы используете rollback_define_player() для определения объекта игрока, система автоматически создает экземпляр объекта этого объекта для каждого игрока. Каждый экземпляр объекта получает player_local переменную, которая показывает, является ли этот объект игрок локальным или нет.

Если вы не используете rollback_define_player(), то эта переменная не будет создана для каких-либо объектов.

Вы можете использовать эту переменную для показа, какой игрок местный.

Вышеупомянутый код работает в Draw-м событии и проверяет, является ли играющий объект локальным.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_local.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_local.htm)

<a id="p-b62b71c16fe9"></a>

## player_prefs

**Архив.** Rollback удалён в версии 2026.1. Эта переменная хранит преференции, установленные для текущего игрока. Она предназначена для игровых объектов, созданных с использованием rollback_define_player().

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_prefs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_prefs.htm)

<a id="p-ecd498ce7e8b"></a>

## player_type

**Архив.** Rollback удалён в версии 2026.1. Эта переменная показывает, является ли объект игрока подписанным пользователем GX.games или гостем. Она может вернуть любую из следующих строк:

Пользователи получают аватары и имена.

Эта переменная существует только в примерах объектов игрока, созданных на rollback_define_player(), и отличается для каждого игрока.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_type.htm)

<a id="p-7d99c78840ca"></a>

## player_user_id

**Архив.** Rollback удалён в версии 2026.1. Эта переменная хранит идентификатор объекта GX.games текущего игрока для использования при прямых звонках API на сервер.

Эта переменная существует только в примерах объектов игрока, созданных на rollback_define_player(), и отличается для каждого игрока.

Гостевые игроки будут иметь пустую строчку, назначенную этой переменной.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_user_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/player_user_id.htm)

<a id="p-ac46b4857484"></a>

## rollback_api_server

**Архив.** Rollback удалён в версии 2026.1. Эта глобальная переменная хранит базовый URL, используемый для звонков GX.games HTTP.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_.htm)

<a id="p-70558f1dadef"></a>

## rollback_confirmed_frame

**Архив.** Rollback удалён в версии 2026.1. Эта глобальная переменная сохраняет последнее рамное число, где вводимые данные для всех игроков синхронизированы и подтверждены.

Вы можете сравнить это с rollback_current_frame для проверки того, подтвердил ли текущий рамка входные данные всех игроков.

Вы также можете использовать функцию rollback_sync_on_frame() для проверки синхронизации текущего рама.

Этот код проверяет, подтвердил ли текущий рамный режим входные данные всех игроков, проверяя, равен ли текущий рамный показатель подтвержденному рамному значению.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_confirmed_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_confirmed_frame.htm)

<a id="p-e71782d266e7"></a>

## rollback_current_frame

**Архив.** Rollback удалён в версии 2026.1. Это глобальная переменная, которая хранит количество рам, прошедших с момента начала игры с участием нескольких игроков.

Это следует использовать вместо current_time и других аналогичных переменных, как это разъясняется в временны́х переменных.

Вышеупомянутый код использует rollback_current_frame с dsin() для расчета переменного значения между 1 и -1, которое умножается на 90 и применяется к углу объекта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_current_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_current_frame.htm)

<a id="p-9f18614ce949"></a>

## rollback_game_running

**Архив.** Rollback удалён в версии 2026.1. Эта глобальная переменная указывает на то, работает ли игра на обороте. Если это true, то это означает, что игра на обороте уже началась и в настоящее время работает.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_game_running.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Rollback/Rollback_Variables/rollback_game_running.htm)
