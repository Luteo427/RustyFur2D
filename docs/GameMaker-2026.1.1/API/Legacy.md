# Legacy

[Алфавитный указатель](../Функции.md)

## achievement_available

`achievement_available()` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция будет возвращена true, если пользователь в настоящее время подключен к интернету и выбранная система лидерства и достижения будет доступна, иначе она вернется false.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the user is currently connected to the internet and the chosen leaderboard and achievement system is available, otherwise it will return false.

</details>

## achievement_event

`achievement_event(stringid)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт событие подсистеме достижений. Содержимое события определяется интерфейсом сервиса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stringid` | `String` | Обязательный | Строковый идентификатор. |

## achievement_get_challenges

`achievement_get_challenges()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция будет направлять серверу запрос на информацию о всех текущих вызовах и будет приводить к повторному вызову Social Asynchroon Action, в котором содержится карта async_load с соответствующими парами ключей/значений. Идентификационный ключ этой DS Карты используется для идентификации правильного обратного вызова (в случае любого конкретного асинхронного события может существовать несколько пусковых функций) и будет совмещен с постоянным achievement_challenge_list_received, а также рядом других пар ключей/значения для каждого вызова.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send a request to the server for information on all current challenges and will trigger a callback Social Asynchronous Event which contains the async_load map populated with the relevant key/value pairs. The id key of this DS Map is used to identify the correct callback (there can be more than one trigger function for any given asynchronous event), and will be paired with the constant achievement_challenge_list_received as well as a number of other key/value pairs for each challenge.

</details>

## achievement_get_info

`achievement_get_info(userid)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Запрашивает сведения у подсистемы достижений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `userid` | `Undefined` | Обязательный | Идентификатор пользователя. |

## achievement_get_pic

`achievement_get_pic(char)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция отправит запрос на сервер для изображения игрока или друга и запустит обратный вызов Social Asynchroon Action, в котором содержится карта async_load с соответствующими парами ключей/значений. Идентификационный ключ этой DS Карты используется для идентификации правильного обратного вызова (в случае любого конкретного асинхронного события может существовать несколько пусковых функций) и будет совмещен с константой achievement_pic_loaded, а также рядом других пар ключей/значений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `char` | `Real` | Обязательный | Идентификатор лица, которому нужно получить изображение (либо из списка друзей, либо из списка лидеров) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send a request to the server for the image of a player or a friend and will trigger a callback Social Asynchronous Event which contains the async_load map populated with the relevant key/value pairs. The id key of this DS Map is used to identify the correct callback (there can be more than one trigger function for any given asynchronous event), and will be paired with the constant achievement_pic_loaded as well as a number of other key/value pairs.

`char` — The id of the person to get the image of (either from a friends list or a leaderboard)

</details>

## achievement_increment

`achievement_increment(name, value)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Игры могут иметь достижения без значения завершения, и поэтому вы можете использовать эту функцию для увеличения этих достижений на определенную сумму. На Android вы отправляете идентификатор достижения как строки (это уникальный идентификатор достижения, который был присвоен при установлении достижения), в то время как на всех других платформах вы подаете определенное имя достижения как строки, и затем вы даете фактическое значение достижения для увеличения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название/идентификатор достижения. |
| `value` | `Any` | Обязательный | Значение, которое должно быть отправлено в качестве прибавки. |

Подсказка имён компилятора — `achievement_increment(achievement_name,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Games can have achievements with no completion value and so you can use this function to increment those achievement by a given amount. On Android, you send the ID of the achievement as a string (this is the unique achievement ID that got assigned when you set up the achievement), while on all other platforms you supply the defined achievement name as a string, and then you give the actual achievement value to increment by.

`name` — The name/id of the achievement.

`value` — The value to be sent as an increment.

</details>

## achievement_load_friends

`achievement_load_friends()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция будет направлять запрос на сервер для получения информации обо всех записях, зарегистрированных друзьями-пользователями, и будет приводить к повторному вызову Social Asynchronous, в котором содержится карта async_load с соответствующими парами ключей/значений. Идентификационный ключ этой DS Карты используется для идентификации правильного обратного звонка (в случае любого асинхронного события может быть предусмотрено несколько пусковых функций) и будет совмещен с константой achievement_friends_info, а также рядом других пар ключей/значений для каждого друга.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send a request to the server for information on all the logged in users friends and will trigger a callback Social Asynchronous Event which contains the async_load map populated with the relevant key/value pairs. The id key of this DS Map is used to identify the correct callback (there can be more than one trigger function for any given asynchronous event), and will be paired with the constant achievement_friends_info as well as a number of other key/value pairs for each friend.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_friends.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_friends.htm)

## achievement_load_leaderboard

`achievement_load_leaderboard(ident, minindex, maxindex, filter)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

ниже)

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ident` | `String` | Обязательный | Уникальный идентификатор головной доски, показываемый на приборной панели разработчика. |
| `minindex` | `Real` | Обязательный | Начальное значение индекса для получения данных на лидерском уровне. |
| `maxindex` | `Real` | Обязательный | Максимальное значение индекса для получения данных на лидерском уровне. |
| `filter` | `String` | Обязательный | Отфильтровать результаты до тех, кто в списке твоих друзей, или для всех игроков |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

below)

`ident` — The unique ID of the leaderboard as shown on the developer dashboard.

`minindex` — The starting index value to get the leaderboard data from.

`maxindex` — The maximum index value to get the leaderboard data from.

`filter` — Whether to filter the results to those that are on your friends list or to all players

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_leaderboard.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_load_leaderboard.htm)

## achievement_load_progress

`achievement_load_progress()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция направит серверу запрос о предоставлении информации о всех имеющихся достижениях. Она запустит вызов Social Asynchroon Action, который содержит async_load карту, населенную соответствующими парами ключей/значений. Идентификационный ключ этой DS Карты используется для идентификации правильного обратного звонка (в случае любого конкретного асинхронного события может существовать несколько пусковых функций) и будет совмещен с константой achievement_achievement_info, а также рядом других пар ключей/значений для каждого игрока.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send a request to the server for information on all available achievements. It will trigger a callback Social Asynchronous Event which contains the async_load map populated with the relevant key/value pairs. The id key of this DS Map is used to identify the correct callback (there can be more than one trigger function for any given asynchronous event), and will be paired with the constant achievement_achievement_info as well as a number of other key/value pairs for each player.

</details>

## achievement_login

`achievement_login()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Данная функция регистрирует пользователя в соответствующем руководстве и службе достижения результатов. Если сервис не доступен, пользователь регистрируется в игровом центре, и все достижения и оценки хранятся на устройстве, с тем чтобы при наличии фактического сервиса эти данные можно было загрузить. Эта функция вызовет обратное соц. асинхронное событие, в котором содержится карта async_load с соответствующими парами ключей/значений. Идентификационный ключ этой карты DS используется для идентификации правильного обратного вызова (в каждом асинхронном событии может быть несколько пусковых функций) и будет совмещен с константой achievement_our_info, а также рядом других пар ключей/значений для каждого вызова.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function logs the user into appropriate leaderboard and achievement service. If the service is not available, the user is logged into a "pretend" game centre and all achievements and scores are stored on the device so that when the actual service is available, these details can be uploaded. The function will trigger a callback Social Asynchronous Event which contains the async_load map populated with the relevant key/value pairs. The id key of this DS Map is used to identify the correct callback (there can be more than one trigger function for any given asynchronous event), and will be paired with the constant achievement_our_info as well as a number of other key/value pairs for each challenge.

</details>

## achievement_login_status

`achievement_login_status()` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция в настоящее время полезна только для Google Play на платформе Android. Она будет проверять, зарегистрирован ли пользователь уже в Google сервисы, и в этом случае он возвратит true или нет, возвращая false. Если он возвратит true, нет необходимости звонить в функцию achievement_login().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is currently only useful for Google Play on the Android platform. It will check to see if the user is already logged into Google services, in which case it will return true, or not, returning false. If it returns true there is no need to call the achievement_login() function.

</details>

## achievement_logout

`achievement_logout()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция позволяет зарегистрироваться пользователю из выбранной доски для руководства и службы достижения результатов. Это позволит предотвратить все дальнейшие достижения и оценки.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function logs the user out of the chosen leaderboard and achievement service. This will stop all further achievements and scores from being recorded.

</details>

## achievement_post

`achievement_post(achievement, percent)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Вы можете использовать эту функцию, чтобы отправить свои достижения в выбранный список лидеров и службу достижения результатов. На Android вам понадобится идентификатор достижения как строки (это уникальный идентификатор достижения, который был присвоен при написании достижения), в то время как на всех других платформах вы предлагаете имя достижения в качестве строки, а затем вы даете процент, который вы закончили для получения достижения (0 - нет, 100 - выполнено). Функция будет приводить в действие Social Asynchroonism, где возвращенная async_load DS карта будет иметь следующие пары ключей/значений:

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `achievement` | `String` | Обязательный | Название/ID достижения. |
| `percent` | `Real` | Обязательный | Процентная доля выполненных мероприятий. |

Подсказка имён компилятора — `achievement_post(achievement_name,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to send your achievements to the chosen leaderboard and achievement service. On Android you will need the the ID of the achievement as a string (this is the unique achievement ID that got assigned when you set up the achievement), while on all other platforms you supply the achievement name as a string, and then you give the percentage that you have completed towards getting the achievement (0 - None, 100 - Completed). The function will trigger a Social Asynchronous Event where the returned async_load DS map will have the following key/value pairs:

`achievement` — The name/ID of the achievement.

`percent` — The percentage of the achievement completed.

</details>

## achievement_post_score

`achievement_post_score(leaderboard, score)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Вы можете использовать эту функцию, чтобы отправить свой счёт в выбранный список лидеров и службу достижения результатов. На Android вы отправите идентификатор таблицы баллов как строки (это уникальный идентификатор лидера, который был присвоен при настрое лидерской доске), в то время как на всех других платформах вы подаете определенное имя лидера в качестве строки, а затем вы даете фактическое счётное значение. Функция запустит Social Asynchronous Action, где возвращенная async_load DS карта будет иметь следующие пары ключей/значений:

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `leaderboard` | `String` | Обязательный | Название/ID головной доски. |
| `score` | `Real` | Обязательный | Счёт, который нужно отправить. |

Подсказка имён компилятора — `achievement_post_score(score_name,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to send your score to the chosen leaderboard and achievement service. On Android, you send the ID of the score table as a string (this is the unique leaderboard ID that got assigned when you set up the leaderboard), while on all other platforms you supply the defined leaderboard name as a string, and then you give the actual score value. The function will trigger a Social Asynchronous Event where the returned async_load DS map will have the following key/value pairs:

`leaderboard` — The name/ID of the leaderboard.

`score` — The score to be sent.

</details>

## achievement_reset

`achievement_reset()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция перенаправит все достижения на их первоначальные значения для игры. Эта функция предоставляется как функция отладки, и не рекомендуется разрешать конечному пользователю делать это в ваших играх.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will reset all achievements back to their initial values for the game. This function is provided as a debug function and it is not recommended that you permit the end-user to do this in your games.

</details>

## achievement_send_challenge

`achievement_send_challenge(playerid, challengeid, score, type, message)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция отправит вызов через сеть выбранному игроку. Вы можете получить плейер с помощью achievement_load_friends() или achievement_load_leaderboard() функций, и вы также должны предоставить вызов, который является уникальным значением, полученным при вызове, когда вы создали его на вашей панели iTunes Connect или Google Play. Вы также должны представить счёт, и короткое текстовое сообщение, а также установить тип вызова. Это может быть одна из следующих констант:

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `playerid` | `Real` | Обязательный | Уникальный идентификатор игрока для вызова. |
| `challengeid` | `Real` | Обязательный | Уникальный идентификатор вызова (как он найден на приборной панели поставщика). |
| `score` | `Real` | Обязательный | Счёт, который надо побить. |
| `type` | `Real` | Обязательный | - тип вызова, который будет выдаваться - один из двух постоянных. |
| `message` | `String` | Обязательный | Послание, которое нужно приложить к вызову. |

Подсказка имён компилятора — `achievement_send_challenge(to,challengeid,score,type,msg)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will send a challenge across the network to the chosen player. You can get the playerid using the achievement_load_friends() or the achievement_load_leaderboard() functions and you must also supply the challengeid which is the unique value given the challenge when you created it on your iTunes Connect or Google Play dashboard. You must also supply a score, and a short text message as well as set the challenge type. This can be one of the following constants:

`playerid` — The unique ID of the player to challenge.

`challengeid` — The unique challenge ID (as found on the provider dashboard).

`score` — The score to beat.

`type` — the type of challenge to be issued - one of two constants.

`message` — The message to attach to the challenge.

</details>

## achievement_show

`achievement_show(type, val)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Открывает интерфейс достижений поддерживаемого сервиса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Undefined` | Обязательный | Вид запрашиваемого элемента или операции. |
| `val` | `Undefined` | Обязательный | Передаваемое значение. |

## achievement_show_achievements

`achievement_show_achievements()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция откроет страницу достижений для выбранной платформы. Обратите внимание, что это асинхронная функция, т.е. ваша игра будет продолжать работать на фоне, пока страница достижений пока показана. Поэтому вы должны быть осторожны, где вы используете эту игру и убедитесь, что вы задержите игру или только позволите ее показать в тех областях вашей игры, где она не будет мешать игровой игре.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will open the achievements page for the chosen platform. Please note that this is an asynchronous function, i.e.: your game will continue to run in the background while the achievements page is being shown. As such, you should be careful where you use this and make sure to pause the game or only permit it to be shown in areas of your game where it will not interfere with the game-play.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_show_achievements.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/UWP_And_XBox_Live/Stats_And_Leaderboards/xboxlive_achievement_show_achievements.htm)

## achievement_show_challenge_notifications

`achievement_show_challenge_notifications(receive, local, remote)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

С помощью функции можно показать или убрать различные «тосты» всплывающие уведомления, касающиеся проблем. Когда будут установлены аргументы на true, эти сообщения будут появляться, информируя игрока о любых местных или удаленных вызовах, которые были получены, а также о тех вызовах, которые были завершены, и ставя их на false, будут подавлять эти уведомления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `receive` | `Bool` | Обязательный | Показать проблемы, которые были вскрыты (true) или нет (false). |
| `local` | `Bool` | Обязательный | Показать завершенные локальные вызовы (true) или нет (false). |
| `remote` | `Bool` | Обязательный | Показать завершенные дистанционные задачи, всплывающие (true) или нет (false). |

Подсказка имён компилятора — `achievement_show_challenge_notifications(receive_challenge,local_complete,remote_complete)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can show, or suppress, the various different "toast" pop-up notifications relating to challenges. When the arguments are set to true these messages will appear, informing the player of any local or remote challenges received as well as those challenges that have been completed, while setting them to false will suppress these notifications.

`receive` — Show challenges received pop-up (true) or not (false).

`local` — Show completed local challenges pop-up (true) or not (false).

`remote` — Show completed remote challenges pop-up (true) or not (false).

</details>

## achievement_show_leaderboards

`achievement_show_leaderboards()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция откроет страницу на доске для выбранной платформы. Обратите внимание, что это асинхронная функция, т.е. ваша игра будет продолжать работать на фоне, пока показана страница на доске. Поэтому вы должны быть осторожны, когда используете эту игру и убедитесь, что она затормозит или позволит показать только те области вашей игры, где она не будет мешать игровой игре.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will open the leaderboards page for the chosen platform. Please note that this is an asynchronous function, i.e.: your game will continue to run in the background while the leaderboards page is being shown. As such, you should be careful where you use this and make sure to pause the game or only permit it to be shown in areas of your game where it will not interfere with the game-play.

</details>

## ads_disable

`ads_disable(num)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Отключает показ рекламы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `num` | `Real` | Обязательный | Числовое значение. |

## ads_enable

`ads_enable(x, y, num)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Включает показ рекламы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координата по оси X. |
| `y` | `Real` | Обязательный | Координата по оси Y. |
| `num` | `Real` | Обязательный | Числовое значение. |

## ads_engagement_active

`ads_engagement_active()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет, идёт ли рекламное взаимодействие.

## ads_engagement_available

`ads_engagement_available()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет доступность рекламного взаимодействия.

## ads_engagement_launch

`ads_engagement_launch()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запускает рекламное взаимодействие.

## ads_event

`ads_event(stringid)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт событие рекламному сервису.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stringid` | `String` | Обязательный | Строковый идентификатор. |

## ads_event_preload

`ads_event_preload(stringid)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает предварительную загрузку рекламного события.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stringid` | `String` | Обязательный | Строковый идентификатор. |

## ads_get_display_height

`ads_get_display_height(slotnum)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает высоту области рекламы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slotnum` | `Real` | Обязательный | Номер слота. |

## ads_get_display_width

`ads_get_display_width(slotnum)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает ширину области рекламы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slotnum` | `Real` | Обязательный | Номер слота. |

## ads_interstitial_available

`ads_interstitial_available()` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет готовность полноэкранного межстраничного объявления.

## ads_interstitial_display

`ads_interstitial_display()` → `Bool`

**Статус** — устаревшее объявление, Pure=`false`.

Показывает межстраничное объявление.

## ads_move

`ads_move(x, y, slotnum)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Перемещает область объявления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координата по оси X. |
| `y` | `Real` | Обязательный | Координата по оси Y. |
| `slotnum` | `Real` | Обязательный | Номер слота. |

## ads_set_reward_callback

`ads_set_reward_callback(callback)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт обратный вызов для выдачи рекламного вознаграждения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `callback` | `Asset.Script` | Обязательный | Обработчик обратного вызова. |

## ads_setup

`ads_setup(user_uuid, ad_app_key)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает подключение рекламного сервиса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `user_uuid` | `Real` | Обязательный | Уникальный идентификатор пользователя. |
| `ad_app_key` | `String` | Обязательный | Ключ приложения у рекламного сервиса. |

## audio_music_gain

`audio_music_gain(value, time)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Меняет уровень громкости музыкального воспроизведения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `value` | `Asset.GMSound` | Обязательный | Передаваемое значение. |
| `time` | `Real` | Обязательный | Время, передаваемое операции. |

## audio_music_is_playing

`audio_music_is_playing()` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет состояние воспроизведения музыки.

## audio_pause_music

`audio_pause_music()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Приостанавливает музыкальное воспроизведение.

## audio_play_music

`audio_play_music(soundid, loops)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Начинает воспроизведение музыки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `soundid` | `Asset.GMSound` | Обязательный | Идентификатор звука. |
| `loops` | `Bool` | Обязательный | Управляет циклическим воспроизведением. |

## audio_resume_music

`audio_resume_music()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Продолжает приостановленное воспроизведение музыки.

## audio_stop_music

`audio_stop_music()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Останавливает музыкальное воспроизведение.

## audio_system

`audio_system()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Запрашивает сведения об используемой звуковой системе.

## iap_acquire

`iap_acquire(product_id, payload)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает покупку продукта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `product_id` | `Any` | Обязательный | Идентификатор продукта в магазине. |
| `payload` | `Any` | Обязательный | Передаваемые данные события. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_activate

`iap_activate(ds_list)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Инициализирует систему покупок.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ds_list` | `Id.DsList` | Обязательный | Дескриптор списка DS. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_consume

`iap_consume(product_id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Помечает расходуемую покупку как использованную.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `product_id` | `Any` | Обязательный | Идентификатор продукта в магазине. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_enumerate_products

`iap_enumerate_products(ds_list)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Запрашивает перечень продуктов магазина.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ds_list` | `Id.DsList` | Обязательный | Дескриптор списка DS. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_product_details

`iap_product_details(product_id, ds_map)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Запрашивает сведения о продукте.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `product_id` | `Any` | Обязательный | Идентификатор продукта в магазине. |
| `ds_map` | `Id.DsMap` | Обязательный | Дескриптор карты DS. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_purchase_details

`iap_purchase_details(purchase_id, ds_map)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Запрашивает сведения о покупке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `purchase_id` | `Undefined` | Обязательный | Идентификатор покупки. |
| `ds_map` | `Undefined` | Обязательный | Дескриптор карты DS. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_restore_all

`iap_restore_all()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает восстановление покупок.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## iap_status

`iap_status()` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Запрашивает состояние системы встроенных покупок.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/In_App_Purchases/In_App_Purchases.htm)

## layer_tile_alpha

`layer_tile_alpha(tile_element_id, alpha)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт прозрачность отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `alpha` | `Real` | Обязательный | Прозрачность. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_blend

`layer_tile_blend(tile_element_id, col)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт цвет смешивания отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `col` | `Constant.Color` | Обязательный | Цвет. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_change

`layer_tile_change(tile_element_id, sprite)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Меняет изображение отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `sprite` | `Asset.GMSprite` | Обязательный | Ресурс спрайта. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_create

`layer_tile_create(layer_id, x, y, tileset, left, top, width, height)` → `Id.TileElementId`

**Статус** — устаревшее объявление, Pure=`false`.

Создаёт отдельный тайловый элемент на слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Идентификатор слоя. |
| `x` | `Real` | Обязательный | Координата по оси X. |
| `y` | `Real` | Обязательный | Координата по оси Y. |
| `tileset` | `Asset.GMTileSet` | Обязательный | Ресурс набора тайлов. |
| `left` | `Real` | Обязательный | Левая граница области. |
| `top` | `Real` | Обязательный | Верхняя граница области. |
| `width` | `Real` | Обязательный | Ширина. |
| `height` | `Real` | Обязательный | Высота. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_destroy

`layer_tile_destroy(tile_element_id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Удаляет отдельный тайловый элемент со слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_exists

`layer_tile_exists(layer_id, tile_element_id)` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет существование тайлового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | Идентификатор слоя. |
| `tile_element_id` | `Id.TileMapElement` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

Подсказка имён компилятора — `layer_tile_exists(layer_id,tile_element_id,...)`.

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_alpha

`layer_tile_get_alpha(tile_element_id)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает прозрачность отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_blend

`layer_tile_get_blend(tile_element_id)` → `Constant.Color`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает цвет смешивания отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_region

`layer_tile_get_region(tile_element_id)` → `Array[Real]`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает область исходного изображения отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_sprite

`layer_tile_get_sprite(tile_element_id)` → `Asset.GMSprite`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает исходный спрайт отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_visible

`layer_tile_get_visible(tile_element_id)` → `Bool`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает видимость отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_x

`layer_tile_get_x(tile_element_id)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает координату X отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_xscale

`layer_tile_get_xscale(tile_element_id)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает масштаб по X отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_y

`layer_tile_get_y(tile_element_id)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает координату Y отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_get_yscale

`layer_tile_get_yscale(tile_element_id)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Возвращает масштаб по Y отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_region

`layer_tile_region(tile_element_id, left, top, width, height)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт область исходного изображения отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `left` | `Real` | Обязательный | Левая граница области. |
| `top` | `Real` | Обязательный | Верхняя граница области. |
| `width` | `Real` | Обязательный | Ширина. |
| `height` | `Real` | Обязательный | Высота. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_visible

`layer_tile_visible(tile_element_id, visible)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт видимость отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `visible` | `Bool` | Обязательный | Управляет видимостью. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_x

`layer_tile_x(tile_element_id, x)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт координату X отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `x` | `Real` | Обязательный | Координата по оси X. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_xscale

`layer_tile_xscale(tile_element_id, scale)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт масштаб по X отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `scale` | `Real` | Обязательный | Масштаб. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_y

`layer_tile_y(tile_element_id, y)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт координату Y отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `y` | `Real` | Обязательный | Координата по оси Y. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## layer_tile_yscale

`layer_tile_yscale(tile_element_id, scale)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт масштаб по Y отдельного тайлового элемента слоя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tile_element_id` | `Id.TileElementId` | Обязательный | Идентификатор отдельного тайлового элемента слоя. |
| `scale` | `Real` | Обязательный | Масштаб. |

[Руководство](https://manual.gamemaker.io/lts/en/Additional_Information/Compatibility_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/Additional_Information/Compatibility_Functions.htm)

## push_cancel_local_notification

`push_cancel_local_notification(id)` → `Real`

**Статус** — устаревшее объявление, Pure=`false`.

Эта функция аннулирует данное уведомление о нажатии. Вы можете получить ID для уведомления об отмене с использованием функций push_get_first_local_notification() и push_get_next_local_notification(), и функция будет возвращена true в случае успеха или false в ином случае (например, если уведомление не существует или уже было приведено в действие).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Real` | Обязательный | ID уведомления об отмене. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function cancels the given push notification. You can get the ID for the notification to cancel using the functions push_get_first_local_notification() and push_get_next_local_notification() and the function will return true on success or false otherwise (for example if the notification does not exist or has already been triggered).

`id` — The ID of the notification to cancel.

</details>

## push_get_application_badge_number

`push_get_application_badge_number()` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Читает число на значке приложения.

## push_get_first_local_notification

`push_get_first_local_notification(map)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция будет содержать заранее составленную карту DS с рядом пар ключей/значений для первого местного уведомления о нажатии в очереди, которое должно быть показано. Она возвращается -1, если нет очередных уведомлений или реального значения, представляющего идентификатор для уведомления. Этот идентификатор может использоваться для отмены уведомления с использованием функции push_cancel_local_notification().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `map` | `Real` | Обязательный | Идентификатор карты. |

Подсказка имён компилятора — `push_get_first_local_notification( ds_map )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will populate a pre-made DS map with a series of key/value pairs for the first local push notification in the queue to be shown. It returns -1 if there are no notifications queued, or a real value otherwise representing the ID for the notification. This ID can then be used to cancel the notification using the function push_cancel_local_notification().

`map` — The DS Map ID to use.

</details>

## push_get_next_local_notification

`push_get_next_local_notification(map)` → `Real`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция будет содержать заранее составленную карту DS с рядом пар ключей/значений для следующего местного уведомления о нажатии в очереди, которое будет показано. Она возвращается -1 при отсутствии дополнительных уведомлений в очереди или реального значения, представляющего ID для уведомления. Этот идентификатор может быть использован для отмены уведомления с использованием функции push_cancel_local_notification(). Вы должны позвонить в функцию push_get_first_local_notification(), чтобы получить первое уведомление в очереди, а затем использовать эту функцию для продолжения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `map` | `Real` | Обязательный | Идентификатор карты. |

Подсказка имён компилятора — `push_get_next_local_notification( ds_map )`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will populate a pre-made DS map with a series of key/value pairs for the next local push notification in the queue to be shown. It returns -1 if there are no further notifications queued, or a real value otherwise representing the ID for the notification. This ID can then be used to cancel the notification using the function push_cancel_local_notification(). You should call the function push_get_first_local_notification() to get the first notification in the queue and then use this function to continue through it.

`map` — The DS Map ID to use.

</details>

## push_local_notification

`push_local_notification(fire_time, title, message, data)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Функция служит для указания местного уведомления, которое должно быть показано в данный момент времени. "fire_time" - это дата/время, когда уведомление должно быть сдвинуто к устройству пользователя (вы можете использовать GameMaker Date and Time Mensions для получения этого), и вы можете дать уведомление заголовку и текст сообщения, а также строку полезной нагрузки, которая будет передана вашей игре, когда пользователи прослушивают уведомление.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fire_time` | `Real` | Обязательный | Дата/время выпуска уведомления |
| `title` | `Any` | Обязательный | Название уведомления (строки) |
| `message` | `Any` | Обязательный | Текст сообщения уведомления (строки) |
| `data` | `Any` | Обязательный | Посылка пакета данных на вашу игру (строка) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a local notification to be shown on a given date at a given time. The "fire_time" is the date/time that the notification should be pushed to the user device (you can use the GameMaker Date and Time Functions to get this), and you can give the notification a title and a message text as well as a payload string which will be passed to your game when the users taps the notification.

`fire_time` — The date/time to fire the off the notification

`title` — The notification title (a string)

`message` — The notification message text (a string)

`data` — The data package to send to your game (a string)

</details>

## push_set_application_badge_number

`push_set_application_badge_number(num)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Устанавливает число на значке приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `num` | `Any` | Обязательный | Числовое значение. |

## room_set_background_color

`room_set_background_color(ind, col, show)` → `Undefined`

**Статус** — устаревшее объявление, американское написание, Pure=`false`.

Задаёт цвет фона комнаты и состояние его отображения в старом интерфейсе управления фоном.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMRoom` | Обязательный | Индекс целевого ресурса. |
| `col` | `Constant.Color` | Обязательный | Цвет. |
| `show` | `Bool` | Обязательный | Управляет отображением. |

## room_set_background_colour

`room_set_background_colour(ind, col, show)` → `Undefined`

**Статус** — устаревшее объявление, британское написание, Pure=`false`.

Британское написание room_set_background_color. Параметры описывают комнату, цвет фона и состояние его отображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMRoom` | Обязательный | Индекс целевого ресурса. |
| `col` | `Constant.Color` | Обязательный | Цвет. |
| `show` | `Bool` | Обязательный | Управляет отображением. |

## uwp_appbar_add_element

`uwp_appbar_add_element(id, type, icon, label, section, toolTip, callback)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет элемент на системную панель команд приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |
| `type` | `Any` | Обязательный | Вид запрашиваемого элемента или операции. |
| `icon` | `Any` | Обязательный | Значок. |
| `label` | `Any` | Обязательный | Подпись элемента. |
| `section` | `Any` | Обязательный | Раздел интерфейса. |
| `toolTip` | `Any` | Обязательный | Текст всплывающей подсказки. |
| `callback` | `Any` | Обязательный | Обработчик обратного вызова. |

## uwp_appbar_enable

`uwp_appbar_enable(flag)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Управляет доступностью панели команд приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Any` | Обязательный | Управляющий флаг. |

## uwp_appbar_remove_element

`uwp_appbar_remove_element(id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Удаляет элемент с панели команд.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |

## uwp_device_touchscreen_available

`uwp_device_touchscreen_available()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет наличие сенсорного экрана.

## uwp_livetile_badge_clear

`uwp_livetile_badge_clear()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Сбрасывает индикатор на живой плитке.

## uwp_livetile_badge_notification

`uwp_livetile_badge_notification(id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Обновляет индикатор на живой плитке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |

## uwp_livetile_notification_begin

`uwp_livetile_notification_begin(template)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Начинает формирование уведомления живой плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `template` | `Any` | Обязательный | Шаблон оформления. |

## uwp_livetile_notification_end

`uwp_livetile_notification_end()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Завершает формирование уведомления живой плитки.

## uwp_livetile_notification_expiry

`uwp_livetile_notification_expiry(expiryTime)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Задаёт срок действия уведомления плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `expiryTime` | `Any` | Обязательный | Время истечения срока действия. |

## uwp_livetile_notification_image_add

`uwp_livetile_notification_image_add(image)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет изображение в уведомление плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `image` | `Any` | Обязательный | Изображение. |

## uwp_livetile_notification_secondary_begin

`uwp_livetile_notification_secondary_begin(template, tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Начинает формирование уведомления дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `template` | `Any` | Обязательный | Шаблон оформления. |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## uwp_livetile_notification_tag

`uwp_livetile_notification_tag(tag)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт тег уведомления плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tag` | `Any` | Обязательный | Тег. |

## uwp_livetile_notification_template_add

`uwp_livetile_notification_template_add(template)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет шаблон в уведомление плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `template` | `Any` | Обязательный | Шаблон оформления. |

## uwp_livetile_notification_text_add

`uwp_livetile_notification_text_add(text)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет текст в уведомление плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text` | `Any` | Обязательный | Передаваемый текст. |

## uwp_livetile_queue_enable

`uwp_livetile_queue_enable([flag])` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Управляет очередью уведомлений живой плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Any` | Необязательный | Управляющий флаг. |

Подсказка имён компилятора — `uwp_livetile_queue_enable(flag)`.

## uwp_livetile_tile_clear

`uwp_livetile_tile_clear()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Очищает содержимое живой плитки.

## uwp_secondarytile_badge_clear

`uwp_secondarytile_badge_clear(tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Очищает индикатор дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## uwp_secondarytile_badge_notification

`uwp_secondarytile_badge_notification(id, tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт уведомление индикатору дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## uwp_secondarytile_delete

`uwp_secondarytile_delete(tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает удаление дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## uwp_secondarytile_pin

`uwp_secondarytile_pin(tileId, displayName, cmdLineArgs, tileImage, wideTileImage, largeTileImage, textCol, tileSize)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает закрепление дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |
| `displayName` | `Any` | Обязательный | Отображаемое имя. |
| `cmdLineArgs` | `Any` | Обязательный | Аргументы командной строки. |
| `tileImage` | `Any` | Обязательный | Изображение плитки. |
| `wideTileImage` | `Any` | Обязательный | Изображение широкой плитки. |
| `largeTileImage` | `Any` | Обязательный | Изображение большой плитки. |
| `textCol` | `Any` | Обязательный | Цвет текста. |
| `tileSize` | `Any` | Обязательный | Размер плитки. |

## uwp_secondarytile_tile_clear

`uwp_secondarytile_tile_clear(tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Очищает содержимое дополнительной плитки приложения UWP.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## vertex_format_add_textcoord

`vertex_format_add_textcoord()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Объявление атрибута текстурных координат в описании формата вершины. Для текущего кода сверьте написание с vertex_format_add_texcoord.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_texcoord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_texcoord.htm)

## win8_appbar_add_element

`win8_appbar_add_element(type, icon, label, section, toolTip, callback)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет элемент на системную панель команд приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Any` | Обязательный | Вид запрашиваемого элемента или операции. |
| `icon` | `Any` | Обязательный | Значок. |
| `label` | `Any` | Обязательный | Подпись элемента. |
| `section` | `Any` | Обязательный | Раздел интерфейса. |
| `toolTip` | `Any` | Обязательный | Текст всплывающей подсказки. |
| `callback` | `Any` | Обязательный | Обработчик обратного вызова. |

## win8_appbar_enable

`win8_appbar_enable(flag)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Управляет доступностью панели команд приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Any` | Обязательный | Управляющий флаг. |

## win8_appbar_remove_element

`win8_appbar_remove_element(id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Удаляет элемент с панели команд.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |

## win8_device_touchscreen_available

`win8_device_touchscreen_available()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет наличие сенсорного экрана.

## win8_license_initialize_sandbox

`win8_license_initialize_sandbox(_licenseString)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Инициализирует тестовое окружение лицензирования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `_licenseString` | `Any` | Обязательный | Строка лицензии. |

## win8_license_trial_version

`win8_license_trial_version()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет пробный режим лицензии.

## win8_livetile_badge_clear

`win8_livetile_badge_clear()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Сбрасывает индикатор на живой плитке.

## win8_livetile_badge_notification

`win8_livetile_badge_notification(id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Обновляет индикатор на живой плитке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |

## win8_livetile_notification_begin

`win8_livetile_notification_begin(template)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Начинает формирование уведомления живой плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `template` | `Any` | Обязательный | Шаблон оформления. |

## win8_livetile_notification_end

`win8_livetile_notification_end()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Завершает формирование уведомления живой плитки.

## win8_livetile_notification_expiry

`win8_livetile_notification_expiry(expiryTime)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Задаёт срок действия уведомления плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `expiryTime` | `Any` | Обязательный | Время истечения срока действия. |

## win8_livetile_notification_image_add

`win8_livetile_notification_image_add(image)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет изображение в уведомление плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `image` | `Any` | Обязательный | Изображение. |

## win8_livetile_notification_secondary_begin

`win8_livetile_notification_secondary_begin(template, tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Начинает формирование уведомления дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `template` | `Any` | Обязательный | Шаблон оформления. |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## win8_livetile_notification_tag

`win8_livetile_notification_tag(tag)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт тег уведомления плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tag` | `Any` | Обязательный | Тег. |

## win8_livetile_notification_text_add

`win8_livetile_notification_text_add(text)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет текст в уведомление плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text` | `Any` | Обязательный | Передаваемый текст. |

## win8_livetile_queue_enable

`win8_livetile_queue_enable(flag)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Управляет очередью уведомлений живой плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Any` | Обязательный | Управляющий флаг. |

## win8_livetile_tile_clear

`win8_livetile_tile_clear()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Очищает содержимое живой плитки.

## win8_livetile_tile_notification

`win8_livetile_tile_notification(template, ds_map, expiry, tag)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт уведомление живой плитке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `template` | `Any` | Обязательный | Шаблон оформления. |
| `ds_map` | `Any` | Обязательный | Дескриптор карты DS. |
| `expiry` | `Any` | Обязательный | Срок действия. |
| `tag` | `Any` | Обязательный | Тег. |

## win8_search_add_suggestions

`win8_search_add_suggestions(_dslist)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет варианты для системного поиска.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `_dslist` | `Any` | Обязательный | Дескриптор списка DS. |

## win8_search_disable

`win8_search_disable()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Отключает интеграцию приложения с поиском.

## win8_search_enable

`win8_search_enable(_selectionCallback)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Включает интеграцию приложения с поиском.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `_selectionCallback` | `Any` | Обязательный | Обработчик выбора. |

## win8_secondarytile_badge_notification

`win8_secondarytile_badge_notification(id, tileId)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт уведомление индикатору дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |
| `tileId` | `Any` | Обязательный | Идентификатор плитки. |

## win8_secondarytile_delete

`win8_secondarytile_delete(id)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает удаление дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |

## win8_secondarytile_pin

`win8_secondarytile_pin(id, shortName, displayName, cmdLineArgs, dsListOptions, tileImg, wideTileImg, textCol)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Запрашивает закрепление дополнительной плитки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |
| `shortName` | `Any` | Обязательный | Краткое имя. |
| `displayName` | `Any` | Обязательный | Отображаемое имя. |
| `cmdLineArgs` | `Any` | Обязательный | Аргументы командной строки. |
| `dsListOptions` | `Any` | Обязательный | Список DS с вариантами. |
| `tileImg` | `Any` | Обязательный | Изображение плитки. |
| `wideTileImg` | `Any` | Обязательный | Изображение широкой плитки. |
| `textCol` | `Any` | Обязательный | Цвет текста. |

## win8_settingscharm_add_entry

`win8_settingscharm_add_entry(name, callback)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет пункт системной панели настроек.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `Any` | Обязательный | Имя, используемое для выбора элемента. |
| `callback` | `Any` | Обязательный | Обработчик обратного вызова. |

## win8_settingscharm_add_html_entry

`win8_settingscharm_add_html_entry(id, name, htmlPath)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет HTML-пункт системной панели настроек.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Идентификатор, к которому относится операция. |
| `name` | `Any` | Обязательный | Имя, используемое для выбора элемента. |
| `htmlPath` | `Any` | Обязательный | Путь к HTML-файлу. |

## win8_settingscharm_add_xaml_entry

`win8_settingscharm_add_xaml_entry(name, xamlPath, headerRGB, callback, wideFlyout)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Добавляет XAML-пункт системной панели настроек.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `Any` | Обязательный | Имя, используемое для выбора элемента. |
| `xamlPath` | `Any` | Обязательный | Путь к XAML-файлу. |
| `headerRGB` | `Any` | Обязательный | Цвет заголовка в RGB. |
| `callback` | `Any` | Обязательный | Обработчик обратного вызова. |
| `wideFlyout` | `Any` | Обязательный | Переключатель широкой панели. |

## win8_settingscharm_get_xaml_property

`win8_settingscharm_get_xaml_property(entryName, elementName, propertyName)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Читает XAML-свойство пункта настроек.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `entryName` | `Any` | Обязательный | Имя записи. |
| `elementName` | `Any` | Обязательный | Имя элемента. |
| `propertyName` | `Any` | Обязательный | Имя свойства. |

## win8_settingscharm_remove_entry

`win8_settingscharm_remove_entry(name)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Удаляет пункт системной панели настроек.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `Any` | Обязательный | Имя, используемое для выбора элемента. |

## win8_settingscharm_set_xaml_property

`win8_settingscharm_set_xaml_property(entryName, elementName, propertyName, newValue)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Задаёт XAML-свойство пункта настроек.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `entryName` | `Any` | Обязательный | Имя записи. |
| `elementName` | `Any` | Обязательный | Имя элемента. |
| `propertyName` | `Any` | Обязательный | Имя свойства. |
| `newValue` | `Any` | Обязательный | Новое значение свойства. |

## win8_share_file

`win8_share_file(filename, title, description, immediate)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт файл в системный интерфейс общего доступа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filename` | `Any` | Обязательный | Имя файла. |
| `title` | `Any` | Обязательный | Заголовок. |
| `description` | `Any` | Обязательный | Текст описания. |
| `immediate` | `Any` | Обязательный | Флаг немедленного применения операции. |

## win8_share_image

`win8_share_image(image_filename, title, description, immediate)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт изображение в системный интерфейс общего доступа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `image_filename` | `Any` | Обязательный | Имя файла изображения. |
| `title` | `Any` | Обязательный | Заголовок. |
| `description` | `Any` | Обязательный | Текст описания. |
| `immediate` | `Any` | Обязательный | Флаг немедленного применения операции. |

## win8_share_screenshot

`win8_share_screenshot(title, description, immediate)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт снимок экрана в системный интерфейс общего доступа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `title` | `Any` | Обязательный | Заголовок. |
| `description` | `Any` | Обязательный | Текст описания. |
| `immediate` | `Any` | Обязательный | Флаг немедленного применения операции. |

## win8_share_text

`win8_share_text(text, title, description, immediate)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт текст в системный интерфейс общего доступа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `text` | `Any` | Обязательный | Передаваемый текст. |
| `title` | `Any` | Обязательный | Заголовок. |
| `description` | `Any` | Обязательный | Текст описания. |
| `immediate` | `Any` | Обязательный | Флаг немедленного применения операции. |

## win8_share_url

`win8_share_url(url, title, description, immediate)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Передаёт ссылку в системный интерфейс общего доступа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `url` | `Any` | Обязательный | Адрес ресурса. |
| `title` | `Any` | Обязательный | Заголовок. |
| `description` | `Any` | Обязательный | Текст описания. |
| `immediate` | `Any` | Обязательный | Флаг немедленного применения операции. |

## winphone_license_trial_version

`winphone_license_trial_version()` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Проверяет пробный режим лицензии.

## winphone_tile_back_content

`winphone_tile_back_content(content)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает текст обратной стороны в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `content` | `Any` | Обязательный | Содержимое. |

## winphone_tile_back_content_wide

`winphone_tile_back_content_wide(content)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает текст обратной стороны широкой плитки в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `content` | `Any` | Обязательный | Содержимое. |

## winphone_tile_back_image

`winphone_tile_back_image(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает изображение обратной стороны в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_back_image_wide

`winphone_tile_back_image_wide(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает изображение обратной стороны широкой плитки в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_back_title

`winphone_tile_back_title(title)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает заголовок обратной стороны в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `title` | `Any` | Обязательный | Заголовок. |

## winphone_tile_background_color

`winphone_tile_background_color(color)` → `Undefined`

**Статус** — устаревшее объявление, американское написание, Pure=`false`.

Настраивает цвет фона в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `color` | `Any` | Обязательный | Цвет. |

## winphone_tile_background_colour

`winphone_tile_background_colour(colour)` → `Undefined`

**Статус** — устаревшее объявление, британское написание, Pure=`false`.

Настраивает цвет фона в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `colour` | `Any` | Обязательный | Цвет. |

## winphone_tile_count

`winphone_tile_count(count)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает числовой индикатор в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `count` | `Any` | Обязательный | Количество. |

## winphone_tile_cycle_images

`winphone_tile_cycle_images([included_filename_1], [included_filename_2])` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает последовательность изображений в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename_1` | `Any` | Необязательный | Имя первого включённого в проект файла. |
| `included_filename_2` | `Any` | Необязательный | Имя второго включённого в проект файла. |

Подсказка имён компилятора — `winphone_tile_cycle_images(included_filename_1, included_filename_2, ...)`.

## winphone_tile_front_image

`winphone_tile_front_image(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает изображение лицевой стороны в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_front_image_small

`winphone_tile_front_image_small(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает изображение малой лицевой стороны в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_front_image_wide

`winphone_tile_front_image_wide(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает изображение широкой лицевой стороны в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_icon_image

`winphone_tile_icon_image(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает значок в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_small_background_image

`winphone_tile_small_background_image(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`true`.

Настраивает фон малого размера в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_small_icon_image

`winphone_tile_small_icon_image(included_filename)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает значок малого размера в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `included_filename` | `Any` | Обязательный | Имя файла, добавленного в Included Files проекта. |

## winphone_tile_title

`winphone_tile_title(title)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает заголовок в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `title` | `Any` | Обязательный | Заголовок. |

## winphone_tile_wide_content

`winphone_tile_wide_content(content, index)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

Настраивает содержимое широкой плитки в интерфейсе плиток Windows Phone.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `content` | `Any` | Обязательный | Содержимое. |
| `index` | `Any` | Обязательный | Индекс элемента. |
