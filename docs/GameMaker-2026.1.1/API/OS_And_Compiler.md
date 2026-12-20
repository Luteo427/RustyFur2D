# OS And Compiler

[Алфавитный указатель](../Функции.md)

## environment_get_variable

`environment_get_variable(name)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает значение переменной среды с указанным именем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название переменной среды для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the value of the environment variable with the given name.

`name` — The name of the environment variable to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена только для окон, acOS и Ubuntu (Linux).
- Вы можете получить доступные экологические переменные на макоссе и Убунту (Linux) посредством ввода "env" в приложение терминала, а также для информации о переменных Windows, если вы используете команду speak, нажмите "set", и с помощью PowerShell это "ls env:".

[Карточка темы](../Темы/OS_And_Compiler.md#p-e1684faa14df) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/environment_get_variable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/environment_get_variable.htm)

## external_call

`external_call(id, [...])` → `Any`

**Статус** — Pure=`false`.

Если вы создали вызов внешней функции на dl или dilib с использованием external_define(), вы можете использовать эту функцию, чтобы называть ее. Вы подаете имя ранее определенной функции, а также каждый из аргументов, которые она требует (каждый аргумент должен быть правильного типа, либо реального, либо строки), и функция возвращает результат внешнего вызова.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.ExternalCall` | Обязательный | Название функции, которую вы хотите назвать |
| `...` | `Any` | Повторяемый | Различные аргументы, которые вы хотите передать внешнему функции |

Подсказка имён компилятора — `external_call(id,arg1,arg2,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

If you have created an external function call to a dll or dylib using external_define(), you can use this function to then call it. You supply the name of the previously defined function as well as each of the arguments it requires (each argument must be of the correct type, either real or string) and the function returns the result of the external call.

`id` — The name of the function that you want to call

`...` — The different arguments that you want to pass through to the external function

</details>

[Карточка темы](../Темы/OS_And_Compiler.md#p-52570f77425f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/external_call.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/external_call.htm)

## external_define

`external_define(dll, name, calltype, restype, argnumb, [...])` → `Id.ExternalCall`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения внешнего вызова функции к конкретному dl (для Windows) или dilib (для Mac). Этот файл может быть либо включенным файлом, либо частью расширения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dll` | `String` | Обязательный | Название файла Dll (стринг) |
| `name` | `String` | Обязательный | Название функции (строки) |
| `calltype` | `Constant.ExternalCallType` | Обязательный | Используемая конвенция |
| `restype` | `Constant.ExternalArgumentType` | Обязательный | Вид результата, которого можно ожидать |
| `argnumb` | `Real` | Обязательный | Число аргументов (0-10) |
| `...` | `Constant.ExternalArgumentType` | Повторяемый | Различные типы аргументов, используемых в качестве аргумента |

Подсказка имён компилятора — `external_define(dll,name,calltype,restype,argnumb,arg1type,arg2type,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to define an external function call to a specific dll (for Windows) or dylib (for Mac). This file can be either an included file or part of an extension.

`dll` — The name of the dll file (string)

`name` — The name of the function (string)

`calltype` — The calling convention used

`restype` — The type of the result to expect

`argnumb` — The number of arguments (0 - 10)

`...` — The different types of arguments being used

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Это только для dll или dilib, которые были добавлены как "Clused Files" в GameMaker IDE. Он не будет работать с теми файлами, добавленными как дополнения, поскольку они требуют, чтобы вы определили функции в самом пакете расширения.
- Вы предлагаете имя (и путь) файла, затем название функции, которую вы хотите определить.
- Наконец, вы должны указать количество аргументов, которые функция может взять (от 0 до 15), и по каждому из аргументов вы должны указать также свой тип.

[Карточка темы](../Темы/OS_And_Compiler.md#p-5e9e1eaa73ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/external_define.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/external_define.htm)

## external_free

`external_free(id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция освобождает память, связанную с dl или dilib с указанным именем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `String` | Обязательный | Название Dl или Dilib, которое вы хотите освободить |

Подсказка имён компилятора — `external_free(dllname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function frees the memory associated with the dll or dylib with the given name.

`id` — The name of the dll or dylib that you want to free

</details>

[Карточка темы](../Темы/OS_And_Compiler.md#p-23799b31eca6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/external_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/external_free.htm)

## gml_pragma

`gml_pragma(command, [...])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция влияет на то, как выбранная цель компилирует ваш код и должна быть вызвана с различными командами для дальнейшей оптимизации окончательной компиляции вашего проекта. Эти команды эффективно обрабатываются до составления игры, и поэтому функция может быть размещена в любом месте вашего проекта, и она будет обработана до того, как игра будет полностью собрана.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `command` | `String` | Обязательный | Строка с одной из поддерживаемых команд. |
| `...` | `ArgumentIdentity` | Повторяемый | Факультативное аргументирование или аргументы для данного приказа. |

Подсказка имён компилятора — `gml_pragma(setting,....)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function affects how the given target compiles your code and should be called with the different commands to further optimise the final compilation of your project. These commands are effectively pre-processed before the game is compiled and so the function can be placed anywhere in your project and it will still be processed before the game is fully compiled.

`command` — A string with one of the supported commands.

`...` — Optional argument or arguments for the given command.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Первый аргумент в отношении функции gml_pragma должен быть константой струн компилятивного времени, а не переменной.
- Вы должны использовать это только в существующих проектах, которые используют старое поведение.

[Карточка темы](../Темы/OS_And_Compiler.md#p-6d6a26ef87ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_pragma.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_pragma.htm)

## gml_release_mode

`gml_release_mode(flag)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает, работает ли игра в режиме выпуска. Устанавливающий режим выпуска отключит некоторые внутренние проверки ошибок в режиме работы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Bool` | Обязательный | Либо true для установки режима выпуска, либо false для общего развития. |

Подсказка имён компилятора — `gml_release_mode(enable)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets whether the game is running in release mode. Enabling release mode will disable certain internal error checks at runtime.

`flag` — Either true to set release mode or false for general development.

</details>

**Особенности применения**

- Некоторые внутренние функции в вашей игре используются для ошибки проверки при запуске.
- Обратите внимание, что если вы сделаете что-то неправильное в вашем коде игры, то компилированная игра может просто разбиться или она может испытывать некоторые очень неожиданные действия.

[Карточка темы](../Темы/OS_And_Compiler.md#p-379ff495ab68) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_release_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/gml_release_mode.htm)

## os_check_permission

`os_check_permission(permission)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно проверить, было ли конкретное разрешение дано на игру пользователем. Функция возвращает одно из os_permission_granted, os_permission_denied, os_permission_denied_dont_request.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `permission` | `String` | Обязательный | Разрешение просить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a specific permission has been granted to the game by the user. The function returns one of os_permission_granted, os_permission_denied, os_permission_denied_dont_request. See Android documentation for the permissions that can be requested.

`permission` — The permission to request

</details>

**Особенности применения**

- Это функция только для цели Андроида.
- Вы предлагаете разрешение проверить как строку, используя формат "android.permission. &gt;permission&gt;, чтобы проверить разрешение RECORD_AUDIO (например), которое вы называете:
- Функция вернется в одну из трех постоянных, указанных ниже, чтобы указать состояние этого разрешения.
- Дополнительная информация о разрешениях на приложения содержится в документе Android.

[Карточка темы](../Темы/OS_And_Compiler.md#p-207d803a7c72) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_check_permission.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_check_permission.htm)

## os_get_config

`os_get_config()` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя (как строки) выбранной конфигурации для вашей игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the name (as a string) of the currently selected configuration for your game.

</details>

[Карточка темы](../Темы/OS_And_Compiler.md#p-be7c29d837c6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_config.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_config.htm)

## os_get_info

`os_get_info()` → `Id.DsMap`

**Статус** — Pure=`true`.

Эта функция возвращает DS Карту с подробной информацией о OS, на которой работает игра. Точная информация будет зависеть от OS и устройства.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a DS Map with detailed information about the OS that the game is running on. The exact information returned will depend on the OS and the device.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Информация о любых переменных андроида.
- Ниже вы можете найти некоторые подробности о дополнительных данных, которые будут доступны для карты DS конкретно для следующих платформ, и следует отметить, что на всех платформах, за исключением HTML5, карта будет иметь ключ "is64bit", который будет составлять true или false в зависимости от того, работает ли бегун в 64-битном режиме или нет.

[Карточка темы](../Темы/OS_And_Compiler.md#p-f0db6fb6ff9e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_info.htm)

## os_get_language

`os_get_language()` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку с двумя буквовыми кодами языка для OS, которые запускают игру, как установлено стандартом ISO639. Если информация отсутствует, функция возвращает пустую строчку "", или "en" для "английских" языков.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string with the two letter Language Code for the OS that is running the game, as set by the ISO639 standard. If the information is not available, the function will return an empty string "", or "en" for "English" language.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Этот код не является кодом страны расположения, который возвращается, а код языка ОС.
- В нижеследующей таблице приводятся примеры некоторых из двух основных кодов букв, определенных в стандарте ISO 639:

[Карточка темы](../Темы/OS_And_Compiler.md#p-7de40ab078e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_language.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_language.htm)

## os_get_region

`os_get_region()` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку с двумя или тремя буквами Regional Code для OS, которая запускает игру, как установлено стандартом ISO 3166-1. Если информация отсутствует, она будет содержать просто пустую строчку ".

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string with the two or three letter Regional Code for the OS that is running the game, as set by the ISO3166-1 standard. If the information is not available, it will hold simply an empty string "".

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это не региональный код местоположения, который возвращается, а код регионального языка ОС.

[Карточка темы](../Темы/OS_And_Compiler.md#p-7a73fbe89506) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_get_region.htm)

## os_is_network_connected

`os_is_network_connected([attempt_connection])` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, есть ли в вашем устройстве подключение к Интернету. В зависимости от значения аргумента attempt_connection и ОС, оно может попытаться установить связь перед возвращением значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `attempt_connection` | `Constant.NetworkConnectType` | Необязательный | ФАКУЛЬТАТИВНО! Установите этот параметр на значение, отличное от network_connect_none, чтобы попробовать соединение уровня OS, когда он называется. |

Подсказка имён компилятора — `os_is_network_connected(attempt_connection,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check if your device currently has an internet connection. Depending on the value of the attempt_connection argument and the OS, it may attempt to make a connection before returning a value.

`attempt_connection` — OPTIONAL! Set this parameter to a value other than network_connect_none to attempt an OS level connection when called.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция проверяет внутреннее устройство API, которое контролирует соединения и таким образом может вернуть true, если имеется блютутное соединение, Wi-Fi или даже просто нормальное сетевое соединение, которое позволяет доступ в Интернет. Это означает, что он не всегда может быть точным на всех платформах.
- Он вернет true, если вернёт, или false, если нет.
- Функция имеет факультативный аргумент, позволяющий/отключаемый, когда она называется, установить связь.
- Вы можете передать одну из следующих констант в аргумент attempt_connection:

[Карточка темы](../Темы/OS_And_Compiler.md#p-811bd8e2a071) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_network_connected.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_network_connected.htm)

## os_is_paused

`os_is_paused()` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для проверки того, работает ли устройство игра или нет.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to check if the device the game is running on is paused or not.

</details>

**Особенности применения**

- При разработке мобильных устройств необходимо иметь способ проверить, что устройство все еще сосредоточено на вашей игре или нет, особенно если ваша игра на iOS, Android или Windows Phone, тогда она может быть прервана телефонными звонками и другими приложениями.
- Следует отметить, что эта функция будет включать любой код, содержащийся в блоке кодов на устройствах, но затем GameMaker будет приостановлен сразу же после того, как устройство засекет игру в качестве фонового процесса.
- Если вы используете эту функцию на Windows, Ubuntu (Linux), MacOS или HTML5, то эта функция сжимается только на один шаг до true, когда игра теряет фокус, и затем она снова вернется false до тех пор, пока игра не будет сфокусирована (и снова потеряет).

[Карточка темы](../Темы/OS_And_Compiler.md#p-2d95d717480d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_is_paused.htm)

## os_lock_orientation

`os_lock_orientation(flag)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно "заблокировать" ваше устройство на текущую ориентацию, пока вы не "свободите" это позволит все параметры игры снова включить настройки для этой целевой платформы. Заметьте, что вы, вероятно, хотите подтвердить ориентацию как нужно перед блокировкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Bool` | Обязательный | Установить на true или false для включения или отключения системы блокировки ориентации. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can "lock" your device to the current orientation until such time as you "free" it to allow all Game Options enabled orientations again for that target platform. Note that you likely want to confirm the orientation is as desired before locking.

`flag` — Set to true or false to enable or disable orientation locking.

</details>

[Карточка темы](../Темы/OS_And_Compiler.md#p-eda6b62c7db4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_lock_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_lock_orientation.htm)

## os_powersave_enable

`os_powersave_enable(flag)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно включить или выключить элементы устройства для сохранения энергии. Это важно, поскольку определенные игры (например, те, которые используют функции наклона) не могут генерировать события, которые ОС может интерпретировать как вход пользователя и таким образом отключить экран или выйти из игры. При установке этой функции на false вы можете отключить функции для сохранения энергии и обеспечить, чтобы экран (и игра) всегда функционировал.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Bool` | Обязательный | Установить на true или false для включения или отключения функций силовой защиты. |

Подсказка имён компилятора — `os_powersave_enable(enable)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can turn on or off the power saving features of the device. This is important as certain games (for example those that use the tilt functions) may not generate events that the OS can interpret as being user input and so shut down the screen or exit the game. By setting this function to false you can disable the power saving features and ensure that the screen (and game) are always functioning.

`flag` — Set to true or false to enable or disable powersave functions.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Это касается только целей iOS и Android.

[Карточка темы](../Темы/OS_And_Compiler.md#p-95db8c5a6a44) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_powersave_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_powersave_enable.htm)

## os_request_permission

`os_request_permission(permission, [...])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция запрашивает OS для специального разрешения. На Android строки должны быть оформлены как "android.permission. &gt;permission&gt;. На GXgames вы можете запросить разрешение "DevicMotion" для запроса доступа к информации о ориентации на определенных браузерах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `permission` | `String` | Обязательный | Разрешение просить |
| `...` | `ArgumentIdentity` | Повторяемый | Более факультативные разрешения |

Подсказка имён компилятора — `os_request_permission(permission,..)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function requests the OS for a specific permission. On Android the string should be formatted as "android.permission.&lt;permission&gt;". On GXgames you can request the permission "DeviceMotion" to request access to orientation information on certain browsers.

`permission` — The permission to request

`...` — More optional permissions

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы можете одновременно запросить несколько разрешений, передавая несколько аргументов в функцию.
- Эта функция будет впоследствии приводить в действие системное асинхронное событие, в котором встроенная в async_load DS карта будет содержать следующие пары ключей/значений:
- Следует отметить, что следующие разрешения поддерживаются в основном GameMaker, но считаются "опасными" Google и как таковые должны быть прямо запрошены (отметьте также, что некоторые разрешения могут запрашиваться с использованием Android Game Operations без необходимости выполнения этой функции):

[Карточка темы](../Темы/OS_And_Compiler.md#p-9730e6b52efc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_request_permission.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_request_permission.htm)

## os_set_orientation_lock

`os_set_orientation_lock(landscape_enable, portrait_enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно "заблокировать" ваше устройство на текущую ориентацию, пока вы не "свободите" это позволит все параметры игры снова включить настройки для этой целевой платформы. Заметьте, что вы, вероятно, хотите подтвердить ориентацию как нужно перед блокировкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `landscape_enable` | `Bool` | Обязательный | true, если допускается ландшафтная ориентация, false, в противном случае |
| `portrait_enable` | `Bool` | Обязательный | true, если допускается ориентация портатива, false в противном случае |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can "lock" your device to the current orientation until such time as you "free" it to allow all Game Options enabled orientations again for that target platform. Note that you likely want to confirm the orientation is as desired before locking.

`landscape_enable` — true if landscape orientation is allowed, false otherwise

`portrait_enable` — true if portait orientation is allowed, false otherwise

</details>

**Особенности применения**

- Назвать эту функцию отключит перевернутые версии обеих направлений, которые найдены в Android/ iOS Game Operations.
- Это позволяет как ландшафтным, так и портретным образом ориентироваться.

[Карточка темы](../Темы/OS_And_Compiler.md#p-d44c570a648a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/os_set_orientation_lock.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/os_set_orientation_lock.htm)

## parameter_count

`parameter_count()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает количество командных параметров, переданных в игру. Обратите внимание, что эта функция работает на платформе HTML5, используя параметры URL.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the number of command-line parameters passed to the game. Note that this function works on the HTML5 platform, retrieving the URL parameters.

</details>

**Особенности применения**

- Параметры командной линии - дополнительные команды, которые вы можете передать бывшему, чтобы изменить порядок работы программы.
- Вы можете найти число параметров для текущей игры, используя эту функцию, где первый параметр имеет индекс 1, а последний имеет индекс, возвращенный функцией (значение 0 является специальным в том смысле, что это имя игры может быть реализовано, включая путь).

[Карточка темы](../Темы/OS_And_Compiler.md#p-b78acb5c2d6f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_count.htm)

## parameter_string

`parameter_string(n)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает значение параметра командной линии в заданном положении. Обратите внимание, что эта функция работает на платформе HTML5, используя параметры URL.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `n` | `Real` | Обязательный | Числовой параметр. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the value of the command-line parameter at the given position. Note that this function works on the HTML5 platform, retrieving the URL parameters.

</details>

**Особенности применения**

- Параметры командной линии - дополнительные команды, которые вы можете передать бывшему, чтобы изменить порядок работы программы.
- Вы можете найти число параметров для текущей игры, используя функцию parameter_count, где первый параметр имеет индекс 1, а последний имеет индекс, возвращенный функцией (значение 0 является специальным в том смысле, что это имя игры может быть реализовано, включая путь).

[Карточка темы](../Темы/OS_And_Compiler.md#p-36cd979284e3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/parameter_string.htm)

## scheduler_resolution_get

`scheduler_resolution_get()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для извлечения разрешения на Windows нитей рейфера в миллисекунды. Если разрешение лайнера установлено по умолчанию (как установлено Windows), функция вернется -1.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve the resolution of the Windows thread scheduler in milliseconds. If the scheduler's resolution is set to the default value (as set by Windows), the function will return -1.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция предназначена только для окон.
- Информацию о графике для ниток см. на странице scheduler_resolution_set().
- Этот пример позволяет получить разрешение Windows нитевидного календаря и хранить его в переменной "scheduler_resolution".

[Карточка темы](../Темы/OS_And_Compiler.md#p-3cd4acd4def2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_get.htm)

## scheduler_resolution_set

`scheduler_resolution_set(milliseconds)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для изменения разрешения нитей динамометра Windows. Значение разрешения, указанное в аргументе, должно быть в миллисекундах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `milliseconds` | `Real` | Обязательный | Новое значение разрешения (в миллисекундах) или -1 для по умолчанию |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to change the resolution of the Windows thread scheduler. The resolution value supplied in the argument needs to be in milliseconds.

`milliseconds` — The new resolution value (in milliseconds) or -1 for default

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция предназначена только для окон.
- По умолчанию, GameMaker использует разрешение в 1 миллисекунду, которое является наименьшим допустимым разрешением и дает наилучшие результаты.
- Вы можете предложить -1 в качестве аргумента, чтобы вернуть разрешение к его нормальному значению (как установлено Windows).
- Этот пример устанавливает разрешение нитей метки Windows на 2 миллисекунды.

[Карточка темы](../Темы/OS_And_Compiler.md#p-74ccf04ab384) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/OS_And_Compiler/scheduler_resolution_set.htm)
