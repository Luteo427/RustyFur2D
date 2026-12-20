# Game Input

[Все разделы](../Темы.md)

<a id="p-138d708e2dc7"></a>

## Device Input

Когда ваша игра нацелена на платформы, которые позволяют много-прикосновение, вы должны использовать эти функции. Они работают так же, как и ПК, если он имеет несколько мышей, и константы, которые проверяются, те же, что и те, которые используются для стандартных функций мыши:

Разделы страницы — Note on Mouse Coordinates, Function Reference, General, Keypad, Tilt.

Все функции могут принимать значение "прикосновения", которое соответствует прикосновению к дисплею устройства.

На устройствах с прикосновением к экрану в качестве эквивалента события с правой кнопкой мыши возвращается двойной кран.

Обратите внимание, что на мобильных устройствах (Android, iOS и Windows Phone) вы можете использовать заднюю кнопку в любое время, так как она отображается в заднем пространстве клавиатуры, которое является константой GameMaker клавиатуры vk_backspace, так что вы можете проверить этот ключ и выполнить действия на этих устройствах, как если бы была использована задняя кнопка.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/Device_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/Device_Input.htm)

<a id="p-06d01da6fb13"></a>

## device_get_tilt_x

Эта функция возвращает значение от -1 до 1 в зависимости от угла "углы" устройства.

[Сигнатура и параметры device_get_tilt_x](../API/Game_Input.md#device_get_tilt_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_x.htm)

<a id="p-af9335d49a80"></a>

## device_get_tilt_y

Эта функция возвращает значение от -1 до 1 в зависимости от угла "углы" устройства.

[Сигнатура и параметры device_get_tilt_y](../API/Game_Input.md#device_get_tilt_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_y.htm)

<a id="p-9196edc428f9"></a>

## device_get_tilt_z

Эта функция возвращает значение от -1 до 1 в зависимости от угла "углы" устройства.

[Сигнатура и параметры device_get_tilt_z](../API/Game_Input.md#device_get_tilt_z)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_z.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_z.htm)

<a id="p-c4ec3a12a939"></a>

## device_is_keypad_open

Проверяет устройство для клавиатуры, и, если оно доступно, возвращает true, в противном случае возвращает false. Обратите внимание, что эта функция предназначена главным образом для использования с устройствами Android.

[Сигнатура и параметры device_is_keypad_open](../API/Game_Input.md#device_is_keypad_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_is_keypad_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_is_keypad_open.htm)

<a id="p-188b91c41372"></a>

## device_mouse_check_button

Эта функция возвращает true или false в зависимости от того, удерживается ли эта кнопка мыши на данном устройстве. Для кнопки мыши вы можете предоставить одну из констант, перечисленных на этой странице.

[Сигнатура и параметры device_mouse_check_button](../API/Game_Input.md#device_mouse_check_button)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button.htm)

<a id="p-2fd7703acbe0"></a>

## device_mouse_check_button_pressed

Эта функция возвращает true или false в зависимости от того, было ли указанное вами устройство «прикоснуто» (сцеплено) или нет.

[Сигнатура и параметры device_mouse_check_button_pressed](../API/Game_Input.md#device_mouse_check_button_pressed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_pressed.htm)

<a id="p-6fc798d574d9"></a>

## device_mouse_check_button_released

Эта функция возвращает true или false в зависимости от того, было ли выпущено устройство, указанное вами.

[Сигнатура и параметры device_mouse_check_button_released](../API/Game_Input.md#device_mouse_check_button_released)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_released.htm)

<a id="p-c936a6df7e59"></a>

## device_mouse_dbclick_enable

Эта функция может использоваться для установки устройства для обнаружения двойного крана mb_left (левая кнопка мыши) в качестве ввода mb_right (правая кнопка мыши).

[Сигнатура и параметры device_mouse_dbclick_enable](../API/Game_Input.md#device_mouse_dbclick_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_dbclick_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_dbclick_enable.htm)

<a id="p-90433162f4e3"></a>

## device_mouse_raw_x

Эта функция возвращает первичное x положение прикосновения к устройству. Это означает, что оно возвращает фактическое определение положения x, которое касается, а не GameMaker, и как таковое будет игнорировать такие вещи, как положение обзора и масштабирование.

[Сигнатура и параметры device_mouse_raw_x](../API/Game_Input.md#device_mouse_raw_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_x.htm)

<a id="p-55f0d20f5910"></a>

## device_mouse_raw_y

Эта функция возвращает положение прикосновения на устройстве в сыром y. Это означает, что оно возвращает фактическое определение положения y, которое касается, а не GameMaker, и как таковое будет игнорировать такие вещи, как положение просмотра и масштабирование.

[Сигнатура и параметры device_mouse_raw_y](../API/Game_Input.md#device_mouse_raw_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_y.htm)

<a id="p-016e345735f2"></a>

## device_mouse_x

Эта функция возвращает x положение прикосновения к устройству. Если вы запускаете это на модулях HTML5 или ПК и Mac, то это значение постоянно обновляется, пока устройство (обычно мышь) включается, но для мобильных устройств, это будет обновляться только при прикосновении экрана и заметьте, что максимальное число прикосновений, которые можно обнаружить, будет в значительной степени зависеть от используемого устройства и ОС, которое он работает.

[Сигнатура и параметры device_mouse_x](../API/Game_Input.md#device_mouse_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x.htm)

<a id="p-68933815c4cc"></a>

## device_mouse_x_to_gui

Эта функция возвращает x положение прикосновения к устройству по отношению к слою GUI. Поскольку слой GUI может быть установлен на другой размер независимо от разрешения экрана и размера комнаты, иногда бывает сложно получить точную точку на слое GUI, что пользователь коснулся экрана.

[Сигнатура и параметры device_mouse_x_to_gui](../API/Game_Input.md#device_mouse_x_to_gui)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x_to_gui.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x_to_gui.htm)

<a id="p-443bfcaa4e62"></a>

## device_mouse_y

Эта функция возвращает положение y прикосновения к устройству. Если вы работаете с этим на модулях HTML5 или ПК и Mac, то это значение постоянно обновляется, если устройство (обычно мышь) включено, но для мобильных устройств, оно будет обновляться только при прикосновении экрана и заметьте, что максимальное число прикосновений, которые можно обнаружить, будет в значительной степени зависеть от используемого устройства и ОС, которое он работает.

[Сигнатура и параметры device_mouse_y](../API/Game_Input.md#device_mouse_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y.htm)

<a id="p-6b575f768534"></a>

## device_mouse_y_to_gui

Эта функция возвращает y положение прикосновения к устройству по отношению к слою GUI. Поскольку слой GUI может быть установлен на другой размер независимо от разрешения экрана и размера комнаты, иногда бывает сложно получить точную точку на слое GUI, что пользователь прикоснулся к экрану.

[Сигнатура и параметры device_mouse_y_to_gui](../API/Game_Input.md#device_mouse_y_to_gui)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y_to_gui.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y_to_gui.htm)

<a id="p-a3de5c8c1dca"></a>

## Gamepad Input

GameMaker имеет ряд специальных функций, которые могут быть использованы для обнаружения как аналогового, так и цифрового управления с помощью нескольких подключенных контроллеров игр. Эти функции работают по аналогии с устройствами Ввода, в том смысле, что вы можете обнаружить до четырех различных XInput контроллеров игр, которые подсоединены (и до 8 диспетчеров DirectInput) и иметь дело с входом от каждой из них, используя одни и те же функции.

Разделы страницы — Detecting Gamepads, Input Constants, Mapping Database, Platform Compatibility, Functions, General, Info &amp; Config, Checking Input, Custom Mappings.

При включении в ваше устройство (или при его удалении) контроллер игры включается событие системы Async, которое позволяет вам справиться с ситуацией с помощью соответствующих функций.

Google Control "Slots" индексируется от 0 вверх, и фактические слоты, которые присваивает контроллер игры, будут зависеть от целого ряда факторов, не в последнюю очередь от OS, на которой работает игра:

Рекомендуется прочитать пример контроллера игр в Movement and Control, чтобы понять, как можно обнаружить и использовать контроллеры игр.

Это событие не будет запущено, если только в вашем коде игры не имеется по крайней мере одной функции gamepad_* или GML Visual действия. Победитель будет инициализировать подсистему контроллера игры только при использовании функций в проекте, так что если они не присутствуют, то добавление/перезапуск контроллеров игры не вызовет системное событие.

Примечание Реориентация игрового контроллера — это Quaternion, поэтому он имеет четыре значения (X, Y, Z и W). * Эти константы поддерживаются только на PS4 и PS5, и когда они используются на других платформах, входные функции возвращают 0, даже при использовании DulleSense Game контроллер.

ПРИМЕЧАНИЕ Эти функции касаются только Windows Nasktop, Ubuntu, Macos и Android. На Windows они действительны только для устройств прямого ввода.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/Gamepad_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/Gamepad_Input.htm)

<a id="p-adcaf086ee4c"></a>

## gamepad_axis_count

Эта функция возвращает количество "осей" управления проверяемым устройством.

[Сигнатура и параметры gamepad_axis_count](../API/Game_Input.md#gamepad_axis_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_count.htm)

<a id="p-a8b658cfb607"></a>

## gamepad_axis_value

Вы можете использовать эту функцию, чтобы получить значение различных осей из данного слота контроллера игры. Вы поставляете считываемый индекс игры контроллера для проверки вместе с осью индексом константы (перечислен здесь), или целое значение от 0 до gamepad_axis_count()-1.

[Сигнатура и параметры gamepad_axis_value](../API/Game_Input.md#gamepad_axis_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_value.htm)

<a id="p-c69fe466b206"></a>

## gamepad_button_check

Эта функция будет возвращена true или false в зависимости от того, будет ли обнаружена указанная кнопка контроллера игры как удерживаемая или нет. Если вы проверяете аналоговую кнопку, то проверка принимает во внимание установление порогового значения и только возвращает true, в то время как входное значение превышает установленный пороговый уровень (вы можете получить это значение с помощью функции gamepad_button_value).

[Сигнатура и параметры gamepad_button_check](../API/Game_Input.md#gamepad_button_check)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check.htm)

<a id="p-96f3cd86a123"></a>

## gamepad_button_check_pressed

Эта функция возвращает true или false в зависимости от того, была ли обнаружена нажатая или нет кнопка контроллера игры. Заметьте, что эта функция будет приводиться в действие только один раз для кнопки, когда она впервые нажата.

[Сигнатура и параметры gamepad_button_check_pressed](../API/Game_Input.md#gamepad_button_check_pressed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_pressed.htm)

<a id="p-59eaba73cb96"></a>

## gamepad_button_check_released

Эта функция будет возвращена true или false в зависимости от того, установлена ли указанная кнопка контроллера игры как выпущенная или нет. Заметьте, что эта функция будет приводиться в действие только один раз для кнопки в момент, когда она была выпущена.

[Сигнатура и параметры gamepad_button_check_released](../API/Game_Input.md#gamepad_button_check_released)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_released.htm)

<a id="p-8e9e245a7410"></a>

## gamepad_button_count

Эта функция повторит общее число кнопок, доступных для контроллера игры, подключенного к данному устройству "Slot".

[Сигнатура и параметры gamepad_button_count](../API/Game_Input.md#gamepad_button_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_count.htm)

<a id="p-ec7120d69ede"></a>

## gamepad_button_value

С помощью функции можно получить текущее значение аналоговой кнопки, от 0 до 1, где 0 не является давлением и 1 - полным давлением. Вы подаете считываемый индекс слота игрового контроллера для проверки, вместе с константой кнопки (перечисленной здесь), или целое значение между 0 - gamepad_button_count() - 1.

[Сигнатура и параметры gamepad_button_value](../API/Game_Input.md#gamepad_button_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_value.htm)

<a id="p-cc93b21062f7"></a>

## gamepad_enumerate

Эта функция заставляет перечислить устройство, которое будет происходить в ответ на изменение устройства Bluetooth на Android, обновляя список подключенных устройств.

[Сигнатура и параметры gamepad_enumerate](../API/Game_Input.md#gamepad_enumerate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_enumerate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_enumerate.htm)

<a id="p-999ca67479fd"></a>

## gamepad_get_axis_deadzone

Эта функция может использоваться для получения значения "мертвой зоны" оси джойстика. Вы указываете слот устройства, который должен получить, и функция возвращает значение от 0 до 1, когда значение отражает пороговое значение, в котором ось джойстика считается равной 0.

[Сигнатура и параметры gamepad_get_axis_deadzone](../API/Game_Input.md#gamepad_get_axis_deadzone)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_axis_deadzone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_axis_deadzone.htm)

<a id="p-465e44ebe01b"></a>

## gamepad_get_button_threshold

Эта функция может использоваться для обнаружения нынешнего порогового значения аналоговых кнопок для данного устройства. По умолчанию порог для всех аналоговых кнопок составляет 0,5, а диапазон от 0 до 1.

[Сигнатура и параметры gamepad_get_button_threshold](../API/Game_Input.md#gamepad_get_button_threshold)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_button_threshold.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_button_threshold.htm)

<a id="p-677176466c59"></a>

## gamepad_get_description

Эта функция возвращает строку с описанием данного контроллера игры, например, контроллер PS3 может вернуть строку, аналогичную "PLAYSTATAT(R)3 Регулятору", или контроллер Xbox 360 может вернуть "Xbox 360 контролер игры (XInput StANDARD контроллер игры).

[Сигнатура и параметры gamepad_get_description](../API/Game_Input.md#gamepad_get_description)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_description.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_description.htm)

<a id="p-69ac713466e3"></a>

## gamepad_get_device_count

Эта функция либо дает вам количество площадок для игр, подключенных, либо число доступных "лоток" для игровых площадок, которые будут подключены.

[Сигнатура и параметры gamepad_get_device_count](../API/Game_Input.md#gamepad_get_device_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_device_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_device_count.htm)

<a id="p-bf27ff2ee7e9"></a>

## gamepad_get_guid

С помощью функции можно получить GUID для контроллера игры, подключенного к указанному индексу слота. Вы поставляете слот контроллера игры для проверки (от 0 до 11), и функция возвращает одну из следующих строк:

[Сигнатура и параметры gamepad_get_guid](../API/Game_Input.md#gamepad_get_guid)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_guid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_guid.htm)

<a id="p-1008e8d5da5f"></a>

## gamepad_get_mapping

Функция служит для извлечения картографической строки для контроллера игры. Эта строка будет либо:

[Сигнатура и параметры gamepad_get_mapping](../API/Game_Input.md#gamepad_get_mapping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_mapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_mapping.htm)

<a id="p-95cda4b95db1"></a>

## gamepad_get_option

Функция служит для извлечения указанного значения опции. Вы поставляете контроллер игры "Slot" для проверки, а также опционную строку и функция возвращает соответствующее значение.

[Сигнатура и параметры gamepad_get_option](../API/Game_Input.md#gamepad_get_option)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| "allow_rotation" | tvOS | Возвращается ли Siri Diletive будет заблокирован (ie: может использоваться только вертикально) или нет. |
| "dpad_absolute" | tvOS | Возвращается ли Siri Disectpad принимает абсолютный вход или относительный ввод. |
| device | Real | Какое устройство контроллера игры нужно проверить. |
| option_name | String | Название опции для получения значения (строки, см. таблицу выше) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_option.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_option.htm)

<a id="p-d73a0827ac4e"></a>

## gamepad_hat_count

Эта функция возвращает общее число шляп, имеющихся для контроллера игры, подсоединенного к данному устройству "Slot".

[Сигнатура и параметры gamepad_hat_count](../API/Game_Input.md#gamepad_hat_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_count.htm)

<a id="p-f563862d290b"></a>

## gamepad_hat_value

С помощью функции можно получить текущее значение контроллера игры "hat". Возвращенное значение шляпы является битмаской для различных направлений, где:

[Сигнатура и параметры gamepad_hat_value](../API/Game_Input.md#gamepad_hat_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_value.htm)

<a id="p-3e7c0e3b8d38"></a>

## gamepad_is_connected

Эта функция будет возвращаться независимо от того, связан ли контроллер игры с данным «лотом» (возвращение true) или нет (возвращение false).

[Сигнатура и параметры gamepad_is_connected](../API/Game_Input.md#gamepad_is_connected)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_connected.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_connected.htm)

<a id="p-f5ec8db98aa6"></a>

## gamepad_is_supported

С помощью функции можно узнать, поддерживает ли целевая платформа игровые площадки (возвращение true) или нет (возвращение false).

[Сигнатура и параметры gamepad_is_supported](../API/Game_Input.md#gamepad_is_supported)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_supported.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_supported.htm)

<a id="p-85fbfd1575cc"></a>

## gamepad_remove_mapping

Функция служит для удаления текущего картирования устройства из данного индекса слота контроллера игры. После вызова индекс слота необходимо будет перепланировать с использованием gamepad_test_mapping функции, если вы хотите использовать константы контроллеров игры для правильного обнаружения ввода данных (прямые вводимые данные всегда можно извлечь с помощью gamepad_axis_count/gamepad_button_count/gamepad_hat_count и gamepad_axis_value/gamepad_button_value/gamepad_hat_value).

[Сигнатура и параметры gamepad_remove_mapping](../API/Game_Input.md#gamepad_remove_mapping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_remove_mapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_remove_mapping.htm)

<a id="p-34313fd7455a"></a>

## gamepad_set_axis_deadzone

Эта функция может использоваться для установки "мертвой зоны" оси джойстика. Вы определяете срез устройства, который будет установлен, и затем устанавливает значение от 0 до 1, и если входное значение меньше указанного значения, ось джойстика считается равной 0.

[Сигнатура и параметры gamepad_set_axis_deadzone](../API/Game_Input.md#gamepad_set_axis_deadzone)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_axis_deadzone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_axis_deadzone.htm)

<a id="p-b49cb75bee25"></a>

## gamepad_set_button_threshold

Эта функция может использоваться для установления нынешнего порогового значения аналоговых кнопок для данного устройства. По умолчанию порог для всех аналоговых кнопок составляет 0,5, а диапазон от 0 до 1.

[Сигнатура и параметры gamepad_set_button_threshold](../API/Game_Input.md#gamepad_set_button_threshold)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_button_threshold.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_button_threshold.htm)

<a id="p-fcc807d2bdd7"></a>

## gamepad_set_colour

Эта функция может использоваться для установления цвета СИД в регуляторе PlayStation. Вы определяете слот устройства для установки, а затем даете цвет, который может быть любой из цветовых констант или цветовое значение, созданное с использованием конкретных цветовых функций или значения HEX (как $FFFFFFF).

[Сигнатура и параметры gamepad_set_colour](../API/Game_Input.md#gamepad_set_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_colour.htm)

<a id="p-9d735d1af8c9"></a>

## gamepad_set_option

Функция служит для установки любого из имеющихся опций контроллеров игры. Вы поставляете контроллер игры "Slot" для установки опции, а также опционную строку для настройки и значение для использования.

[Сигнатура и параметры gamepad_set_option](../API/Game_Input.md#gamepad_set_option)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| "allow_rotation" | tvOS | Установите, будет ли дистанция Siri блокирована вращение (ie: может использоваться только вертикально) или нет. |
| "dpad_absolute" | tvOS | Укажите, принимает ли Siri дистанционный патчпад абсолютный вход или относительный вход. |
| device | Real | Какой контроллер игры "разблокировать" для установки. |
| option_name | String | Название опции для установки (строка, см. таблицу выше) |
| value | Real, Boolean, or String | Значение для установки опции (может быть булевым, реальным или струнным - см. таблицу выше) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_option.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_option.htm)

<a id="p-2bbcc0fa456f"></a>

## gamepad_set_vibration

С помощью функции можно установить вибрацию двигателей контроллеров игры, с любым двигателем, использующим значение от 0 (без вибрации) до 1 (полная вибрация).

[Сигнатура и параметры gamepad_set_vibration](../API/Game_Input.md#gamepad_set_vibration)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_vibration.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_vibration.htm)

<a id="p-acafe46a35ee"></a>

## gamepad_test_mapping

Функция служит для построения карты контроллера игры на тех мишенях, которые позволяют ей. Вы предлагаете индекс "лоток" для контроллера игры, а затем строку карты, которая должна была быть создана с использованием формата SDL со следующими полями:

[Сигнатура и параметры gamepad_test_mapping](../API/Game_Input.md#gamepad_test_mapping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_test_mapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_test_mapping.htm)

<a id="p-42a6e58f45e9"></a>

## Game Input

Основная вещь, которая делает игру игрой, это взаимодействие с игроком. Это достигается с помощью различных средств, с клавиатурой и мышью на компьютерах и через прикосновение экрана и устройства, наклоняющиеся на мобильный, или даже через контроллер игры на всех платформах!

Для начала в GameMaker году вы будете использовать специальную мышь или клавиатуру на персональных компьютерах или жесты на мобильном, но иногда вам нужно больше контроля, чем эти события, или вы хотите включить контроллер игры или несколько различных опций управления.

В ваших играх есть большое количество функций для ввода и контроля, и поэтому они разделены на разделы, связанные с конкретными методами ввода, чтобы облегчить поиск того, что вам нужно.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Game_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Game_Input.htm)

<a id="p-72e33a03863d"></a>

## Gesture Input

Входящие функции устройства все хорошо и хорошо подходят для работы с простыми прикосновениями на экране или для ориентации устройства, но иногда вы хотите, чтобы ваши проекты обнаруживали более сложные вещи, например, возможность таскать или "фликировать" объектный пример по комнате. Эти вещи могут быть сделаны с функциями Устройство, но для облегчения вещей GameMaker имеет полный диапазон Gesture Eventions для обнаружения двойных кранов, таскания, щелчков, щипков и вращения как на объекте, так и на глобальном уровне, а также для возвращения информации о событии.

Существует следующая функция жестов:

Эти функции не будут работать на целевой платформе HTML5. Они не будут давать ошибки, если они будут использоваться, а будут просто игнорироваться.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/Gesture_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/Gesture_Input.htm)

<a id="p-2316f46196e7"></a>

## event_data

Эта переменная является глобальной по своему охвату и используется для хранения карты DS, когда она используется в соответствующем событии (например, Gesture Eventions and Broadcasting Messages), а также неверный идентификатор карты DS (-1) во все другие периоды времени.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/event_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/event_data.htm)

<a id="p-b8bcfedc80e9"></a>

## gesture_double_tap_distance

Эта функция используется для определения расстояния, в пределах которого вы должны прикоснуться/сцепить экран снова после одного крана, чтобы вызвать двойную гестюру. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

[Сигнатура и параметры gesture_double_tap_distance](../API/Game_Input.md#gesture_double_tap_distance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_distance.htm)

<a id="p-39c37d2c91e8"></a>

## gesture_double_tap_time

Эта функция используется для определения времени между двумя прикосновениями/ щелчками, чтобы вызвать событие с двойной гестрацией. Это время измеряется в секундах и имеет значение по умолчанию 0,16.

[Сигнатура и параметры gesture_double_tap_time](../API/Game_Input.md#gesture_double_tap_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_time.htm)

<a id="p-272b26325363"></a>

## gesture_drag_distance

Эта функция используется для определения расстояния, которое требуется для сверкающего гестрового события, которое должно быть спровоцировано движением прикосновения или щелчка. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

[Сигнатура и параметры gesture_drag_distance](../API/Game_Input.md#gesture_drag_distance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_distance.htm)

<a id="p-685c0f7fb723"></a>

## gesture_drag_time

Эта функция используется для определения времени, которое требуется для проведения события Драг Гестров прикосновением или щелчком. На этот раз также повлияет на то, как активируется событие Тэп как прикосновение/сцепление и высвобождение до этого момента будет считаться Tap.

[Сигнатура и параметры gesture_drag_time](../API/Game_Input.md#gesture_drag_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_time.htm)

<a id="p-7b291e9ce84f"></a>

## gesture_flick_speed

Эта функция используется для определения скорости, требуемой для запуска события Флик Гестрельного при выходе прикосновения или щелчка. Скорость измеряется в дюймах в секунду и имеет значение по умолчанию 2,0.

[Сигнатура и параметры gesture_flick_speed](../API/Game_Input.md#gesture_flick_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_flick_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_flick_speed.htm)

<a id="p-702790a340d9"></a>

## gesture_get_double_tap_distance

Эта функция используется для получения расстояния, в пределах которого вы должны прикоснуться/сцепить экран снова после одного крана, чтобы вызвать двойную гестюру. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

[Сигнатура и параметры gesture_get_double_tap_distance](../API/Game_Input.md#gesture_get_double_tap_distance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_distance.htm)

<a id="p-4d35fc095c46"></a>

## gesture_get_double_tap_time

Эта функция используется для получения времени между двумя прикосновениями/ щелчками, чтобы вызвать событие с двойной гестрацией. Время измеряется в секундах и имеет значение по умолчанию 0,10.

[Сигнатура и параметры gesture_get_double_tap_time](../API/Game_Input.md#gesture_get_double_tap_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_time.htm)

<a id="p-94fbd0d32699"></a>

## gesture_get_drag_distance

Эта функция используется для определения расстояния, которое требуется для приведения в действие сенсационного процесса, вызванного движением прикосновения или щелчка. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

[Сигнатура и параметры gesture_get_drag_distance](../API/Game_Input.md#gesture_get_drag_distance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_distance.htm)

<a id="p-d93f3bc2006d"></a>

## gesture_get_drag_time

Эта функция используется для того, чтобы получить время, необходимое для начала процесса драга, которое должно быть спровоцировано прикосновением или щелчком. На этот раз также повлияет на то, как активируется событие Тэп как прикосновение/ щелчок и высвобождение до этого момента будет считаться Tap.

[Сигнатура и параметры gesture_get_drag_time](../API/Game_Input.md#gesture_get_drag_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_time.htm)

<a id="p-96562966121a"></a>

## gesture_get_flick_speed

Эта функция используется для того, чтобы скорость, требуемая для запуска события Флик Гестр, была включена при нажатии или щелчке. Скорость измеряется в дюймах в секунду и имеет значение по умолчанию 2,0.

[Сигнатура и параметры gesture_get_flick_speed](../API/Game_Input.md#gesture_get_flick_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_flick_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_flick_speed.htm)

<a id="p-bb4c68040b7b"></a>

## gesture_get_pinch_angle_away

Эта функция используется для определения угла, в пределах которого прикосновение должно отходить от другого прикосновения, прежде чем может быть потенциально запущено вытяжное скопление. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

[Сигнатура и параметры gesture_get_pinch_angle_away](../API/Game_Input.md#gesture_get_pinch_angle_away)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_away.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_away.htm)

<a id="p-ddc53c2d909f"></a>

## gesture_get_pinch_angle_towards

Эта функция используется для определения угла, в котором прикосновение должно двигаться к другому прикосновению, прежде чем может быть запущен Пинч в гестре. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

[Сигнатура и параметры gesture_get_pinch_angle_towards](../API/Game_Input.md#gesture_get_pinch_angle_towards)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_towards.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_towards.htm)

<a id="p-b9c577b87c93"></a>

## gesture_get_pinch_distance

Эта функция используется для определения расстояния, в пределах которого вы должны прикоснуться к экрану/сцепить его и двигаться двумя пальцами перед тем, как вы запустите Pinch Gesture. Расстояние измеряется дюймами и имеет значение по умолчанию 0,1.

[Сигнатура и параметры gesture_get_pinch_distance](../API/Game_Input.md#gesture_get_pinch_distance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_distance.htm)

<a id="p-7c1460c8911f"></a>

## gesture_get_rotate_angle

Эта функция используется для получения угла, который должен превышать пару прикосновений, чтобы вызвать поворотную скачку. Этот угол измеряется в градусах и имеет значение по умолчанию 5о.

[Сигнатура и параметры gesture_get_rotate_angle](../API/Game_Input.md#gesture_get_rotate_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_angle.htm)

<a id="p-ee4382bef9e1"></a>

## gesture_get_rotate_time

Эта функция используется для получения времени, в течение которого пара прикосновений должна вращаться в последовательном направлении для запуска поворачивания стартовой гестры. Время измеряется в секундах и имеет значение по умолчанию 0,16s.

[Сигнатура и параметры gesture_get_rotate_time](../API/Game_Input.md#gesture_get_rotate_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_time.htm)

<a id="p-e5a035deddc4"></a>

## gesture_get_tap_count

Эта функция используется для проверки того, включен ли или отключен кран. Функция возвращает true, если включен, и false в противном случае, и вы можете включить или отключить кран подсчёт с помощью функции gesture_tap_count().

[Сигнатура и параметры gesture_get_tap_count](../API/Game_Input.md#gesture_get_tap_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_tap_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_tap_count.htm)

<a id="p-c58aa9ebedef"></a>

## gesture_pinch_angle_away

Эта функция используется для определения угла, в пределах которого прикосновение должно отходить от другого прикосновения, прежде чем может быть потенциально запущено вытяжное скопление. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

[Сигнатура и параметры gesture_pinch_angle_away](../API/Game_Input.md#gesture_pinch_angle_away)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_away.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_away.htm)

<a id="p-874bb7a4a450"></a>

## gesture_pinch_angle_towards

Эта функция используется для определения угла, в котором прикосновение должно двигаться к другому прикосновению, прежде чем может быть запущен Пинч в гестре. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

[Сигнатура и параметры gesture_pinch_angle_towards](../API/Game_Input.md#gesture_pinch_angle_towards)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_towards.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_towards.htm)

<a id="p-5a4273ddcbe0"></a>

## gesture_pinch_distance

Эта функция используется для определения расстояния, в пределах которого вы должны прикоснуться к экрану/сцепить его и двигаться двумя пальцами перед тем, как вы запустите Pinch Gesture. Расстояние измеряется дюймами и имеет значение по умолчанию 0,1.

[Сигнатура и параметры gesture_pinch_distance](../API/Game_Input.md#gesture_pinch_distance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_distance.htm)

<a id="p-7ef12b9d284c"></a>

## gesture_rotate_angle

Эта функция используется для определения угла, который должен превышать пару прикосновений, чтобы вызвать поворот старта. Этот угол измеряется в градусах и имеет значение по умолчанию 5о.

[Сигнатура и параметры gesture_rotate_angle](../API/Game_Input.md#gesture_rotate_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_angle.htm)

<a id="p-d708e37e4a04"></a>

## gesture_rotate_time

Эта функция используется для определения времени, в течение которого пара прикосновений должна вращаться в последовательном направлении для запуска поворачивания стартовой гестры. Время измеряется в секундах и имеет значение по умолчанию 0,16s.

[Сигнатура и параметры gesture_rotate_time](../API/Game_Input.md#gesture_rotate_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_time.htm)

<a id="p-1d0e31473a41"></a>

## gesture_tap_count

Эта функция используется для определения того, включен ли кран или отключен. При установке на true кран включён, а при установке на false он отключен, хотя вы можете проверить, какое состояние он имеет при использовании функции gesture_get_tap_count().

[Сигнатура и параметры gesture_tap_count](../API/Game_Input.md#gesture_tap_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_tap_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_tap_count.htm)

<a id="p-aef5560796f9"></a>

## Keyboard Input

При работе с клавиатурой в GameMaker году у вас есть множество функций, которые могут быть использованы для распознавания различных клавиатур, таких как нажатые или выпущенные. Есть также некоторые, которые хранят все клавиатуры как строки или которые могут сказать вам, что был последний нажатый ключ, а также другие, которые позволяют вам полностью очистить клавиатуру.

Разделы страницы — Function Reference, General, Simulating Keypresses, Keyboard State &amp; Input.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| vk_nokey | — | ключ, представляющий, что ключ не нажимается |
| vk_anykey | — | ключ, представляющий, что любой ключ нажат |
| vk_left | — | Код ключа левой стрелки |
| vk_right | — | ключ для правого стрелки |
| vk_up | — | Код ключа для стрелки вверх |
| vk_down | — | Код ключа для нижнего стрелки |
| vk_enter | — | ввести ключ |
| vk_escape | — | ключ |
| vk_space | — | ключ |
| vk_shift | — | либо ключи от смены |
| vk_control | — | либо один из контрольных ключей |
| vk_alt | — | Ключ альт |
| vk_backspace | — | ключ заднего пространства |
| vk_tab | — | вкладка ключ |
| vk_home | — | ключ |
| vk_end | — | ключ |
| vk_delete | — | удалить ключ |
| vk_insert | — | вставить ключ |
| vk_pageup | — | ключ к странице |
| vk_pagedown | — | ключ вниз |
| vk_pause | — | Ключи о паузе/затормозке |
| vk_printscreen | — | распечатка/образец sysrq |
| vk_f1 ... vk_f12 | — | Ключи функции F1-F12 |
| vk_numpad0 ... vk_numpad9 | — | число клавиш на цифровой клавиатуре |
| vk_multiply | — | умножать ключ на числовую папку клавиш |
| vk_divide | — | Разделить ключ на числовую клавишу |
| vk_add | — | добавить ключ на цифровой клавиатуре |
| vk_subtract | — | Вычитать ключ на цифровой клавиатуре |
| vk_decimal | — | :m - хронометрические ключи на цифровой клавиатуре |
| vk_lshift | — | Ключ левой смены |
| vk_lcontrol | — | левый ключ управления |
| vk_lalt | — | левый ключ |
| vk_rshift | — | ключ справа |
| vk_rcontrol | — | правый контрольный ключ |
| vk_ralt | — | правый алт ключ |

Каждый входящий символ из ключа (или нескольких ключей) определяется его кодом UTF-8, который является цифровым значением.

Вышеприведенные данные проверяют ключ "А", и если он нажимается, то он устанавливает горизонтальную скорость объекта до -5.

Но что, если ты хочешь использовать стрелы?

НЕ рекомендуется использовать vk_printscreen, поскольку он часто связан с функцией Snip в Windows 11. События не будут генерироваться для ключевых пресс.

ПРИМЕЧАНИЕ Эти функции не будут работать при использовании экранной виртуальной клавиатуры.

ПРИМЕЧАНИЕ При использовании Виртуальной клавиатуры только переменная keyboard_string будет обновляться с помощью клавиатуры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/Keyboard_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/Keyboard_Input.htm)

<a id="p-382c7b1f93bd"></a>

## io_clear

Эта функция очистит текущий клавиатуру и мыши. Обратите внимание, что то, что происходит на следующем этапе после вызова этой функции, будет зависеть от того, что проверяется и платформа, на которой она проверяется.

[Сигнатура и параметры io_clear](../API/Game_Input.md#io_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/io_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/io_clear.htm)

<a id="p-5a4c900a0d58"></a>

## keyboard_check

С помощью функции можно проверить, удерживается ли ключ или нет.

[Сигнатура и параметры keyboard_check](../API/Game_Input.md#keyboard_check)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check.htm)

<a id="p-12d8a9cbf59a"></a>

## keyboard_check_direct

Эта функция возвращает true, если ключ с конкретным кодом нажат, или false, если это не так, путем непосредственной проверки оборудования.

[Сигнатура и параметры keyboard_check_direct](../API/Game_Input.md#keyboard_check_direct)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_direct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_direct.htm)

<a id="p-74e797cd3ea1"></a>

## keyboard_check_pressed

С помощью функции можно проверить, был ли нажат ключ или нет.

[Сигнатура и параметры keyboard_check_pressed](../API/Game_Input.md#keyboard_check_pressed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_pressed.htm)

<a id="p-20ccb38e5a61"></a>

## keyboard_check_released

С помощью функции можно проверить, был ли ключ выпущен или нет.

[Сигнатура и параметры keyboard_check_released](../API/Game_Input.md#keyboard_check_released)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_released.htm)

<a id="p-b730d58f90d7"></a>

## keyboard_clear

С помощью функции можно очистить текущее состояние клавиатуры, что по сути означает, что если ключ удерживается, то он больше не будет распознаваться до тех пор, пока он не будет выпущен снова (что не приведет к запуску события Keyboard Key Sreamd ни в этом случае) и нажмите снова. Функция будет принимать значение ключа, как оно возвращено функцией ord() (только заглавные буквы из A-Z или числа от 0-9), или любой из констант vk_*, перечисленных на главной странице ввода клавиатуры.

[Сигнатура и параметры keyboard_clear](../API/Game_Input.md#keyboard_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_clear.htm)

<a id="p-0a63ba67a6f5"></a>

## keyboard_get_map

Иногда вы можете получить код ASCII для картированного ключа (чтобы посмотреть, уже ли он на карте, например), который является тем, что эта функция возвращает.

[Сигнатура и параметры keyboard_get_map](../API/Game_Input.md#keyboard_get_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_map.htm)

<a id="p-ba694e2f79de"></a>

## keyboard_get_numlock

Вы можете использовать эту функцию, чтобы найти статус замка с номером ключа, на который возвращается true, а на выключенный - false.

[Сигнатура и параметры keyboard_get_numlock](../API/Game_Input.md#keyboard_get_numlock)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_numlock.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_numlock.htm)

<a id="p-bd76964c53b2"></a>

## keyboard_key

С этой переменной вы можете получить код ключа, который сейчас нажимается, и он возвратит 0, если ключ не нажат, когда чек будет сделан.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key.htm)

<a id="p-c9d8ad626d5b"></a>

## keyboard_key_press

С помощью функции можно имитировать прессу любого ключа на клавиатуре. При использовании ключ будет помечен как нажатый до тех пор, пока не будет названа соответствующая функция выпуска (см. keyboard_key_release()).

[Сигнатура и параметры keyboard_key_press](../API/Game_Input.md#keyboard_key_press)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_press.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_press.htm)

<a id="p-f8ae2a361ca4"></a>

## keyboard_key_release

С помощью функции можно смоделировать высвобождение любого ключа на клавиатуре. Функция будет принимать значение ключа, которое будет возвращено функцией ord() (только заглавные буквы из A-Z или числа из 0-9), или любой из констант vk_*, перечисленных на главной странице ввода клавиатуры.

[Сигнатура и параметры keyboard_key_release](../API/Game_Input.md#keyboard_key_release)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_release.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_release.htm)

<a id="p-f44fd9057d7e"></a>

## keyboard_lastchar

Эта переменная сохраняет строки последнего нажатого ключа. Эта переменная не только читатель, и вы можете изменить её, например, чтобы установить ее на " (пустой строки), если вы уже с ней справились.

На Xbox GDK эта переменная не будет содержать никаких входных данных. Смотрите статью "Справка для дополнительной информации".

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_lastchar.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_lastchar.htm)

<a id="p-96f3049ab313"></a>

## keyboard_lastkey

Эта переменная относится к значению, что keyboard_key был в предыдущей раме, возвращая код ключа этого ключа (все стандартные константы ключей возвращены).

Эта переменная не только читатель, и вы можете изменить её, например, чтобы установить ее на vk_nokey, если вы уже с ней справились.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_lastkey.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_lastkey.htm)

<a id="p-7764f6a2f337"></a>

## keyboard_set_map

Эта функция отображает ключ к другой, используя значение кода, так что любой вход из любого ключа будет интерпретироваться как один и тот же.

[Сигнатура и параметры keyboard_set_map](../API/Game_Input.md#keyboard_set_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_map.htm)

<a id="p-9dd9009377c7"></a>

## keyboard_set_numlock

Вы можете использовать эту функцию для включения или выключения числа клавиш (включено до true и выключено false).

[Сигнатура и параметры keyboard_set_numlock](../API/Game_Input.md#keyboard_set_numlock)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_numlock.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_numlock.htm)

<a id="p-a59d60e7139e"></a>

## keyboard_string

Эта переменная содержит строку, содержащую последние (больше) 1024 символа, набранные на клавиатуре. Эта строка будет содержать только напечатанные символы, но она будет правильно реагировать на нажатие задний ключ, стирая последний символ.

ПРИМЕЧАНИЕ При использовании экранной Виртуальной клавиши только эта переменная будет обновляться с помощью клавиатуры.

ПРИМЕЧАНИЕ на Xbox GDK, эта переменная будет функционировать только при использовании виртуальной клавиатуры. Смотрите эту статью Wiki для дополнительной информации.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_string.htm)

<a id="p-1e8e85531f95"></a>

## keyboard_unset_map

С его функцией вы можете очистить все перепланированные ключи, чтобы они вернулись в состояние по умолчанию, т.е. все ключи для себя.

[Сигнатура и параметры keyboard_unset_map](../API/Game_Input.md#keyboard_unset_map)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_unset_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_unset_map.htm)

<a id="p-204f0f8b863d"></a>

## Mouse Input

Ввод мыши принимается на всех платформах (на мобильных устройствах он принимается как односенсорный прикосновение - если вам нужно использовать многоприкосновенные функции, вы должны использовать функции, присущие устройству) и имеет несколько констант, которые используются для указания нажатых кнопок. Эти константы показаны в следующей таблице:

Разделы страницы — Mouse Coordinates.

Для стандартных органов управления кнопками мыши существуют следующие функции:

Существует также набор оконных функций, связанных с использованием мыши на рабочих столах:

Вы можете получить координаты мыши в комнате с помощью mouse_x и mouse_y.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/Mouse_Input.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/Mouse_Input.htm)

<a id="p-bf6a9081a5b0"></a>

## mouse_button

Эта переменная возвращает кнопку мыши, которая в настоящее время нажимается (в настоящее время, как и эта ступень), и может вернуть любую из специальных постоянных мышей, кроме mb_any.

Этот код двигает текущий экземпляр объекта слева, если левая кнопка мыши опущена.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_button.htm)

<a id="p-26889d117da5"></a>

## mouse_check_button

Эта функция возвращается true, если проверяемая кнопка мыши удерживается или false, если это не так.

[Сигнатура и параметры mouse_check_button](../API/Game_Input.md#mouse_check_button)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button.htm)

<a id="p-3cd5bdac5f65"></a>

## mouse_check_button_pressed

Эта функция возвращается true, если проверяемая кнопка мыши нажата или false, если нет.

[Сигнатура и параметры mouse_check_button_pressed](../API/Game_Input.md#mouse_check_button_pressed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_pressed.htm)

<a id="p-29d07f2617ee"></a>

## mouse_check_button_released

Эта функция будет возвращена true, если проверяемая кнопка мыши была выпущена или false, если нет.

[Сигнатура и параметры mouse_check_button_released](../API/Game_Input.md#mouse_check_button_released)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_released.htm)

<a id="p-e07f83526015"></a>

## mouse_clear

Эта функция очищает текущее состояние данной кнопки мыши. Это означает, что проверки удерживаемой кнопки не вернут true до тех пор, пока игрок не выпустит кнопку и не нажмёт ее снова.

[Сигнатура и параметры mouse_clear](../API/Game_Input.md#mouse_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_clear.htm)

<a id="p-42c9e614a914"></a>

## mouse_lastbutton

Эта переменная возвращает последнюю кнопку мыши, которая была нажата и может вернуть любую из специальных постоянных мышей, кроме mb_any (вы также можете установить эту переменную в одну из констант).

Этот код двигает текущий экземпляр объекта слева, если последней нажатой кнопкой была левая кнопка мыши.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_lastbutton.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_lastbutton.htm)

<a id="p-cc9b3be0d349"></a>

## mouse_wheel_down

Эта функция возвращает true, если колесо мыши скручивается вниз и false в остальном.

[Сигнатура и параметры mouse_wheel_down](../API/Game_Input.md#mouse_wheel_down)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_down.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_down.htm)

<a id="p-8dbc347abbf1"></a>

## mouse_wheel_up

Эта функция возвращает true, если колесо мыши прокручивается вверх и false в остальном.

[Сигнатура и параметры mouse_wheel_up](../API/Game_Input.md#mouse_wheel_up)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_up.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_up.htm)

<a id="p-c869daac4c64"></a>

## mouse_x

Эта переменная считывает текущее положение оси x мыши в комнате.

Для объектов, размещенных на слое UI, он не будет находиться в комнатном пространстве и вместо этого будет находиться на слое GUI или порту просмотра в зависимости от настройки UI слоя "Game View".

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_x.htm)

<a id="p-7ae9c079e3a0"></a>

## mouse_y

Эта переменная считывает положение оси y в мыше в комнате.

Для объектов, размещенных на слое UI, он не будет находиться в комнатном пространстве и вместо этого будет находиться на слое GUI или порту просмотра в зависимости от настройки UI слоя "Game View".

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_y.htm)

<a id="p-45edbda321f7"></a>

## Virtual Keys And Virtual Keyboards

При разработке игр для устройств для сенсорного экрана часто важно получить ввод клавиатуры от пользователя. При использовании GameMaker это можно сделать одним из двух способов:

Разделы страницы — Virtual Keys, Virtual Keyboard.

То, что вы используете, будет очень сильно зависеть от игры и того, что вам нужно, но в целом вы используете виртуальные ключи, когда вы хотите иметь на экране кнопки для контроля игрока или меню, в то время как вы используете виртуальную клавиатуру, когда вам нужен вход игрока, например, получить имя или установить значение.

Чтобы ваши игры могли правильно работать с мобильными устройствами с экраном, вам, возможно, нужно будет выделить участки экрана, чтобы они отвечали на определенные вещи, когда они касаются пользователя.

Следует отметить, что эти "виртуальные ключи" отображаются по координатам GUI, а не по месту расположения комнаты, и поэтому значения x/y являются абсолютными, исходя из размера GUI.

ПРИМЕЧАНИЕ Эти функции не будут работать на Windows, Ubuntu (Linux) или MacOS, целевых платформах с помощью прикосновений, хотя они получат щелчки мыши как "туш".

ПРИМЕЧАНИЕ Эти функции поддерживаются в целевых показателях HTML5 и GX.games.

ВИНОРТЕНТ Используя виртуальные ключи с помощью трехпалубного жеста скриншота, может вызвать проблемы с получением прикосновений на некоторых устройствах Android. Фиксация установлена, которая не позволяет сразу же раздавать все прикосновения, но только когда обнаружено новое прикосновение.

ПРИМЕЧАНИЕ Эти функции действительны только для Xbox (GDK), Android (включая AndroidTV) и iOS (включая tvOS). На Windows они могут использоваться для обеспечения или отключения использования IME.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/Virtual_Keys_And_Keyboards.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/Virtual_Keys_And_Keyboards.htm)

<a id="p-c89692d1fa39"></a>

## keyboard_virtual_height

Эта функция возвращает текущую высоту в пикселях виртуальной клавиатуры, основываясь на размере дисплея.

[Сигнатура и параметры keyboard_virtual_height](../API/Game_Input.md#keyboard_virtual_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_height.htm)

<a id="p-0890e6bb7fde"></a>

## keyboard_virtual_hide

Функция служит для скрытия виртуальной клавиатуры на устройстве, осуществляющем игру.

[Сигнатура и параметры keyboard_virtual_hide](../API/Game_Input.md#keyboard_virtual_hide)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_hide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_hide.htm)

<a id="p-d962942b2c61"></a>

## keyboard_virtual_set_position

При включении Windows IME (см. keyboard_virtual_show) эта функция используется для определения положения входного окна IME. Это положение находится в окне игры, вы можете использовать application_get_position для определения местоположения поверхности приложения в окне на случай, если поверхность приложения не на 0, 0.

[Сигнатура и параметры keyboard_virtual_set_position](../API/Game_Input.md#keyboard_virtual_set_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_set_position.htm)

<a id="p-1825e0e50854"></a>

## keyboard_virtual_show

Функция служит для показа виртуальной клавиатуры на устройстве, осуществляющем игру. Информацию о поддержке платформы см. в виртуальном клавиатуре.

[Сигнатура и параметры keyboard_virtual_show](../API/Game_Input.md#keyboard_virtual_show)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_show.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_show.htm)

<a id="p-070de8e703f5"></a>

## keyboard_virtual_status

Эта функция получает статус виртуальной клавиатуры на устройстве, осуществляющем игру. Функция возвращает true, если виртуальная клавиатура OS видима/показана или false, если она скрыта/скрыта.

[Сигнатура и параметры keyboard_virtual_status](../API/Game_Input.md#keyboard_virtual_status)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_status.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_status.htm)

<a id="p-fa1603781d8e"></a>

## virtual_key_add

Эта функция добавляет виртуальный ключ, который покрывает часть экрана, картируя "тушки" этой области к клавише.

[Сигнатура и параметры virtual_key_add](../API/Game_Input.md#virtual_key_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_add.htm)

<a id="p-0ae95d5e54a6"></a>

## virtual_key_delete

Эта функция удаляет ранее добавленный виртуальный ключ.

[Сигнатура и параметры virtual_key_delete](../API/Game_Input.md#virtual_key_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_delete.htm)

<a id="p-2d63ebc6f76f"></a>

## virtual_key_hide

Эта функция скрывает цветный прямоугольник, который нарисован для отображения данного виртуального ключа на экране.

[Сигнатура и параметры virtual_key_hide](../API/Game_Input.md#virtual_key_hide)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_hide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_hide.htm)

<a id="p-55e6b749cd9c"></a>

## virtual_key_show

Эта функция рисует цветный прямоугольник, чтобы представить указанный виртуальный ключ на экране.

[Сигнатура и параметры virtual_key_show](../API/Game_Input.md#virtual_key_show)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_show.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_show.htm)
