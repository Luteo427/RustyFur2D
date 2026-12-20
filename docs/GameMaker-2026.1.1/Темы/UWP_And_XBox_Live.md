# UWP And XBox Live

[Все разделы](../Темы.md)

<a id="p-527c8b424a8b"></a>

## Match Making

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Совпадение (многопользователь) для Xbox Live и UWP требует небольшой настройки, посредством установки шаблонов сеансов и спичечных хипперов на портале Xbox Разработчик GameMaker поддерживает это посредством использования цели UWP и позволяет вам сделать следующее:

Для создания мультиплеера необходимо указать, что будет использоваться шаблон сеансов.

Описание полей можно найти в "Session Overview" в файле XDK.

Наряду с типовой формой сессии необходимо также создать матч-хоппер, чтобы можно было найти сессию (это также делается на XDP).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/Match_Making.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/Match_Making.htm)

<a id="p-e16f234ea404"></a>

## xboxlive_matchmaking_create

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция создаст многопользовательский сеанс с использованием шаблона сеансов, хиппера для спичек и шаблона Ассоциации защищенных устройств, который вы должны были создать заранее в приборной панели XDP. Идентификатор пользователя вы можете получить для конкретной игровой панели, назвав функцию xboxlive_user_for_pad() и видимость будет одной из следующих констант:

Обозначение в руководстве — `xboxlive_matchmaking_create(user_id, visibility, template, hopper, sdatemplate, [matchattributes]);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя |
| visibility | Xbox Match Visibility Constant | Одна из перечисленных выше констант |
| template | String | Название шаблона сессии |
| hopper | String | Название спичечного хоппера |
| sdatemplate | String | Название шаблона объединения защищенного устройства |
| matchattributes | Real | ФАКУЛЬТАТИВНО Аспекты совпадения |

Функция возвращает уникальное ID запрос, которое затем может быть использовано для идентификации правильного социального асинхронного события для этой функции.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_create.htm)

<a id="p-5d8dfae6a1c3"></a>

## xboxlive_matchmaking_find

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция будет искать многопользовательский сеанс с использованием шаблона сеансов, хиппера для спичек и шаблона защищенного устройства, который вы должны были создать заранее в приборной панели XDP. Идентификатор пользователя вы можете получить для конкретной игровой панели, назвав функцию xboxlive_user_for_pad().

Обозначение в руководстве — `xboxlive_matchmaking_find(user_id, template, hopper, sdatemplate, [matchattributes]);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя |
| template | String | Название шаблона сессии |
| hopper | String | Название спичечного хоппера |
| sdatemplate | String | Название шаблона объединения защищенного устройства |
| matchattributes | Real | ФАКУЛЬТАТИВНО Аспекты совпадения |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_find.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_find.htm)

<a id="p-563728afa190"></a>

## xboxlive_matchmaking_join_invite

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может быть вызвана для обработки приглашения на слияние после успешного вызова xboxlive_matchmaking_start(). Вы подаете локальный идентификатор пользователя и значения приглашения (ID и идентификатор сервера), которые были возвращены после получения приглашения, вместе с названием шаблона сеанса, который вы создали (строка).

Обозначение в руководстве — `xboxlive_matchmaking_join_invite(user_who_received_invite, invitation_id, invitation_host, sda_template_name);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_who_received_invite | — | Местный идентификатор пользователя. |
| invitation_id | — | Идентификатор приглашения. |
| invitation_host | — | Идентификатор приглашенного носителя. |
| sda_template_name | — | Название шаблона сеанса. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_join_invite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_join_invite.htm)

<a id="p-20bf8e2812cb"></a>

## xboxlive_matchmaking_join_session

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция позволяет вам присоединиться к конкретному сеансу с помощью идентификатора сеанса. Это похоже на присоединение к сеансному приглашению, но полезно, когда вы имеете собственный сервер, выполняющий спичку, вместо того, чтобы полагаться на Xbox в прямом совпадении.

Обозначение в руководстве — `xboxlive_matchmaking_join_session(user_id, session_handle, sdatemplate);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя |
| session_handle | — | "Корреляция, идентификатор сессии" (см. выше описание) |
| sdatemplate | — | Название шаблона объединения защищенного устройства, который следует использовать |

Функция требует, чтобы вы предоставили пользовательский идентификатор, который вы можете получить для конкретной игровой панели, назвав функцию xboxlive_user_for_pad(), а также шаблон защищенного устройства, который вы должны были создать заранее в XDP-приборной панели.

Для идентификатора сеанса вам нужно будет сначала извлечь "идентификатор корреляции" с сессии, к которой вы хотите присоединиться.

Функция возвращается -1 в случае ошибки (в этом случае должна быть предусмотрена возможность вывода консоли с подробным описанием выпуска) или в противном случае идентификатор запроса.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_join_session.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_join_session.htm)

<a id="p-1b4df53b5649"></a>

## xboxlive_matchmaking_send_invites

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция поднимает диалог системы Xbox Live, чтобы пользователь мог отправлять приглашения в игру. Вы указываете местного пользователя, который должен контролировать диалог (и список друзей будет использоваться диалогом), уникальное значение ID сеанса для сеанса, на который они хотят пригласить людей, и какой-то по умолчанию текст для показа в диалоге.

Обозначение в руководстве — `xboxlive_matchmaking_send_invites(from_user, session_to_invite_into, text_to_add_to_invite);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| from_user | — | Местный пользователь ID для контроля за диалогом. |
| session_to_invite_into | — | Уникальный идентификационный номер сессии для участия в работе сессии. |
| text_to_add_to_invite | — | Короткий текст, который должен быть добавлен к предложению. |

Функция возвращается -1, если аргументы недействительны или пользователь не подписан в Xbox Live или значение больше 0 в другом случае.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_send_invites.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_send_invites.htm)

<a id="p-7f5d6b655453"></a>

## xboxlive_matchmaking_session_get_users

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция создаст и заполнит карту DS с подробностями пользователей в заданном сеансе, или -1, если есть ошибка. Вы можете получить идентификатор сеанса из карты async_load DS, которая возвращается в асинхронное социальное событие при создании или нахождении сеанса (более подробную информацию см. xboxlive_matchmaking_create().

Обозначение в руководстве — `xboxlive_matchmaking_session_get_users(session_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| session_id | — | Идентификатор сеанса, который следует использовать |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_session_get_users.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_session_get_users.htm)

<a id="p-f50984cace98"></a>

## xboxlive_matchmaking_session_leave

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция заставляет пользователя, создавшего или находившего указанный сеанс, оставить его. Вы можете получить идентификатор сеанса с карты async_load DS, которая возвращается в асинхронное социальное событие, когда вы создали или нашли сеанс (более подробную информацию см. xboxlive_matchmaking_create().

Обозначение в руководстве — `xboxlive_matchmaking_session_leave(session_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| session_id | — | Идентификатор сеанса, который должен быть отправлен. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_session_leave.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_session_leave.htm)

<a id="p-e74f10165d59"></a>

## xboxlive_matchmaking_set_joinable_session

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция устанавливает (ранее созданный) сеанс, который будет доступен для других пользователей, чтобы присоединиться через систему UI. У пользователя есть только один сеанс одновременно, и когда они покидают сессию (или заканчивается сессия), он будет очищен, однако вы можете очистить его вручную, пройдя -1 для аргументации.

Обозначение в руководстве — `xboxlive_matchmaking_set_joinable_session(local_user, session_that_is_joinable);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| local_user | — | Местный идентификатор пользователя. |
| session_that_is_joinable | — | ID сеанса для присоединения, или -1. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_set_joinable_session.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_set_joinable_session.htm)

<a id="p-f0191fe3335f"></a>

## xboxlive_matchmaking_start

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция должна быть вызвана до того, как вы сможете начать любую многопользовательскую сессию для пользователя. Она берет идентификатор пользователя, который вы можете получить для конкретной игровой панели, назвав функцию xboxlive_user_for_pad(), и будет инициализировать многопользователь API.

Обозначение в руководстве — `xboxlive_matchmaking_start(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_start.htm)

<a id="p-1fb86bc9c520"></a>

## xboxlive_matchmaking_stop

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может использоваться для завершения сеанса подбора партнеров для данного пользователя.

Обозначение в руководстве — `xboxlive_matchmaking_stop(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_stop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Match_Making/xboxlive_matchmaking_stop.htm)

<a id="p-4a0ccbbfecda"></a>

## Saving Data

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Следующие функции конкретно связаны с сохранением данных с использованием UWP экспорт для Xbox One и XBox Live.

Хотя данные о сохранении, связанные с развитием игрока, должны всегда быть связаны с конкретным пользователем, вы можете сохранить общие данные в области "машинного хранения" путем указания значения -1 в качестве аргумента пользователя.

Для работы с Xbox Live используются следующие функции:

ПРИМЕЧАНИЕ: Ни один сохраненный файл не может быть больше 16 мега!

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/Saving_Data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/Saving_Data.htm)

<a id="p-16e108ad15bc"></a>

## xboxlive_get_file_error

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвращает константу (указать ниже) для того, чтобы помочь отладке почему функция файла не сработала, чтобы вы могли принять соответствующее действие в вашем коде игры. Когда одна из функций файла не срабатывает, вы можете позвонить в функцию, чтобы точно выяснить, что была ошибка.

Обозначение в руководстве — `xboxlive_get_file_error();`.

ПРИМЕЧАНИЕ: При использовании асинхронных функций хранения/загрузки карта async_load будет иметь дополнительный ключ "error", который также будет содержать одну из постоянных (указанных ниже).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/xboxlive_get_file_error.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/xboxlive_get_file_error.htm)

<a id="p-9917c3a31912"></a>

## xboxlive_get_savedata_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвращает идентификатор пользователя, который в настоящее время связан с сохранением файла (или константой pointer_null, если в настоящее время не используется идентификатор пользователя). Более подробную информацию см. в пункте xboxlive_set_savedata_user().

Обозначение в руководстве — `xboxlive_get_savedata_user();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/xboxlive_get_savedata_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/xboxlive_get_savedata_user.htm)

<a id="p-d98fc5e5f9cd"></a>

## xboxlive_set_savedata_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция указывает, что будущие операции с файлами, которые работают в зоне сберегательных игр (т.е. все файлы пишут и считывают из файлов, не входящих в область связок), будут ассоциированы с указанным идентификатором пользователя. Это может быть названо так часто, как это необходимо для перенаправления данных сохранённых данных на соответствующий пользователь, или вы можете использовать константу pointer_null для сохранения в зоне генерического хранения машин.

Обозначение в руководстве — `xboxlive_set_savedata_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID or pointer_null | Идентификатор пользователя (указатель), установленный для сохранения, или pointer_null |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/xboxlive_set_savedata_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Saving_Data/xboxlive_set_savedata_user.htm)

<a id="p-122f3a32e24a"></a>

## Stats And Leaderboards

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Xbox One Status (Develments and Leadboards) являются функциональными при использовании UWP и имеют некоторые специальные функции для их решения, хотя они также используют некоторые из стандартных встроенных функций для лидерских досок. Система Xbox Live Stats 2017 упрощает всю процедуру достижения результатов и лидерских досок, позволяя вам создавать и использовать различные системы в пределах GameMaker.

Перед вызовом любой из перечисленных ниже функций статистики вы должны убедиться, что пользователь заносится в систему (см. перечисленные выше функции пользователя) затем установить систему статистики и добавить к ней пользователя с помощью этих функций:

В системе статистики 2017 года (управляемой головной частью) используются следующие функции:

ПРИМЕЧАНИЕ Хотя в этой системе не требуется никакого определённого файла, вы все еще можете установить некоторые данные на XDP/Partner Center. Один из них будет считаться записанным статистические данные, что означает, что вы можете иметь глобальные лидерские доски и данные будут включены на странице игровой панели.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/Stats_And_Leaderboards.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/Stats_And_Leaderboards.htm)

<a id="p-7916e4660767"></a>

## xboxlive_achievement_load_friends

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция будет направлять запрос на сервер для получения информации обо всех записях, зарегистрированных друзьями-пользователями, и будет приводить к повторному вызову Social Asynchronous, в котором содержится карта async_load с соответствующими парами ключей/значений. Идентификационный ключ этой DS Карты используется для идентификации правильного обратного звонка (в случае любого асинхронного события может быть предусмотрено несколько пусковых функций) и будет совмещен с константой xboxlive_achievement_friends_info, а также рядом других пар ключей/значений для каждого друга.

Обозначение в руководстве — `xboxlive_achievement_load_friends();`.

Разделы страницы — Extended Example.

После того как игрок занесет свой аккаунт в игру, чтобы получить список всех друзей пользователей, вероятно, будет назван следующий код:

Это отправит запрос на информацию о друзьях-пользователях и создаст асинхронный звонок со специальной картой ДС async_load, содержащей следующие данные:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_friends.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_friends.htm)

<a id="p-899d67367995"></a>

## xboxlive_achievement_load_leaderboard

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция будет направлять запрос на сервер для информации на данной доске. Лидерная доска должна быть создана ранее на панели разработчиков для вашей игры, и идентификатор является тем, что вы должны предоставить в качестве первого аргумента функции.

Обозначение в руководстве — `xboxlive_achievement_load_leaderboard(ident, minindex, maxindex, filter)`.

Разделы страницы — Extended Example.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| ident | String | Уникальный идентификатор головной доски, показываемый на приборной панели разработчика. |
| minindex | Real | Начальное значение индекса для получения данных на лидерском уровне. |
| maxindex | Real | Максимальное значение индекса для получения данных на лидерском уровне. |
| filter | Xbox Live Achievement Filter Constant | Отфильтровать результаты до тех, кто в списке друзей, или для всех игроков (см. описание выше) |

Вы можете указать точную часть доски для показа путем указания минимального и максимального значения индекса, а также просить фильтровать результаты, чтобы получить только те отметки ваших друзей или те, которые выложены всеми игроками с помощью следующих постоянных фильтров:

После того как игрок занесет свой аккаунт в игру, чтобы получить список всех друзей, которые будут играть на доске:

Это отправит запрос о предоставлении информации на соответствующем лидерском щите и вызовет асинхронный звонок со специальной картой ДС async_load, содержащей следующие данные:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_leaderboard.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_leaderboard.htm)

<a id="p-3ff571ff92db"></a>

## xboxlive_achievement_show_achievements

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция откроет страницу достижений выбранной платформы. Обратите внимание, что это асинхронная функция, т.е. ваша игра будет продолжать работать на фоне, пока будет показана страница достижений.

Обозначение в руководстве — `xboxlive_achievement_show_achievements()`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_show_achievements.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_show_achievements.htm)

<a id="p-adddab5b9b52"></a>

## xboxlive_achievements_set_progress

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для обновления информации о прогрессе достижения. Вы предоставляете пользовательский идентификатор в том виде, в каком он был возвращен, например, с помощью функции xboxlive_get_user(), а затем строки достижения (это является идентификатором достижения, присвоенным XDP/Windows Dev Center, когда он был создан).

Обозначение в руководстве — `xboxlive_achievements_set_progress(user_id, achievement, progress);`.

Разделы страницы — Extended Example.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя для установления |
| achievement | — | Достижение (строка) |
| progress | — | Значение прогресса в определении (от 0 до 100) |

Ниже приводится расширенный пример того, как можно использовать эту функцию.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievements_set_progress.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievements_set_progress.htm)

<a id="p-18d6be01b1f7"></a>

## xboxlive_fire_event

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для запуска stat события. Аргумент "event_name" - это название события, которое должно быть снято, как определено в консоли XDP для вашей игры, и следующие дополнительные параметры будут также зависеть от того, что вы имеете для stat.

Обозначение в руководстве — `xboxlive_fire_event(event_name, [stat_parameters...]);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| event_name | String | Название события, которое нужно было открыть. |
| stat_parameters | Variable | Дополнительные параметры, которые следует добавить к событиям. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_fire_event.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_fire_event.htm)

<a id="p-e92403777d8e"></a>

## xboxlive_get_stats_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для извлечения данных о конкретных данных с серверов Xbox Live. Вы поставляете пользовательский идентификатор, возвращенный функцией xboxlive_get_user(), затем ваш идентификатор настройки игр Service (показан на консоли XDP) и, наконец, необходимые данные.

Обозначение в руководстве — `xboxlive_get_stats_for_user(user_id, serviceconfig_id, statname1, …);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя. |
| serviceconfig_id | String | Идентификатор сервисного файла |
| statname1 (2, 3, etc...) | Strings | Имена для получения информации. |

Функция возвращает 0, если запрос stat был отправлен или -1, если была ошибка, и ответ вызов вызовет системное асинхронное событие.

Если тип события связан с этой функцией, то будет также предусмотрен следующий дополнительный ключ:

Также может быть дополнительный набор пар ключевых значений, где ключ - это имя stat, которое запрашивается, и значение для stat на сервере.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_get_stats_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_get_stats_for_user.htm)

<a id="p-8a6d8dea6687"></a>

## xboxlive_read_player_leaderboard

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция будет возвращать информацию о лидере для данного имени пользователя. Лидерборд должен был быть создан ранее на приборной панели XDP для вашей игры, и вызов функции вызовет обратно Social Asynchroon Action, который содержит async_load карту с соответствующими парами ключей/значений.

Обозначение в руководстве — `xboxlive_read_player_leaderboard(leaderboard_name, user_name, num_items, friend_filter);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| xboxlive_achievement_filter_all_players | — | Все очки. |
| xboxlive_achievement_filter_friends_only | — | Получите только отчёты друзей, в восходящем порядке. |
| xboxlive_achievement_filter_favorites_only | — | Получите только любимые оценки, в порядке восхождения |
| xboxlive_achievement_filter_friends_alt | — | Получите только от друзей баллы в порядке упадка. |
| xboxlive_achievement_filter_favorites_alt | — | Получите только любимые оценки в порядке убывания. |
| leaderboard_name | String | Имя главного доски для чтения, как установлено на XDP. |
| user_name | Xbox User ID | Идентификатор пользователя, с которого можно прочитать. |
| num_items | Real | Количество вещей, которые нужно вернуть. |
| friend_filter | Xbox Live Achievement Filter Constant | Одна из постоянных фильтров (см. описание выше). |

Функция требует, чтобы вы предоставили одну из следующих постоянных для установления характеристик фильтра:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_read_player_leaderboard.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_read_player_leaderboard.htm)

<a id="p-551b8f960863"></a>

## xboxlive_stats_add_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может использоваться для добавления ID-показателя пользователя к статистическому менеджеру. Это должно быть сделано до использования любой из других функций статистики для автоматической синхронизации игры с сервером XBox Live и извлечения последних значений.

Обозначение в руководстве — `xboxlive_stats_add_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | ID пользователя (указатель) для добавления |

Функция вызовет обратное сообщение, которое вызовет системное асинхронное событие.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_add_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_add_user.htm)

<a id="p-9339f1c69c0f"></a>

## xboxlive_stats_delete_stat

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для удаления stat из менеджера stat для данного идентификатора пользователя. Вы подаете ID пользователя, как возвращено (например) функцией xboxlive_get_user(), затем строка stat для удаления.

Обозначение в руководстве — `xboxlive_stats_delete_stat(user_id, stat);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя для удаления stat |
| stat | — | Статистические данные, которые следует исключить (строка) |

Функция будет возвращена -1, если была ошибка или идентификатор пользователя недействителен, или любое другое значение, если функция была успешно названа

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_delete_stat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_delete_stat.htm)

<a id="p-bc7fe1a8e3dc"></a>

## xboxlive_stats_flush_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может использоваться для смывка данных статистики для данного пользователя с сервера, на сервер в режиме реального времени, обеспечивая соответствие сервера текущим значениям. Согласно документации XBox разработчики должны быть осторожными, чтобы не называть это слишком часто, поскольку XBox будет ограничивать запросы, и XBox OS также автоматически сбрасывает данные примерно каждые 5 минут.

Обозначение в руководстве — `xboxlive_stats_flush_user(user_id, priority);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя (указатель) для использования |
| priority | Real | Значение блочного (0 или 1) |

Для использования функции вы предоставляете пользовательский идентификатор, возвращаемый (например) функцией xboxlive_get_user() и значением блочной ценности (что будет 1 для высокоприоритетной и 0 для малоприоритетной).

Обратите внимание, что данные будут смываться автоматически, когда вы удалите пользователя из менеджера.

ПРИМЕЧАНИЕ: Удаление пользователя может вернуть ошибку, если статистические данные, установленные на пользователя, являются недействительными (например, имена в статистике, содержащие неальфацифические цифры).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_flush_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_flush_user.htm)

<a id="p-e0f433a87e51"></a>

## xboxlive_stats_get_leaderboard

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для извлечения глобального лидерского доски званий для данной статистики. Вы предоставляете пользовательский идентификатор (например, с помощью функции xboxlive_get_user()), строки stat (определяемой при регистрации в качестве "Featured Stat") и затем вы указываете ряд деталей о том, какую информацию вы хотите получить на доске лидера.

Обозначение в руководстве — `xboxlive_stats_get_leaderboard(user_id, stat, num_entries, start_rank, start_at_user, ascending);`.

Разделы страницы — Extended Example.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя для получения доски для |
| stat | String | stat (как струна) для создания глобальной доски |
| num_entries | Real | Количество записей с глобальной доски для извлечения |
| start_rank | Real | Звание в лидерской доске начинается с (используйте 0, если аргумент "start_at_user" установлен на true) |
| start_at_user | Boolean | Настроить на true, чтобы начать с номера пользователя, false в остальном (назначить до false, если аргумент "start_rank" - это что-то, кроме 0) |
| ascending | Boolean | Перейти на true для порядка подъема и false для порядка убывания |

Эта функция вызовет обратное обращение, которое приведет к социальному асинхронному событию.

Остальная часть карты ДС будет также содержать данные на лидерском щите со следующим форматом (где "N" - это положение в данных на лидерском щите от 0 до "плата"):

ВИМПОРТАНТ! В глобальных досках для лидеров должны быть зарегистрированы как "Фетроудеренные статуи" в XDP/Windows Dev Center, иначе ошибка будет возвращена.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_leaderboard.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_leaderboard.htm)

<a id="p-288d4113397c"></a>

## xboxlive_stats_get_social_leaderboard

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для извлечения социального лидерства званий для данной статистики. Вы предоставляете пользовательский идентификатор (например, с помощью функции xboxlive_get_user()), строки stat (определенной при создании функции xboxlive_stats_set_stat_*), и затем вы указываете несколько деталей о том, какую информацию вы хотите получить на матче.

Обозначение в руководстве — `xboxlive_stats_get_social_leaderboard(user_id, stat, num_entries, start_rank, start_at_user, favourites_only);`.

Разделы страницы — Extended Example.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя для получения доски для |
| stat | String | stat (как струна) для создания глобальной доски |
| num_entries | Real | Количество записей с глобальной доски для извлечения |
| start_rank | Real | Звание в лидерской доске начинается с (используйте 0, если аргумент "start_at_user" установлен на true) |
| start_at_user | Boolean | Настроить на true, чтобы начать с номера пользователя, false в остальном (назначить до false, если аргумент "start_rank" - это что-то, кроме 0) |
| favourites_only | Boolean | Настроить на true, чтобы показать только друзей, помеченных как "фавориты" или false иначе. |

Эта функция вызовет обратное обращение, которое приведет к социальному асинхронному событию.

Остальная часть карты ДС будет также содержать данные на лидерском щите со следующим форматом (где "N" - это положение в данных на лидерском щите от 0 до "плата"):

Ведущие социальные советы не должны регистрироваться в качестве "Фетроудерженных статуй" в Центре XDP/Windows Dev.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_social_leaderboard.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_social_leaderboard.htm)

<a id="p-0cb18b306306"></a>

## xboxlive_stats_get_stat

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для извлечения единичного значения stat от менеджера stat для данного пользователя. Вы подаете идентификатор пользователя, возвращенный (например) функцией xboxlive_get_user(), и затем строки stat, как она определена, когда вы создали её с использованием одной из функций xboxlive_stats_set_stat_*.

Обозначение в руководстве — `xboxlive_stats_get_stat(user_id, stat);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя для получения названий |
| stat | — | Статистические данные для установки (строка) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_stat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_stat.htm)

<a id="p-57c1f315f52e"></a>

## xboxlive_stats_get_stat_names

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может использоваться для извлечения всех определенных данных от менеджера stat для данного пользователя. Вы предоставляете пользовательский идентификатор, возвращенный (например) функцией xboxlive_get_user(), и функция возвращает набор строк, содержащих статистические данные для пользователя.

Обозначение в руководстве — `xboxlive_stats_get_stat_names(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя для получения названий |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_stat_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_get_stat_names.htm)

<a id="p-8bdf310cd98f"></a>

## xboxlive_stats_remove_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может использоваться для удаления (нерегистратора) данного пользователя из статистического менеджера, выполняя смыв данных статистики на сервер. Согласно документации XBox, игра не должна удалять пользователя из менеджера статистики, так как XBox OS будет периодически сбрасывать данные.

Обозначение в руководстве — `xboxlive_stats_remove_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя (указатель) для удаления |

Функция вызовет обратное сообщение, которое вызовет системное асинхронное событие.

Обратите внимание, что если вы хотите смыть данные статистики на сервер в любое время без удаления пользователя, вы можете использовать функцию xboxlive_stats_flush_user().

ПРИМЕЧАНИЕ: Удаление пользователя может вернуть ошибку, если статистические данные, установленные на пользователя, являются недействительными (например, имена в статистике, содержащие неальфацифические цифры).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_remove_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_remove_user.htm)

<a id="p-3579d12e0783"></a>

## xboxlive_stats_set_stat_int

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция может использоваться для установления значения stat для данного идентификатора пользователя. Вы подаете пользовательский идентификатор, как он возвращен (например) функцией xboxlive_get_user(), затем строки stat для настройки (если строки stat еще не существует, то будет создан и установлен новый stat для данного значения) и значение (общее) для настройки stat на.

Обозначение в руководстве — `xboxlive_stats_set_stat_int(user_id, stat, value);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя для установки stat для |
| stat | — | Статистические данные для установки (строка) |
| value | — | Значение для установки stat в (целое) |

При установлении значения stat любое предыдущее значение будет переключено, поэтому вам предстоит определить, следует ли обновлять значение stat (т.е. проверить, что высокий балл на самом деле является самым высоким) путем сопоставления с текущим значением stat с новым значением перед его нанесением.

Функция будет возвращена -1, если была ошибка или идентификатор пользователя недействителен, или любое другое значение, если функция была успешно названа.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_set_stat_int.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_set_stat_int.htm)

<a id="p-5fef9d51886f"></a>

## xboxlive_stats_set_stat_real

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для установления значения stat для данного идентификатора пользователя. Вы предоставляете пользовательский идентификатор, как он возвращен (например) функцией xboxlive_get_user(), затем строка stat для настройки (если строки stat еще не существует, то будет создан и установлен новый stat для данного значения) и значение (реальное) для установки stat на.

Обозначение в руководстве — `xboxlive_stats_set_stat_real(user_id, stat, value);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя для установки stat для |
| stat | — | Статистические данные для установки (строка) |
| value | — | Значение для установления stat (реального) |

При установлении значения stat любое предыдущее значение будет переключено, поэтому вам предстоит определить, следует ли обновлять значение stat (т.е. проверить, что высокий балл на самом деле является самым высоким) путем сопоставления с текущим значением stat с новым значением перед его нанесением.

Функция будет возвращена -1, если была ошибка или идентификатор пользователя недействителен, или любое другое значение, если функция была успешно названа.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_set_stat_real.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_set_stat_real.htm)

<a id="p-faef699d0104"></a>

## xboxlive_stats_set_stat_string

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для установки stat в строку для данного идентификатора пользователя. Вы предоставляете пользовательский идентификатор, как он возвращен (например) функцией xboxlive_get_user(), затем строка stat для настройки (если строки stat еще не существует, то будет создан новый stat и установлен на заданное значение), а затем строка для установки stat на.

Обозначение в руководстве — `xboxlive_stats_set_stat_string(user_id, stat, value);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя для установки stat для |
| stat | String | Статистические данные для установки (строка) |
| value | String | Значение для установки stat на (строку) |

При установке строки stat любая предыдущая строка будет переключена, поэтому вам предстоит определить, следует ли обновлять строки stat, сравнивая их с новой.

Функция будет возвращена -1, если была ошибка или идентификатор пользователя недействителен, или любое другое значение, если функция была успешно названа.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_set_stat_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_set_stat_string.htm)

<a id="p-9b544d469eea"></a>

## xboxlive_stats_setup

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция должна быть вызвана до того, как вы сможете использовать любую из других функций Xbox Live Stat, и просто инициализирует необходимые библиотеки в системе. Аргумент "user_id" является первичным идентификатором пользователя, возвращаемым функцией xboxlive_get_user(), в то время как "service_config" и "title_id" - уникальным идентификатором для вашей игры в Xbox Live Dev Center.

Обозначение в руководстве — `xboxlive_stats_setup(user_id, service_config_id, title_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя, который нужно проверить. |
| service_config_id | String | Это струна config_id для игры. |
| title_id | String | Уникальный идентификатор для вашей игры в Центре Xbox Dev. |

Эта функция предназначена только для использования в статистических данных о событиях (2013 год).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_setup.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_stats_setup.htm)

<a id="p-f75e32f4941f"></a>

## UWP And Xbox Live

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. ВАЖНЕЙШАЯ функциональность ПВП в настоящее время устарела, поскольку целевой показатель ПВП более не существует в GameMaker году.

Для функций Xbox Live на платформе Xbox просьба обращаться к документации Xbox Runner.

Для документации на Xbox Live функциональность на платформах, кроме Xbox, см.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/UWP_And_XBox_Live.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/UWP_And_XBox_Live.htm)

<a id="p-79584966f097"></a>

## Users And Accounts

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Этот раздел предназначен для пользователей, которые имеют доступ к Xbox платформам и намечают функции Xbox Live, которые могут использоваться для работы с пользователями и пользовательскими счетами.

Xbox One позволяет нескольким пользователям одновременно подписываться на консоли.

Для использования со счетами XBox Live существуют следующие функции:

ПРИМЕЧАНИЕ: Следует отметить, что идентификатор пользователя является уникальным для каждого индивида и сохраняется в различных консолях, так что если один и тот же пользователь указывает на двух различных устройствах, то этот идентификатор пользователя будет одинаковым.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/Users_And_Accounts.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/Users_And_Accounts.htm)

<a id="p-0d33fe835006"></a>

## xboxlive_agegroup_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвращает одну из четырех постоянных (указанных ниже) для указания возраста, присвоенного указанному идентификатору пользователя.

Обозначение в руководстве — `xboxlive_agegroup_for_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя (указатель) для проверки |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_agegroup_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_agegroup_for_user.htm)

<a id="p-04370724946e"></a>

## xboxlive_gamedisplayname_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно получить имя дисплея - как строки - из написанного идентификатора пользователя. Обратите внимание, что если пользователь локальный, то возвращенное значение является просто струной их имени дисплея, но если это удаленный пользователь, то тогда строкой будет их геймерга, который затем может использоваться, например, для мутации/невключения в голосовом чате.

Обозначение в руководстве — `xboxlive_gamedisplayname_for_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя, который нужно проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_gamedisplayname_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_gamedisplayname_for_user.htm)

<a id="p-93d7b377d682"></a>

## xboxlive_gamerscore_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвращает XBox Live Gamerscore для данного идентификатора пользователя.

Обозначение в руководстве — `xboxlive_gamerscore_for_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя (указатель) для проверки |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_gamerscore_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_gamerscore_for_user.htm)

<a id="p-2304a865a272"></a>

## xboxlive_gamertag_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция получит Gamer Tag для текущего пользователя. Обратите внимание, что эта функция действительна только в том случае, если пользователь подписан и как таковой вы должны сделать проверку для этого с использованием функции xboxlive_user_is_signed_in() до запроса Gamer Tag.

Обозначение в руководстве — `xboxlive_gamertag_for_user();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_gamertag_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_gamertag_for_user.htm)

<a id="p-9b9cb7b75845"></a>

## xboxlive_generate_player_session_id

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция создаст уникальную строку (содержащую GUID) для текущего сеанса игрока. Затем она может быть использована с функцией xboxlive_fire_event().

Обозначение в руководстве — `xboxlive_generate_player_session_id();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_generate_player_session_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_generate_player_session_id.htm)

<a id="p-6d0c1619133d"></a>

## xboxlive_get_activating_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно получить идентификатор пользователя для пользователя, который запустил игру с консоли.

Обозначение в руководстве — `xboxlive_get_activating_user();`.

ПРИМЕЧАНИЕ: Как вы используете этот указатель будет зависеть от того, что вы хотите сделать в игре, но вы не должны полагаться на него как на текущий игровой идентификатор пользователя, поскольку активирующий пользователь может выпустить из игры во время игры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_get_activating_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_get_activating_user.htm)

<a id="p-65bf93c64cef"></a>

## xboxlive_get_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно получить идентификатор пользователя для индексированного пользователя. Если пользователь не существует, функция возвращает константу pointer_null вместо этого.

Обозначение в руководстве — `xboxlive_get_user(index);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| index | Real | Индекс (всего) для получения идентификатора пользователя. |

IMPORTANT: Эта функция должна использоваться только с xboxlive_get_user_count() - не использовать ее с контроллерами игры. Используйте вместо этого xboxlive_user_for_pad().

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_get_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_get_user.htm)

<a id="p-5513aaf63cca"></a>

## xboxlive_get_user_count

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно найти общее число пользователей, зарегистрированных в системе XBox. Отчётное значение будет равно полному значению от 0 до N, где N - число зарегистрированных пользователей -1.

Обозначение в руководстве — `xboxlive_get_user_count();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_get_user_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_get_user_count.htm)

<a id="p-70e1ec364265"></a>

## xboxlive_pad_count_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно узнать, сколько «лоток» активированы для текущего пользователя (подробнее см. xboxlive_pad_for_user().

Обозначение в руководстве — `xboxlive_pad_count_for_user(user_id, slot);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя (указатель) для проверки |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_pad_count_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_pad_count_for_user.htm)

<a id="p-102a9c45ea0d"></a>

## xboxlive_pad_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. У пользователей Xbox могут быть различные блоки, на которые можно было бы настроиться для их идентификатора пользователя, каждый из которых заполняет "лоток". Эти слоты пронумерованы от 0 и могут иметь любой индекс, поэтому 0 можно было бы назначить на строку 3, а слот 1 можно было бы назначить на строку 2.

Обозначение в руководстве — `xboxlive_pad_for_user(user_id, slot);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя (указатель) для проверки |
| slot | Real | Индекс (всего) слота контроллера игры для проверки |

Обратите внимание, что если лоток в любом слоте становится неактивным, то позднее слоты «скользнет» в вакантное положение, так что если у вас есть три активных лотка, отведенных слоткам 0, 1 и 2, и слот в слотке 0 не работает, слота 1 и будет теперь слотнами 0 и 1, то слот 0 всегда должен содержать активную площадку, если только все лотки не выключены (и в этом случае она вернется -1).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_pad_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_pad_for_user.htm)

<a id="p-1301f5623c82"></a>

## xboxlive_reputation_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно получить рейтинг репутации Xbox Live для данного идентификатора пользователя.

Обозначение в руководстве — `xboxlive_reputation_for_user(requesting_user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| requesting_user_id | — | Идентификатор пользователя (направитель) пользователя для проверки |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_reputation_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_reputation_for_user.htm)

<a id="p-8273513dcf41"></a>

## xboxlive_set_rich_presence

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция установит струну присутствия для данного пользователя. Строка Rich Perence показывает игровую активность пользователя после имени игры, которую играет пользователь, разделённой дефисом.

Обозначение в руководстве — `xboxlive_set_rich_presence(user_id, is_user_active, rich_presence_string, [service_config_id]);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя, который нужно проверить. |
| is_user_active | Boolean | Пометьте пользователя как активного или нет. |
| rich_presence_string | String | Использование ID с большой струной присутствия (определяемого в Центре партнеров - максимум 50 знаков) |
| service_config_id | String | ФАКУЛЬТАТИВНО Это config_id струна для игры. |

При использовании этой функции вы должны предоставить пользовательский идентификатор, и затем вы можете указать пользователя как активного в игре или нет (используя true/false).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_set_rich_presence.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_set_rich_presence.htm)

<a id="p-0b4f92db8472"></a>

## xboxlive_show_account_picker

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция будет открыта для XBox Scount Picker, чтобы пользователь мог записаться, если они не подписаны (если они являются функцией, то ничего не будут делать). Заметьте, что эта функция применима только при использовании UWP, построенной на ПК, а не Xbox, для запуска игры на Xbox, которую пользователь должен уже подписать.

Обозначение в руководстве — `xboxlive_show_account_picker();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_show_account_picker.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_show_account_picker.htm)

<a id="p-35423271ed51"></a>

## xboxlive_show_profile_card_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно запросить, чтобы XBox показал карту профиля для идентификатора пользователя. Функция требует как идентификатор пользователя для пользователя, который запрашивает информацию, так и идентификатор пользователя для цели и получения карточки профиля.

Обозначение в руководстве — `xboxlive_show_profile_card_for_user(requesting_user_id, target_user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| requesting_user_id | — | Идентификатор пользователя (указатель) запрашивающего пользователя |
| target_user_id | — | Идентификатор пользователя (указатель) для получения карточки профиля пользователя |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_show_profile_card_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_show_profile_card_for_user.htm)

<a id="p-ad9c3a544492"></a>

## xboxlive_sponsor_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция позволяет получить идентификатор спонсора данного пользователя.

Обозначение в руководстве — `xboxlive_sponsor_for_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя, который нужно проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_sponsor_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_sponsor_for_user.htm)

<a id="p-2b04a99a1890"></a>

## xboxlive_sprite_add_from_gamerpicture

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно получить изображение геймера для данного идентификатора пользователя. Функция работает асинхронно, и она запустит снимок загруженного асинхронного события, чтобы сообщить вам, что функция завершена (как в HTML5/URL звонит на sprite_add()).

Обозначение в руководстве — `xboxlive_sprite_add_from_gamerpicture(user_id, imagesize, xorig, yorig);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | ID пользователя (направляющий сигнал) для получения изображения геймера |
| imagesize | Real | Размер пикселей изображения спрайта, подлежащего возврату |
| xorig | Real | Укажите положение x происхождения в спрайте изображения |
| yorig | Real | Указать положение y происхождения в спрайте изображения |

ПРИМЕЧАНИЕ: При динамической загрузке изображения спрайта в игру во время запуска вы должны не забывать удалить его снова, используя sprite_delete(), когда это больше не требуется, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разрушит ее.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_sprite_add_from_gamerpicture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_sprite_add_from_gamerpicture.htm)

<a id="p-80941f03f03e"></a>

## xboxlive_user_for_pad

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвращает идентификатор пользователя, связанный с указанным значением индекса контроллера игры, или pointer_null, если пользователь не связан с ним. Обратите внимание, что эта функция должна использоваться только с индексами контроллеров игры, а не с xboxlive_get_user_count().

Обозначение в руководстве — `xboxlive_user_for_pad(pad_index);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| pad_index | — | Индекс (всего) слота контроллера игры для проверки |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_for_pad.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_for_pad.htm)

<a id="p-9fe1f1958fa2"></a>

## xboxlive_user_id_for_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция преобразует идентификатор пользователя в строку.

Обозначение в руководстве — `xboxlive_user_id_for_user(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя, который нужно проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_id_for_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_id_for_user.htm)

<a id="p-dafa944bf3bd"></a>

## xboxlive_user_is_active

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно проверить, находится ли данный идентификатор пользователя в списке пользователей, использующих сейчас консоль, и функция возвратит true, если они есть, или false иначе. Вы можете получить идентификатор пользователя с функцией xboxlive_get_user().

Обозначение в руководстве — `xboxlive_user_is_active(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя, который нужно проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_active.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_active.htm)

<a id="p-fcd72635c5ee"></a>

## xboxlive_user_is_guest

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция будет возвращена true, если данный идентификатор пользователя является гостем и false, если нет. Вы можете получить идентификатор пользователя с функцией xboxlive_get_user().

Обозначение в руководстве — `xboxlive_user_is_guest(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя, который нужно проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_guest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_guest.htm)

<a id="p-9597ee2df40e"></a>

## xboxlive_user_is_remote

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция будет проверять данный идентификатор пользователя и возвращать true, если игрок является дистанционным игроком, или false в ином случае.

Обозначение в руководстве — `xboxlive_user_is_remote(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | — | Идентификатор пользователя, который нужно проверить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_remote.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_remote.htm)

<a id="p-77531033f18a"></a>

## xboxlive_user_is_signed_in

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция будет проверять, подписан ли пользователь и возвращен ли true, если есть, и false иначе. Если пользователь не подписан, вы можете позвонить в функцию xboxlive_show_account_picker() для открытия счетчика и вызвать его.

Обозначение в руководстве — `xboxlive_user_is_signed_in();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_signed_in.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_signed_in.htm)

<a id="p-5d4e7c03a7b2"></a>

## xboxlive_user_is_signing_in

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция проверяет, находится ли пользователь в процессе подписания и возвращения true, если это так, и false - иначе.

Обозначение в руководстве — `xboxlive_user_is_signing_in();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_signing_in.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Users_And_Accounts/xboxlive_user_is_signing_in.htm)

<a id="p-8ac77988f01d"></a>

## uwp_check_privilege

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно проверить, имеет ли данный пользователь выбранную привилегию. Функция возвращает true или false в системном асинхронном событии в зависимости от того, включена ли привилегия или нет, и если вы ставите аргумент attempt_resolution на true и привилегию не работает, она также откроет системный диалог (расходует время на игру), чтобы побудить пользователя усовершенствовать аккаунт или что-то еще, что требуется для получения привилегии.

Обозначение в руководстве — `uwp_check_privilege(user_id, privilege, attempt_resolution);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя проверить. |
| privilege | UWP Privilege Constant | Описание выше). |
| attempt_resolution | Boolean | Включить попытку принятия резолюции, если она установлена до true, или проигнорировать, если установлен до false. |

Для получения привилегии вы должны использовать один из следующих привилегий UWP Contrests:

После вызова функции, на XBox One она запустит асинхронную систему, когда будет получен результат обратного вызова, который будет иметь специальную DS карту async_load.

Если тип события связан с этой функцией, то при вызове функции на XBox будут также установлены следующие дополнительные ключи:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_check_privilege.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_check_privilege.htm)

<a id="p-abbf58833c1f"></a>

## uwp_is_constrained

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция будет возвращена true, если игра работает в режиме ограничения ресурсов или false, если она работает нормально. Режим ограничения ресурсов может быть активирован, когда игра не имеет фокуса, и в этом режиме игра сократила ресурсы GPU.

Обозначение в руководстве — `uwp_is_constrained();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_is_constrained.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_is_constrained.htm)

<a id="p-54813219b550"></a>

## uwp_is_suspending

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвратит true для одного рамы (и false в противном случае) таким же образом, как и os_is_paused(). Затем у игры есть секунда, чтобы сохранить состояние игры, прежде чем она может быть прекращена системой.

Обозначение в руководстве — `uwp_is_suspending();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_is_suspending.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_is_suspending.htm)

<a id="p-9bbfe2fff176"></a>

## uwp_license_trial_time_remaining

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция возвращает приблизительное количество секунд до истечения срока испытания. Значение, возвращенное этой функцией, бессмысленно, если испытание не основано на времени или если игра не работает в режиме испытания.

Обозначение в руководстве — `uwp_license_trial_time_remaining();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_license_trial_time_remaining.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_license_trial_time_remaining.htm)

<a id="p-9dd923801dcf"></a>

## uwp_license_trial_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция вернет идентификатор пользователя, чья лицензия на пробу используется в настоящее время, или она вернет pointer_null, если пользователь не активен или если игра не в режиме эксперимента.

Обозначение в руководстве — `uwp_license_trial_user();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_license_trial_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_license_trial_user.htm)

<a id="p-2e403a639da2"></a>

## uwp_license_trial_version

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Функция служит для проверки того, имеет ли игра разрешение на пробу или нет. Если это функция, то она вернется true или false в ином случае.

Обозначение в руководстве — `uwp_license_trial_version();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_license_trial_version.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_license_trial_version.htm)

<a id="p-009fc418c19d"></a>

## uwp_show_help

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция запускает приложение помощи Xbox One, которое будет отображать файлы помощи вашей игры (который является файлом формата HTML, который вы ранее загрузили в портал XBox Разработчик). Обратите внимание, что идентификатор пользователя указан при вызове этой функции, чтобы локальная информация пользователя могла быть использована при его отображении.

Обозначение в руководстве — `uwp_show_help(user_id);`.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| user_id | Xbox User ID | Идентификатор пользователя, чтобы открыть файл. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_show_help.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_show_help.htm)

<a id="p-f18c7a512462"></a>

## uwp_suspend

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. Эта функция указывает на систему, что приложение закончило сохранение данных после обнаружения запроса о подвеске. Назвать эту функцию является требованием для представления Xbox One, и она всегда должна использоваться в сочетании с функцией uwp_is_suspending(), как показано в примере ниже.

Обозначение в руководстве — `uwp_suspend();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_suspend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_suspend.htm)

<a id="p-526986e10987"></a>

## uwp_was_closed_by_user

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно выяснить, была ли игра ранее отключена пользователем во время игры (т.е. она была прекращена правильно, а не системой). Если она была, то функция возвратит true, в противном случае она вернется false.

Обозначение в руководстве — `uwp_was_closed_by_user();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_was_closed_by_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_was_closed_by_user.htm)

<a id="p-6f494b2e0586"></a>

## uwp_was_terminated

**Платформенная справка.** Наличие статьи не гарантирует поддержку вызова выбранным экспортёром. С помощью функции можно выяснить, была ли игра ранее отключена системой (т.е. это не первая загрузка игры). Если это было тогда функция возвратит true, в противном случае она вернется false.

Обозначение в руководстве — `uwp_was_terminated();`.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_was_terminated.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/uwp_was_terminated.htm)
