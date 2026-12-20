# OS And Compiler

[Все разделы](../Темы.md)

<a id="p-7786b88d1ed5"></a>

## GM_build_date

Эта константа содержит дату и время, в течение которых срабатываемое значение было построено на GameMaker. Значение может быть пересчитано с использованием функций даты и времени и взято из значения системы UTC в момент составления.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_build_date.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_build_date.htm)

<a id="p-2579c4704255"></a>

## GM_build_type

Эта константа струн содержит тип композиции: "exe" для созданного исчерпаемого или "запуска" для испытательного прогона, начатого с IDE.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_build_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_build_type.htm)

<a id="p-f076744af8ed"></a>

## GM_is_sandboxed

Эта булевая константа содержит true, когда игра работает в песчаном ящике, или false, если это не так. Ее значение определяется составителем во время компилирования.

Когда игра проходит в песчаном ящике (по умолчанию), площадь, на которую можно записать файл, ограничивается зоной Сохранения.

В этом коде на верхнем левом углу комнаты отображается текст, указывающий, что игра работает в песчаном ящике.

Можно отключить песчаный бокс на рабочих столах (Windows, acOS и Ubuntu) путем проверки опции отключаемой файловой системы в опционах игры для целевой платформы. Хотя это откроет возможность сохранения и загрузки файлов и позволит вам получить доступ к файлам в любой точке данной системы, оно все же может быть ограничено разрешениями ОС.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_is_sandboxed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_is_sandboxed.htm)

<a id="p-0258c10f5549"></a>

## GM_project_filename

Эта постоянная содержит полный путь и имя файла проекта YYP.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_project_filename.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_project_filename.htm)

<a id="p-0e229919aa7a"></a>

## GM_runtime_type

Эта встроенная постоянная содержит тип времени работы: "gms2" для текущего времени работы или "gmrt" для нового времени работы.

Разделы страницы — Holds.

ПРИМЕЧАНИЕ Более подробную информацию о новом графике работы см. в GMRT (GameMaker Runtime).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_runtime_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_runtime_type.htm)

<a id="p-403556db8798"></a>

## GM_runtime_version

В этом постоянном режиме вводится число версий рабочего времени, как определено в Puntime Feeds Prelisions как время работы, используемое для построения проекта.

Разделы страницы — Holds.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_runtime_version.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_runtime_version.htm)

<a id="p-ace31509e3fb"></a>

## GM_version

Эта постоянная поддерживает число версии, определенное в Game Options для каждой целевой платформы. Значение хранится как строка.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_version.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/GM_version.htm)

<a id="p-fe7d6dae1ab3"></a>

## OS And Compiler

При создании кросс-платформовых игр часто жизненно важно получить детали операционной системы, которую использует устройство, работающее в вашей игре. Вещи, такие как язык, версия или сетевое состояние, могут быть использованы для адаптации вашей игры к системе, обслуживающей ее, и сделать конечный пользователь как можно лучше, поэтому GameMaker имеет ряд специальных функций, которые могут быть использованы для получения необходимой информации.

Разделы страницы — OS and Browser, Pre-compiled Functions and Constants, Scheduler, Clipboard, Extensions.

Для получения определенных подробностей о операционной системе или браузере, который управляет вашей игрой, существуют следующие функции и переменные:

Некоторые функции и константы предварительно компилируются при запуске игры (т.е. они используются для определения того, как будет скомпилирована конечная игра), а некоторые также используются при составлении игры для получения конкретных деталей о среде времени работы.

На Windows разрешение Windows stander stander будет установлено на 1 мс по умолчанию, когда игра будет запущена.

ПРИМЕЧАНИЕ Это функции, которые сохраняются, и вы должны определить любые функции расширения в самом редакторе расширения.

ПРИМЕЧАНИЕ Эти функции относятся только к целевым платформам Windows и MacOS.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/OS_And_Compiler.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/OS_And_Compiler.htm)

<a id="p-e1684faa14df"></a>

## environment_get_variable

Эта функция возвращает значение (строку) среды переменной с указанным именем (также строки). Когда заданная переменная среды не найдена, функция возвращает пустую строку ".

[Сигнатура и параметры environment_get_variable](../API/OS_And_Compiler.md#environment_get_variable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/environment_get_variable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/environment_get_variable.htm)

<a id="p-52570f77425f"></a>

## external_call

Если вы создали вызов внешней функции на dl или dilib с использованием external_define(), вы можете использовать эту функцию, чтобы называть ее. Вы подаете имя ранее определенной функции, а также каждый из аргументов, которые она требует (каждый аргумент должен быть правильного типа, либо реального, либо строки), и функция возвращает результат внешнего вызова.

[Сигнатура и параметры external_call](../API/OS_And_Compiler.md#external_call)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/external_call.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/external_call.htm)

<a id="p-5e9e1eaa73ce"></a>

## external_define

Эта функция может использоваться для определения внешнего вызова функции к конкретному dl (для Windows) или dilib (для Mac). Этот файл может быть либо включенным файлом, либо частью расширения.

[Сигнатура и параметры external_define](../API/OS_And_Compiler.md#external_define)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/external_define.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/external_define.htm)

<a id="p-23799b31eca6"></a>

## external_free

Эта функция освобождает память, связанную с dll или dilib с указанным именем. Это должно делаться всякий раз, когда соответствующий файл больше не нужен в игре, обычно (например) в случае Game End.

[Сигнатура и параметры external_free](../API/OS_And_Compiler.md#external_free)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/external_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/external_free.htm)

<a id="p-6d6a26ef87ca"></a>

## gml_pragma

Функция gml_pragma влияет на то, как выбранный мишень компилирует ваш код и должен быть призван с различными командами для дальнейшей оптимизации окончательной компиляции вашего проекта. Эти команды эффективно обрабатываются до составления игры, и поэтому функция может быть размещена где угодно в вашем проекте, и она все еще будет обработана до того, как игра полностью собрана.

[Сигнатура и параметры gml_pragma](../API/OS_And_Compiler.md#gml_pragma)

Разделы страницы — Compiler Optimisations, Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_pragma.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_pragma.htm)

<a id="p-379ff495ab68"></a>

## gml_release_mode

Эта функция устанавливает, работает ли игра в режиме выпуска. Устанавливающий режим выпуска отключит некоторые внутренние проверки ошибок в режиме работы.

[Сигнатура и параметры gml_release_mode](../API/OS_And_Compiler.md#gml_release_mode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_release_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_release_mode.htm)

<a id="p-c4d4d01d1c9c"></a>

## os_browser

Эта переменная содержит одну из различных констант (перечисленных ниже), которая GameMaker должна указать вам, в каком браузере вы в настоящее время запустили игру (если она имеется).

ПРИМЕЧАНИЕ Цель GX.games, даже несмотря на то, что она работает на браузере, всегда возвращает browser_not_a_browser.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_browser.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_browser.htm)

<a id="p-207d803a7c72"></a>

## os_check_permission

С помощью функции можно проверить, было ли конкретное разрешение дано пользователю для игры.

[Сигнатура и параметры os_check_permission](../API/OS_And_Compiler.md#os_check_permission)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_check_permission.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_check_permission.htm)

<a id="p-dcc2ea97e93d"></a>

## os_device

Эта переменная содержит одно из различных постоянных значений, перечисленных ниже, чтобы указать вам, какое устройство вы в настоящее время запускаете игру. Обратите внимание, что эта переменная депрецирована в пользу функции os_get_info, которая возвращает более точную информацию о устройстве, осуществляющем игру.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_device.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_device.htm)

<a id="p-be7c29d837c6"></a>

## os_get_config

Эта функция возвращает имя (как строки) выбранной конфигурации для вашей игры. Дополнительная информация о конфигурациях приведена в разделе Структуры.

[Сигнатура и параметры os_get_config](../API/OS_And_Compiler.md#os_get_config)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_config.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_config.htm)

<a id="p-f0db6fb6ff9e"></a>

## os_get_info

Эта функция возвращает DS Карту с подробной информацией о OS, на которой работает игра. Точная информация будет зависеть от OS и устройства, поэтому рекомендуется проверить эту функцию на всех платформах, которые вы хотите нацелить и вывести возвращенные значения с помощью функции show_debug_message().

[Сигнатура и параметры os_get_info](../API/OS_And_Compiler.md#os_get_info)

Разделы страницы — Windows, macOS, Ubuntu, Android, iOS &amp; tvOS, GX.games, HTML5, Nintendo Switch, PlayStation 4, PlayStation 5, Xbox One &amp; Series X/S.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_info.htm)

<a id="p-7de40ab078e6"></a>

## os_get_language

Эта функция возвращает строку с двумя буквовыми кодами языка для OS, которые запускают игру, как установлено стандартом ISO639. Если информация отсутствует, она будет содержать просто пустую строчку "", или "en" для "английских" языков.

[Сигнатура и параметры os_get_language](../API/OS_And_Compiler.md#os_get_language)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_language.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_language.htm)

<a id="p-7a73fbe89506"></a>

## os_get_region

Эта функция возвращает строку с двумя или тремя буквами Regional Code для OS, которая запускает игру, как установлено стандартом ISO 3166-1. Если информация отсутствует, она будет содержать просто пустую строчку ".

[Сигнатура и параметры os_get_region](../API/OS_And_Compiler.md#os_get_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_region.htm)

<a id="p-811bd8e2a071"></a>

## os_is_network_connected

С помощью функции можно проверить, есть ли в вашем устройстве подключение к Интернету.

[Сигнатура и параметры os_is_network_connected](../API/OS_And_Compiler.md#os_is_network_connected)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| network_connect_none / false | — | Это не пытается связать. |
| network_connect_blocking / true | — | Это попытка связать и блокировать исполнение при попытке. |
| network_connect_active / network_connect_nonblocking | — | Это будет активно побуждать пользователя к восстановлению подключения, если оно не сработает. |
| network_connect_passive | — | Это будет пытаться установить связь и молчаливо не уладить ситуацию, если не удастся установить успешное взаимодействие. |
| attempt_connection | Attempt Connection Constant | Установить этот параметр на значение, отличное от network_connect_none, чтобы попробовать соединение уровня OS при вызове. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_network_connected.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_network_connected.htm)

<a id="p-2d95d717480d"></a>

## os_is_paused

Вы можете использовать эту функцию для проверки того, работает ли устройство игра или нет.

[Сигнатура и параметры os_is_paused](../API/OS_And_Compiler.md#os_is_paused)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_paused.htm)

<a id="p-eda6b62c7db4"></a>

## os_lock_orientation

С помощью функции можно "заблокировать" ваше устройство на текущую ориентацию, пока вы не "свободите" это позволит все параметры игры снова включить настройки для этой целевой платформы. Заметьте, что вы, вероятно, хотите подтвердить ориентацию как нужно перед блокировкой.

[Сигнатура и параметры os_lock_orientation](../API/OS_And_Compiler.md#os_lock_orientation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_lock_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_lock_orientation.htm)

<a id="p-95db8c5a6a44"></a>

## os_powersave_enable

С помощью функции можно включить или выключить функции устройства, которые сохраняют энергию. Это важно, поскольку определенные игры (например, те, которые используют функции наклона) не могут генерировать события, которые ОС может интерпретировать как вход пользователя и таким образом выключать экран или выйти из игры.

[Сигнатура и параметры os_powersave_enable](../API/OS_And_Compiler.md#os_powersave_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_powersave_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_powersave_enable.htm)

<a id="p-9730e6b52efc"></a>

## os_request_permission

Эта функция запрашивает ОС для получения конкретного разрешения.

[Сигнатура и параметры os_request_permission](../API/OS_And_Compiler.md#os_request_permission)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| os_permission_granted | — | Это свидетельствует о том, что разрешение было выдано |
| os_permission_denied | — | Это свидетельствует о том, что разрешение не было предоставлено |
| permissions | String | Разрешение (разрешения) просить. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_request_permission.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_request_permission.htm)

<a id="p-d44c570a648a"></a>

## os_set_orientation_lock

Эта функция меняет направления, которые разрешены для игры. Вы можете создавать или отключать ландшафт и портретную ориентацию отдельно.

[Сигнатура и параметры os_set_orientation_lock](../API/OS_And_Compiler.md#os_set_orientation_lock)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_set_orientation_lock.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_set_orientation_lock.htm)

<a id="p-70797244817b"></a>

## os_type

Эта переменная считывает одну из различных постоянных GameMaker должна сказать вам, для какой операционной системы была создана игра. Заметьте, что это не обязательно то же самое, что OS устройства запускается, так как, например, ваша игра может работать на Amazon Fire OS, но будет построена для платформы Android (в этом случае os_type будет os_android).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_type.htm)

<a id="p-e141199dfeb4"></a>

## os_version

Эта переменная сообщит вам номер версии OS, который запускает вашу игру. Например, если вы запускаете её на Windows 10, os_version будет равно 655360.

В нижеследующей таблице приводятся значения, которые возвращаются для самых последних вариантов различных ОС:

ПРИМЕЧАНИЕ Если вам требуется дополнительная информация о Windows OS, вы можете использовать функцию environment_get_variable.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_version.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_version.htm)

<a id="p-b78acb5c2d6f"></a>

## parameter_count

Эта функция возвращает количество командных параметров, переданных в игру.

[Сигнатура и параметры parameter_count](../API/OS_And_Compiler.md#parameter_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_count.htm)

<a id="p-36cd979284e3"></a>

## parameter_string

Эта функция возвращает значение параметра командной линии в заданном положении.

[Сигнатура и параметры parameter_string](../API/OS_And_Compiler.md#parameter_string)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_string.htm)

<a id="p-3cd4acd4def2"></a>

## scheduler_resolution_get

Эта функция используется для извлечения разрешения на Windows нитей рейфера в миллисекунды. Если разрешение лайнера установлено по умолчанию (как установлено Windows), функция вернется -1.

[Сигнатура и параметры scheduler_resolution_get](../API/OS_And_Compiler.md#scheduler_resolution_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_get.htm)

<a id="p-74ccf04ab384"></a>

## scheduler_resolution_set

Эта функция используется для изменения разрешения нитей динамометра Windows. Значение разрешения, указанное в аргументе, должно быть в миллисекундах.

[Сигнатура и параметры scheduler_resolution_set](../API/OS_And_Compiler.md#scheduler_resolution_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_set.htm)
