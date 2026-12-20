# Game Input

[Алфавитный указатель](../Функции.md)

## device_get_tilt_x

`device_get_tilt_x()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение от -1 до 1 в зависимости от угла "углы" устройства.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a value between -1 and 1 depending upon the angle of "tilt" of the device. The actual correlation between degrees of tilt and the value returned depends on the device and OS that it uses, but generally a value of 1 or -1 is the same as +/-90°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-06d01da6fb13) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_x.htm)

## device_get_tilt_y

`device_get_tilt_y()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение от -1 до 1 в зависимости от угла "углы" устройства.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a value between -1 and 1 depending upon the angle of "tilt" of the device. The actual correlation between degrees of tilt and the value returned depends on the device and OS that it uses, but generally a value of 1 or -1 is the same as +/-90°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-af9335d49a80) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_y.htm)

## device_get_tilt_z

`device_get_tilt_z()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение от -1 до 1 в зависимости от угла "углы" устройства.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a value between -1 and 1 depending upon the angle of "tilt" of the device. The actual correlation between degrees of tilt and the value returned depends on the device and OS that it uses, but generally a value of 1 or -1 is the same as +/-90°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-9196edc428f9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_z.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_get_tilt_z.htm)

## device_is_keypad_open

`device_is_keypad_open()` → `Bool`

**Статус** — Pure=`true`.

Проверяет устройство для клавиатуры и, если оно доступно, возвращает true, в противном случае возвращает false. Обратите внимание, что эта функция предназначена главным образом для использования с устройствами Android.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This does a check of the device for a keypad and if one is available it returns true, otherwise it returns false. Please note that this function is mainly for use with Android devices

</details>

**Особенности применения**

- Для тех пользователей, у которых есть Sony Xperia Play, есть нажатие кнопки/ключевой карты в пределах GameMaker, так что вы можете использовать константы клавиатуры vk_up, vk_down, vk_left, vk_right для ключей джойстика, а Triangle - оrd("T"), Square is ord(S), Circle vk_alt + vk_backspace, в то время как задняя кнопка просто vk_backspace, Cross vk_space, Select vk_return и Start - vk_rshift, L Trigger is ord("L") и R Tigger ord (R).

[Карточка темы](../Темы/Game_Input.md#p-c4ec3a12a939) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_is_keypad_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_is_keypad_open.htm)

## device_mouse_check_button

`device_mouse_check_button(device, button)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true или false в зависимости от того, удерживается ли эта кнопка мыши на данном устройстве.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяемое устройство (от 0 до n), |
| `button` | `Constant.MouseButton` | Обязательный | Кнопка проверяемого устройства. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true or false depending on whether the given mouse button is being held down on the given device.

`device` — The device (from 0 - n) that is being checked

`button` — The button of the device that is being checked.

</details>

**Особенности применения**

- Использование этой функции с помощью трехпалубного жеста может вызвать проблемы с получением прикосновений на некоторых устройствах Android. Включено чин, который не позволяет сразу же раздавать все прикосновения, но только когда обнаружено новое прикосновение.
- Эта функция может использоваться для прикосновений экранов, и аргументация устройства может составлять от 0 до n, где n - максимальное число "пальц", которое может касаться экрана одновременно (максимальное число прикосновений, которое можно обнаружить, будет в значительной степени зависеть от используемого устройства и ОС, которое он работает, но большинство устройств должны обнаруживать по крайней мере до 4).

[Карточка темы](../Темы/Game_Input.md#p-188b91c41372) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button.htm)

## device_mouse_check_button_pressed

`device_mouse_check_button_pressed(device, button)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true или false в зависимости от того, было ли указанное вами устройство «прикоснуто» (сцеплено) или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |
| `button` | `Constant.MouseButton` | Обязательный | Кнопка проверяемого устройства. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true or false depending on whether the device that you specify has been "touched" (clicked) or not.

`device` — The device (from 0 - n) that is being checked.

`button` — The button of the device that is being checked.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ mb_right будет обнаружено только в том случае, если в ходе второго крана обнаруживается и удерживается прикосновение с двойным краном (это поведение может быть отключено с помощью функции device_mouse_dbclick_enable).
- Использование этой функции с помощью трехпалубного жеста может вызвать проблемы с получением прикосновений на некоторых устройствах Android. Включено чин, который не позволяет сразу же раздавать все прикосновения, но только когда обнаружено новое прикосновение.
- Аргумент устройства касается номера прикосновения, который может составлять от 0 до n, и максимальное число прикосновений, которое можно обнаружить, будет в значительной степени зависеть от используемого устройства и OS, которое он прогонит (большинство устройств будет поддерживать по крайней мере четыре одновременных прикосновения).
- Эта функция возвращает только true один раз фактическим нажимным действием, во время шага ключ изменяется с не нажатого на нажатие, и константы, перечисленные на этой странице, могут быть использованы для проверки кнопок мыши.

[Карточка темы](../Темы/Game_Input.md#p-2fd7703acbe0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_pressed.htm)

## device_mouse_check_button_released

`device_mouse_check_button_released(device, button)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true или false в зависимости от того, было ли выпущено устройство, указанное вами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |
| `button` | `Constant.MouseButton` | Обязательный | Кнопка проверяемого устройства. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true or false depending on whether the device touch that you specify has been released or not.

`device` — The device (from 0 - n) that is being checked.

`button` — The button of the device that is being checked.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ mb_right будет обнаружено только в том случае, если будет обнаружена и удерживается на втором кране до высвобождения (это поведение может быть отключено с помощью функции device_mouse_dbclick_enable).
- Использование этой функции с помощью трехпалубного жеста может вызвать проблемы с получением прикосновений на некоторых устройствах Android. Включено чин, который не позволяет сразу же раздавать все прикосновения, но только когда обнаружено новое прикосновение.
- Аргумент устройства касается номера прикосновения устройства, который может составлять от 0 до n, и отмечает, что максимальное число прикосновений, которые могут быть обнаружены, будет в значительной степени зависеть от используемого устройства и ОС, которое он работает (большинство устройств будет поддерживать по крайней мере четыре одновременных прикосновения).
- Эта функция возвращает только true один раз фактическим выходным действием, во время этапа ключ изменяется с нажатого на не нажатие, и константы, перечисленные на этой странице, могут быть использованы для проверки кнопок мыши.

[Карточка темы](../Темы/Game_Input.md#p-6fc798d574d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_check_button_released.htm)

## device_mouse_dbclick_enable

`device_mouse_dbclick_enable(bool)` → `Bool`

**Статус** — Pure=`false`.

Функция служит для установки устройства для обнаружения двойного крана mb_left (левая кнопка мыши) в качестве крана mb_right (правая кнопка мыши) или нет. По умолчанию эта функция установлена на true, что означает, что каждый раз, когда пользователь прослушивает экран устройства дважды быстро и последовательно, обратное значение является таким же, как если бы правая кнопка мыши была нажата на кнопку. Когда она включена, первый кран будет обнаружен как mb_left, а второй - как mb_right, так чтобы любой код, который вы используете, учитывал это.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bool` | `Bool` | Обязательный | Введите (настоящее) или выключите (ложное) обнаружение двойного щелчка. |

Подсказка имён компилятора — `device_mouse_dbclick_enable(enable)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the device to detect a double tap of the mb_left (left mouse button) as an mb_right (right mouse button) tap or not. By default this is set to true, meaning that every time the user taps the device screen twice quickly and consecutively, the return value is the same as if the right mouse button had been clicked. When this is on, the first tap will be detected as mb_left, and the second as mb_right, so make sure that any code you use takes this into account.

`bool` — Set double-click detection on (true) or off (false).

</details>

[Карточка темы](../Темы/Game_Input.md#p-c936a6df7e59) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_dbclick_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_dbclick_enable.htm)

## device_mouse_raw_x

`device_mouse_raw_x(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает первичное x положение прикосновения к устройству. Это означает, что оно возвращает фактическое определение положения x, которое прикасается, а не GameMaker, и как таковое будет игнорировать такие вещи, как положение обзора и масштабирование. Обратите внимание, что максимальное число прикосновений, которые могут быть обнаружены, будет в значительной степени зависеть от используемого устройства и OS, которое оно работает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the raw x position of a touch on the device. What this means is that it returns the actual device definition of the x position that is being touched, not the GameMaker one, and as such will ignore things like view position and scaling. Note that the maximum number of touches that can be detected will depend very much on the device being used and the OS it runs.

`device` — The device (from 0 - n) that is being checked.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция очень сильно зависит от устройства, и сначала вам следует экспериментировать с желательным модулем цели и устройством, чтобы увидеть, что именно возвращается.

[Карточка темы](../Темы/Game_Input.md#p-90433162f4e3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_x.htm)

## device_mouse_raw_y

`device_mouse_raw_y(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение прикосновения на устройстве в сыром y. Это означает, что она возвращает фактическое определение положения y, которое касается, а не GameMaker, и как таковое будет игнорировать такие вещи, как положение обзора и масштабирование. Обратите внимание, что максимальное число прикосновений устройства, которое может быть обнаружено, будет в значительной степени зависеть от используемого устройства и ОС, которое оно работает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns raw y position of the touch on a device. What this means is that it returns the actual device definition of the y position that is being touched, not the GameMaker one, and as such will ignore things like view position and scaling. Note that the maximum number of device touches that can be detected will depend very much on the device being used and the OS it runs.

`device` — The device (from 0 - n) that is being checked.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция очень сильно зависит от устройства, и сначала вам следует экспериментировать с желательным модулем цели и устройством, чтобы увидеть, что именно возвращается.

[Карточка темы](../Темы/Game_Input.md#p-55f0d20f5910) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_raw_y.htm)

## device_mouse_x

`device_mouse_x(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает x положение прикосновения к устройству. Если вы запускаете это на модулях HTML5 или ПК и Mac, то это значение постоянно обновляется, если устройство (обычно мышь) включено, но для мобильных устройств, это будет обновляться только при прикосновении экрана.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the x position of a touch on the device. If you are running this on a the HTML5 or PC and Mac modules then this value is updated constantly, as long as the device (usually a mouse) is plugged in, however for mobile devices, this will only be updated while the screen is being touched.

`device` — The device (from 0 - n) that is being checked.

</details>

[Карточка темы](../Темы/Game_Input.md#p-016e345735f2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x.htm)

## device_mouse_x_to_gui

`device_mouse_x_to_gui(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает x положение прикосновения к устройству по отношению к слою GUI. Если вы прогоняете это на модуле HTML5 или ПК и Mac, то это значение постоянно обновляется, если устройство (обычно мышь) включено, однако для мобильных устройств, оно будет обновляться только во время прикосновения экрана. Обратите внимание, что максимальное число прикосновений, которые можно обнаружить, будет в значительной степени зависеть от используемого устройства и OS, которое он работает. Также обратите внимание, что на HTML5 будет функционировать правильно только "устройство 0", а другие устройства могут давать неправильные значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the x position of the touch on the device in relation to the GUI layer. If you are running this on a the HTML5 or PC and Mac modules then this value is updated constantly, as long as the device (usually a mouse) is plugged in, however for mobile devices, this will only be updated while the screen is being touched. Note that the maximum number of touches that can be detected will depend very much on the device being used and the OS it runs. Also note that on HTML5 only "device 0" will function correctly and other devices may give wrong values.

`device` — The device (from 0 - n) that is being checked.

</details>

[Карточка темы](../Темы/Game_Input.md#p-68933815c4cc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x_to_gui.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_x_to_gui.htm)

## device_mouse_y

`device_mouse_y(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение y прикосновения к устройству. Если вы работаете с этим на модуле HTML5 или ПК и Mac, то это значение постоянно обновляется, если устройство (обычно мышь) включено, но для мобильных устройств, это будет обновляться только при прикосновении экрана. Обратите внимание, что максимальное число прикосновений, которые могут быть обнаружены, будет в значительной степени зависеть от используемого устройства и ОС, которое оно работает. Также обратите внимание, что на HTML5 будет функционировать правильно только "устройство 0", а другие устройства могут давать неправильные значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the y position of a touch on the device. If you are running this on a the HTML5 or PC and Mac modules then this value is updated constantly, as long as the device (usually a mouse) is plugged in, however for mobile devices, this will only be updated while the screen is being touched. Note that the maximum number of touches that can be detected will depend very much on the device being used and the OS it runs. Also note that on HTML5 only "device 0" will function correctly and other devices may give wrong values.

`device` — The device (from 0 - n) that is being checked.

</details>

[Карточка темы](../Темы/Game_Input.md#p-443bfcaa4e62) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y.htm)

## device_mouse_y_to_gui

`device_mouse_y_to_gui(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение y прикосновения к устройству по отношению к слою GUI.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Проверяется устройство (от 0 до n). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the y position of the touch on the device in relation to the GUI layer.

`device` — The device (from 0 - n) that is being checked.

</details>

[Карточка темы](../Темы/Game_Input.md#p-6b575f768534) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y_to_gui.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Device_Input/device_mouse_y_to_gui.htm)

## gamepad_axis_count

`gamepad_axis_count(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает количество "осей" управления проверяемым устройством.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |

Подсказка имён компилятора — `gamepad_axis_count(axis)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the number of "axis" controls on the device being checked. These controls are the analogue direction "thumbsticks" on most controllers.

`device` — Which gamepad device "slot" to check.

</details>

[Карточка темы](../Темы/Game_Input.md#p-adcaf086ee4c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_count.htm)

## gamepad_axis_value

`gamepad_axis_value(device, axisindex)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы получить значение различных осей из данного слота контроллера игры. Возвращенное значение будет от -1 до 1 для каждой из имеющихся горизонтальных и вертикальных осей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `axisindex` | `Constant.GamepadAxis` | Обязательный | Контрольный индекс оси. |

Подсказка имён компилятора — `gamepad_axis_value(device, axisIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to get the value of the different axes from a given gamepad slot. The returned value will be between -1 and 1 for each of the available horizontal and vertical axes.

`device` — Which gamepad device "slot" to check.

`axisindex` — The axis index to check.

</details>

**Особенности применения**

- Следует отметить, что возвратное значение нормализуется с учетом значения, установленного для осей мертвой зоны (используя функцию gamepad_set_axis_deadzone()), и поэтому оно всегда будет составлять от -1 до 0 и 0 до 1.

[Карточка темы](../Темы/Game_Input.md#p-a8b658cfb607) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_axis_value.htm)

## gamepad_button_check

`gamepad_button_check(device, button)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true или false в зависимости от того, обнаружена ли указанная кнопка контроллера игры как удерживаемая или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `button` | `Constant.GamepadButton` | Обязательный | Кнопка контроллера игры, которую нужно проверить. |

Подсказка имён компилятора — `gamepad_button_check(device, buttonIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true or false depending on whether the given gamepad button is detected as being held down or not.

`device` — Which gamepad device "slot" to check.

`button` — Which gamepad button constant to check for.

</details>

[Карточка темы](../Темы/Game_Input.md#p-c69fe466b206) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check.htm)

## gamepad_button_check_pressed

`gamepad_button_check_pressed(device, button)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true или false в зависимости от того, была ли обнаружена нажатая или нет кнопка контроллера игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `button` | `Constant.GamepadButton` | Обязательный | Кнопка контроллера игры, которую нужно проверить. |

Подсказка имён компилятора — `gamepad_button_check_pressed(device, buttonIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true or false depending on whether the given gamepad button is detected as having been pressed or not.

`device` — Which gamepad device "slot" to check.

`button` — Which gamepad button constant to check for.

</details>

**Особенности применения**

- Если вы проверяете аналоговую кнопку, то при проверке учитывается установка порогового значения и возвращается только true, когда входное значение превышает данный пороговый уровень (вы можете получить это первичное значение с помощью функции gamepad_button_value()).

[Карточка темы](../Темы/Game_Input.md#p-96f3cd86a123) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_pressed.htm)

## gamepad_button_check_released

`gamepad_button_check_released(device, button)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true или false в зависимости от того, установлена ли указанная кнопка контроллера игры как выпущенная или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `button` | `Constant.GamepadButton` | Обязательный | Кнопка контроллера игры, которую нужно проверить. |

Подсказка имён компилятора — `gamepad_button_check_released(device, buttonIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true or false depending on whether the given gamepad button is detected as having been released or not.

`device` — Which gamepad device "slot" to check.

`button` — Which gamepad button constant to check for.

</details>

[Карточка темы](../Темы/Game_Input.md#p-59eaba73cb96) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_check_released.htm)

## gamepad_button_count

`gamepad_button_count(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит общее число кнопок, доступных для контроллера игры, подключенного к данному устройству "Slot".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the total number of buttons available for the gamepad connected to the given device "slot".

`device` — Which gamepad device "slot" to check.

</details>

[Карточка темы](../Темы/Game_Input.md#p-8e9e245a7410) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_count.htm)

## gamepad_button_value

`gamepad_button_value(device, button)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущее значение аналоговой кнопки, от 0 до 1, где 0 не является давлением и 1 - полным давлением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `button` | `Constant.GamepadButton` | Обязательный | Кнопка контроллера игры, которую нужно проверить. |

Подсказка имён компилятора — `gamepad_button_value(device, buttonIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current value of an analogue button, from 0 to 1, where 0 is no pressure and 1 is full pressure.

`device` — Which gamepad device "slot" to check.

`button` — Which gamepad button constant to check for.

</details>

**Особенности применения**

- Следует отметить, что это позволит вернуть неосновное значение для кнопки и не учитывает установление порогового значения (более подробную информацию о пороговых значениях см. здесь).

[Карточка темы](../Темы/Game_Input.md#p-ec7120d69ede) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_button_value.htm)

## gamepad_enumerate

`gamepad_enumerate()` → `Undefined`

**Статус** — Pure=`true`.

В настоящее время эта функция функционирует только на Android, она перечислит контроллеры игр для обнаружения любых вновь добавленных контроллеров игр и удаления любых недавно удаленных, без необходимости получения разрешения BLUETOOTH_CONNECT.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Currently only functional on Android, this function will enumerate gamepads to detect any newly added gamepads and remove any recently removed ones without the need for BLUETOOTH_CONNECT permission.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция работает только на Андроиде.
- Он позволяет игре обнаруживать, когда контроллер подключается к устройству или отключается к нему в реальном времени.

[Карточка темы](../Темы/Game_Input.md#p-cc93b21062f7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_enumerate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_enumerate.htm)

## gamepad_get_axis_deadzone

`gamepad_get_axis_deadzone(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения значения "мертвой зоны" оси джойстика. Функция возвращает значение от 0 до 1, когда значение отражает пороговое значение, в котором ось джойстика считается равной 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the "dead zone" value of the joystick axis. The function will return a value between 0 to 1, where value reflects the threshold under which the joystick axis is considered to be at 0.

`device` — Which gamepad device "slot" to check.

</details>

[Карточка темы](../Темы/Game_Input.md#p-999ca67479fd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_axis_deadzone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_axis_deadzone.htm)

## gamepad_get_button_threshold

`gamepad_get_button_threshold(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для обнаружения нынешнего порогового значения аналоговых кнопок для данного устройства. По умолчанию порог для всех аналоговых кнопок составляет 0,5, а диапазон от 0 до 1. Порог определяет, в какой точке кнопка считается нажатой для игр, которые требуют, чтобы они действовали как цифровая кнопка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to detect the current threshold setting of the analogue buttons for a given device. The default threshold for all analogue buttons is 0.5, with the range being from 0 to 1. The threshold defines at what point the button is considered as being "pressed" for games that require them to act as a digital button.

`device` — Which gamepad device "slot" to check.

</details>

[Карточка темы](../Темы/Game_Input.md#p-465e44ebe01b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_button_threshold.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_button_threshold.htm)

## gamepad_get_description

`gamepad_get_description(device)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку с описанием данного контроллера игры. Эта строчка зависит от аппаратных средств, и обратное значение будет зависеть от контроллера игры, вставленного в устройство "Slot", которое проверяется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какая игра контроллер "лоток", чтобы получить название. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a string with the description of the given gamepad. This string is hardware dependent and the returned value will depend on the gamepad plugged into the device "slot" that is being checked.

`device` — Which gamepad "slot" to get the name of.

</details>

**Особенности применения**

- Это следует примеру игрового контроллера Movement And Control, где установлен набор контроллеров игры.

[Карточка темы](../Темы/Game_Input.md#p-677176466c59) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_description.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_description.htm)

## gamepad_get_device_count

`gamepad_get_device_count()` → `Real`

**Статус** — Pure=`true`.

Эта функция будет указывать вам одну из двух вещей: либо количество площадок для игр, подключенных к ним, или число доступных «лотков» для игровых площадок, которые будут подключены.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you one of two things; either the number of game pads connected, or the number of available "slots" for game pads to be connected to.

</details>

**Особенности применения**

- Фактическое значение возврата будет зависеть от платформы и внутренней конфигурации этой платформы, и как таковая эта функция может использоваться в сочетании с функцией gamepad_is_connected() для обеспечения точного числа подсоединенных колодок в любое время.

[Карточка темы](../Темы/Game_Input.md#p-69ac713466e3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_device_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_device_count.htm)

## gamepad_get_guid

`gamepad_get_guid(index)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно получить GUID для контроллера игры, подключенного к указанному индексу слота.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Какой индекс контроллера игры "Slot" для проверки |

Подсказка имён компилятора — `gamepad_get_guid(device)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the GUID for the gamepad connected to the given slot index.

`index` — Which gamepad "slot" index to check

</details>

**Особенности применения**

- Эта функция обычно используется в сочетании с gamepad_get_description() для создания части строки SDL, необходимой для воспроизведения контроллеров на Windows, Android и MacOS.

[Карточка темы](../Темы/Game_Input.md#p-bf27ff2ee7e9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_guid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_guid.htm)

## gamepad_get_mapping

`gamepad_get_mapping(index)` → `String`

**Статус** — Pure=`true`.

Функция служит для извлечения картографической строки для контроллера игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Какой индекс контроллера игры "лоток", чтобы получить карту. |

Подсказка имён компилятора — `gamepad_get_mapping(device)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the mapping string for the gamepad.

`index` — Which gamepad index "slot" to get the mapping from.

</details>

**Особенности применения**

- Более подробную информацию о форматировании возвращенной графы карты см. в функции gamepad_test_mapping.

[Карточка темы](../Темы/Game_Input.md#p-1008e8d5da5f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_mapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_mapping.htm)

## gamepad_get_option

`gamepad_get_option(device, option_name)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения данной опции. Наличная опционная строка будет зависеть от платформы, на которой осуществляется проект.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `option_name` | `String` | Обязательный | Название опции для получения значения от |

Подсказка имён компилятора — `gamepad_get_option(gamepad_id, option_key)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the given option value. The available option string will depend on the platform that the project is being run on.

`device` — Which gamepad device "slot" to check.

`option_name` — The name of the option to get the value from

</details>

[Карточка темы](../Темы/Game_Input.md#p-95cda4b95db1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_option.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_get_option.htm)

## gamepad_hat_count

`gamepad_hat_count(device)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает общее число шляп, имеющихся для контроллера игры, подсоединенного к данному устройству "Slot". Шляпы обычно относятся к кнопкам вверх/вниз/лево/право. Заметьте, что на Windows мишени шляпы доступны только на регуляторах прямого входа (так, из слота 4 вверх).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |

Подсказка имён компилятора — `gamepad_hat_count(axis)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the total number of hats available for the gamepad connected to the given device "slot". Hats generally refer to up/down/left/right buttons. Note that on the Windows target, hats are only available on DirectInput controllers (so, from slot 4 upwards).

`device` — Which gamepad device "slot" to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к цели Windows: шляпы доступны только на регуляторах прямого ввода (так, от 4-го слота вверх).

[Карточка темы](../Темы/Game_Input.md#p-d73a0827ac4e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_count.htm)

## gamepad_hat_value

`gamepad_hat_value(device, hatindex)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущее значение контроллера игры "hat".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `hatindex` | `Real` | Обязательный | Какая из игровых контроллерных шляп (или шляп) проверить. |

Подсказка имён компилятора — `gamepad_hat_value(device, axisIndex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current value of a gamepad "hat".

`device` — Which gamepad device "slot" to check.

`hatindex` — Which gamepad hat (or hats) to check for.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Возвращаются только значения, в которых установлено не более 2 битов (например, значение 7 никогда не будет возвращено, поскольку невозможно одновременно нажать (1), право (2) и вниз (4)).
- ПРИМЕЧАНИЕ Эта функция также возвращает битмаск для контроллеров игр, которые поддерживают аналоговый ввод для шляп.
- Следует отметить, что они могут быть объединены; например, значение шляпы 3 будет проверяться и правым (сумма 1 и 2).

[Карточка темы](../Темы/Game_Input.md#p-f563862d290b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_hat_value.htm)

## gamepad_is_connected

`gamepad_is_connected(device)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращаться независимо от того, связана ли играпа с данным "отклоком" (относительно верно) или нет (относительно ложности).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какого контроллера "Слот" нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return whether a gamepad is connected to the given "slot" (returns true) or not (returns false). Note that there may be a slight delay between the user connecting the gamepad and GameMaker detecting it as being connected (this is especially the case when dealing with Bluetooth connected controllers).

`device` — Which gamepad "slot" to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на некоторых платформах - особенно на консолях - эта функция может вернуться false сразу же после подключения/отбора контроллера игры. Вместо этого рекомендуется использовать событие системы Async для проверки того, когда она подсоединена.

[Карточка темы](../Темы/Game_Input.md#p-3e7c0e3b8d38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_connected.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_connected.htm)

## gamepad_is_supported

`gamepad_is_supported()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно узнать, поддерживает ли целевая платформа игровые площадки (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out whether the target platform supports game pads (returns true) or not (returns false).

</details>

[Карточка темы](../Темы/Game_Input.md#p-f5ec8db98aa6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_supported.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_is_supported.htm)

## gamepad_remove_mapping

`gamepad_remove_mapping(index)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для удаления текущего отображения устройства из данного индекса слота контроллера игры. После вызова индекс слота необходимо будет перепланировать с использованием функции gamepad_test_mapping(), если вы хотите иметь возможность использовать константы контроллеров игры для правильного обнаружения ввода данных (прямые вводимые данные всегда могут извлекаться с помощью функций gamepad_axis/butt/hat_count() и gamepad_axis/butt/hat_value() вместе).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | В каком индексе контроллеров игр "лоток" для удаления карты. |

Подсказка имён компилятора — `gamepad_remove_mapping(device)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to remove the current device mapping from the given gamepad slot index. Once called, the slot index will need to be remapped using the gamepad_test_mapping() function if you want to be able to be able to use the gamepad constants to detect input correctly (direct input can always be retrieved using the gamepad_axis/button/hat_count() and gamepad_axis/button/hat_value() functions together).

`index` — Which gamepad index "slot" to remove the mapping from.

</details>

[Карточка темы](../Темы/Game_Input.md#p-85fbfd1575cc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_remove_mapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_remove_mapping.htm)

## gamepad_set_axis_deadzone

`gamepad_set_axis_deadzone(device, deadzone)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки "мертвой зоны" оси джойстика. Вы определяете слот устройства, который будет установлен, и затем устанавливает значение 0-1, и если входное значение меньше указанного значения, ось джойстика считается на 0. Обратите внимание, что это глобальное положение, которое повлияет на все оси всех джойстиков, соединенных с указанным срезом устройства.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `deadzone` | `Real` | Обязательный | Значение мертвой зоны от 0 до 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the "dead zone" of the joystick axis. You specify the device slot to set, and then set a value from 0 to 1 and if the input amount is lower than the given value, the joystick axis is considered to be at 0. Note that this is a global setting that will affect all axes of all joysticks connected to the device slot specified.

`device` — Which gamepad device "slot" to check.

`deadzone` — The dead zone value from 0 to 1.

</details>

**Особенности применения**

- Использование этой функции не означает, что значение оси начинается с значения мертвой зоны, поскольку функция gamepad_axis_value() всегда возвращает нормальное значение между -1 и 0 или 0 и 1.
- Это следует примеру игрового контроллера Movement And Control, где установлен набор контроллеров игры.

[Карточка темы](../Темы/Game_Input.md#p-34313fd7455a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_axis_deadzone.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_axis_deadzone.htm)

## gamepad_set_button_threshold

`gamepad_set_button_threshold(device, threshold)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления нынешнего порогового значения аналоговых кнопок для данного устройства. По умолчанию порог для всех аналоговых кнопок составляет 0,5, причем диапазон составляет от 0 до 1. Порог определяется в точке, в которой кнопка считается «нажатой» для игр, которые требуют, чтобы они действовали в качестве цифровой кнопки. Обратите внимание, что эта функция повлияет на контроль, нажим и высвобожденные состояния аналоговых кнопок, но не повлияет на значение, возвращенное функцией gamepad_button_check(), которая всегда будет возвращать исходное значение для кнопки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `threshold` | `Real` | Обязательный | Новое пороговое значение (от 0 до 1, по умолчанию 0,5). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the current threshold setting of the analogue buttons for a given device. The default threshold for all analogue buttons is 0.5, with the range being from 0 to 1. The threshold defines at what point the button is considered as being "pressed" for games that require them to act as a digital button. Note that this function will affect the check, pressed and released states for analogue buttons, but will not affect the value returned by the function gamepad_button_check(), which will always return the raw value for the button.

`device` — Which gamepad device "slot" to check.

`threshold` — The new threshold value (from 0 - 1, default 0.5).

</details>

**Особенности применения**

- Эта функция повлияет на контроль, нажатие и выпущенное состояние для аналоговых кнопок, но не повлияет на значение, возвращенное функцией gamepad_button_value(), которая всегда возвращает первичное значение для кнопки.

[Карточка темы](../Темы/Game_Input.md#p-b49cb75bee25) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_button_threshold.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_button_threshold.htm)

## gamepad_set_color

`gamepad_set_color(device, color)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция может использоваться для установки цвета светодиодов на регуляторе PlayStation.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какой контроллер игры "разблокировать" для установки. |
| `color` | `Constant.Color` | Обязательный | Цвета, который можно использовать. |

Подсказка имён компилятора — `gamepad_set_color(index,color)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the color of the LEDs on a PlayStation controller.

`device` — Which gamepad device "slot" to set.

`color` — The color to use.

</details>

[Карточка темы](../Темы/Game_Input.md#p-fcc807d2bdd7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_colour.htm)

## gamepad_set_colour

`gamepad_set_colour(device, colour)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция может использоваться для установления цвета СИД в регуляторе PlayStation. Вы определяете слот устройства для установки, а затем даете цвет, который может быть любой из цветовых констант, значение цвета, созданное с использованием конкретных цветовых функций или значения HEX (как $FFFFFFF).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какой контроллер игры "разблокировать" для установки. |
| `colour` | `Constant.Color` | Обязательный | Цвета, который можно использовать. |

Подсказка имён компилятора — `gamepad_set_colour(index,colour)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the colour of the LEDs within a PlayStation controller. You specify the device slot to set, and then give a colour, which can be any of the colour constants, a colour value created using the specific colour functions or a HEX value(like $FFFFFFF).

`device` — Which gamepad device "slot" to set.

`colour` — The colour to use.

</details>

[Карточка темы](../Темы/Game_Input.md#p-fcc807d2bdd7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_colour.htm)

## gamepad_set_option

`gamepad_set_option(device, option_name, value)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки любого из имеющихся опций контроллеров игры. Свободная опция будет зависеть от платформы, на которой осуществляется проект.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какой контроллер игры "разблокировать" для установки. |
| `option_name` | `String` | Обязательный | Название опции для установки |
| `value` | `Any` | Обязательный | Значение для установки опции (может быть булевым, реальным, целым или строчным) |

Подсказка имён компилятора — `gamepad_set_option(gamepad_id, option_key, option_value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set any of the available gamepad options. The available option string will depend on the platform that the project is being run on.

`device` — Which gamepad device "slot" to set.

`option_name` — The name of the option to set

`value` — The value to set the option to (can be boolean, real, integer or string)

</details>

[Карточка темы](../Темы/Game_Input.md#p-9d735d1af8c9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_option.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_option.htm)

## gamepad_set_vibration

`gamepad_set_vibration(device, left_motor, right_motor)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить вибрацию двигателей контроллеров игры, с любым двигателем, использующим значение от 0 (без вибрации) до 1 (полная вибрация). Заметьте, что времени на эту функцию нет, так что вам нужно будет использовать переменную или сигнализацию для выключения вибрации (включённые двигатели до 0) после истечения определенного времени, иначе контроллер игры будет продолжать вибрировать бесконечно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `device` | `Real` | Обязательный | Какое устройство контроллера игры нужно проверить. |
| `left_motor` | `Real` | Обязательный | Количество вибраций левого двигателя от 0 до 1. |
| `right_motor` | `Real` | Обязательный | Количество вибрации с правого двигателя от 0 до 1. |

Подсказка имён компилятора — `gamepad_set_vibration(device, leftMotorSpeed, rightMotorSpeed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the vibration of the gamepad motors, with either motor using a value from 0 (no vibration) to 1 (full vibration). Note that there is no time limit on this function, so you will need to use a variable or an alarm to switch off the vibration (set motors to 0) after a given time has passed, otherwise the gamepad will continue to vibrate indefinitely.

`device` — Which gamepad device "slot" to check.

`left_motor` — The amount of vibration from the left motor from 0 to 1.

`right_motor` — The amount of vibration from the right motor from 0 to 1.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция в настоящее время доступна только для стандартных модулей Windows, PlayStation и Xbox.
- ВИНОРТЕНТ на Windows, функция будет работать только для XInput устройств (например, Xbox One контроллеров) и не будет работать с контроллерами, использующими DirectInput (например, с помощью DirectInput).
- ПРИМЕЧАНИЕ: Для этой функции имеется примечание. (Эта ссылка требует доступа к ней со стороны предприятия)

[Карточка темы](../Темы/Game_Input.md#p-2bbcc0fa456f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_vibration.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_set_vibration.htm)

## gamepad_test_mapping

`gamepad_test_mapping(index, value)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для построения карты контроллеров игр на тех мишенях, которые позволяют ей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Какой индекс контроллера игры будет установлен. |
| `value` | `String` | Обязательный | Карта, которую нужно использовать. |

Подсказка имён компилятора — `gamepad_test_mapping(device, mapping_string)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the gamepad mapping on those targets that permit it.

`index` — Which gamepad index "slot" to set.

`value` — The map string to use.

</details>

**Особенности применения**

- В каждой из этих областей следует включить следующие подробные сведения:
- Список позиций, разделенных на запятую, составлен в соответствии с конкретным форматом для каждой позиции:
- Здесь &lt;значение-обязательное&gt; (т.е. прямой вход контроллера игры) может быть одним из следующих элементов:

[Карточка темы](../Темы/Game_Input.md#p-acafe46a35ee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_test_mapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/GamePad_Input/gamepad_test_mapping.htm)

## gesture_double_tap_distance

`gesture_double_tap_distance(distance)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения расстояния, в пределах которого вы должны прикоснуться/сцепить экран снова после одного крана, чтобы вызвать двойную гестюру. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `distance` | `Real` | Обязательный | Расстояние (дюймов) для обнаружения двухслойных жестов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the distance within which you have to touch/click the screen again after a single tap in order to trigger a Double Tap Gesture. The distance is measured in inches and has a default value of 0.1.

`distance` — The distance (in inches) to set for double tap gesture event detection.

</details>

[Карточка темы](../Темы/Game_Input.md#p-b8bcfedc80e9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_distance.htm)

## gesture_double_tap_time

`gesture_double_tap_time(time)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения времени между двумя прикосновениями/ щелчками, чтобы вызвать событие с двойной гестрацией. Это время измеряется в секундах и имеет значение по умолчанию 0,16.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `time` | `Real` | Обязательный | Время (в секундах) для обнаружения двухслойных жестов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the time it takes between two touches/clicks to trigger a Double Tap Gesture event. The time is measured in seconds and has a default value of 0.16.

`time` — The time (in seconds) to set for double tap gesture event detection.

</details>

[Карточка темы](../Темы/Game_Input.md#p-39c37d2c91e8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_double_tap_time.htm)

## gesture_drag_distance

`gesture_drag_distance(distance)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения расстояния, которое требуется для сверкающего гестрового события, которое должно быть спровоцировано движением прикосновения или щелчка. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `distance` | `Real` | Обязательный | Расстояние (дюймов) для обнаружения драговых жестов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the distance it takes for a Dragging Gesture event to be triggered by the movement of a touch or click. The distance is measured in inches and has a default value of 0.1.

`distance` — The distance (in inches) to set for drag gesture event detection.

</details>

[Карточка темы](../Темы/Game_Input.md#p-272b26325363) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_distance.htm)

## gesture_drag_time

`gesture_drag_time(time)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения времени, которое требуется для запуска события Драг Гестры прикосновением или щелчком. Это время также повлияет на то, как активируется событие Тэп, когда прикосновение/сцепление и высвобождение до этого момента будут считаться Tap. Время измеряется в секундах и имеет значение по умолчанию 0,16.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `time` | `Real` | Обязательный | Время (в секундах) для обнаружения драговых жестов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the time it takes for a Drag Gesture event to be triggered by a touch or click. This time will also affect how the Tap Event is triggered as a touch/click and release before this time is up will be considered a Tap. The time is measured in seconds and has a default value of 0.16.

`time` — The time (in seconds) to set for drag gesture event detection.

</details>

[Карточка темы](../Темы/Game_Input.md#p-685c0f7fb723) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_drag_time.htm)

## gesture_flick_speed

`gesture_flick_speed(speed)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения скорости, требуемой для запуска события Флик Гестрельного при выходе прикосновения или щелчка. Скорость измеряется в дюймах в секунду и имеет значение по умолчанию 2,0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `speed` | `Real` | Обязательный | Скорость (дюймов в секунду) для определения скручивания жестов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the speed required for a Flick Gesture event to be triggered when a touch or click is released. The speed is measured in inches per second and has a default value of 2.0.

`speed` — The speed (in inches per second) to set for flick gesture event detection.

</details>

[Карточка темы](../Темы/Game_Input.md#p-7b291e9ce84f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_flick_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_flick_speed.htm)

## gesture_get_double_tap_distance

`gesture_get_double_tap_distance()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для получения расстояния, в пределах которого вы должны прикоснуться/сцепить экран снова после одного крана, чтобы вызвать двойную гестюру. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the distance within which you have to touch/click the screen again after a single tap in order to trigger a Double Tap Gesture. The distance is measured in inches and has a default value of 0.1.

</details>

[Карточка темы](../Темы/Game_Input.md#p-702790a340d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_distance.htm)

## gesture_get_double_tap_time

`gesture_get_double_tap_time()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для получения времени между двумя прикосновениями/ щелчками, чтобы вызвать событие с двойной гестрацией. Время измеряется в секундах и имеет значение по умолчанию 0,16.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the time it takes between two touches/clicks to trigger a Double Tap Gesture event. The time is measured in seconds and has a default value of 0.16.

</details>

[Карточка темы](../Темы/Game_Input.md#p-4d35fc095c46) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_double_tap_time.htm)

## gesture_get_drag_distance

`gesture_get_drag_distance()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для определения расстояния, которое требуется для приведения в действие сенсационного процесса, вызванного движением прикосновения или щелчка. Расстояние измеряется в дюймах и имеет значение по умолчанию 0,1.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the distance it takes for a Dragging Gesture event to be triggered by the movement of a touch or click. The distance is measured in inches and has a default value of 0.1.

</details>

[Карточка темы](../Темы/Game_Input.md#p-94fbd0d32699) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_distance.htm)

## gesture_get_drag_time

`gesture_get_drag_time()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для того, чтобы получить время, необходимое для начала процесса драга, которое должно быть спущено прикосновением или щелчком. Это время также повлияет на то, как активируется событие Tap, когда прикосновение/сцепление и высвобождение до этого момента будут считаться Tap. Время измеряется в секундах и имеет значение по умолчанию 0,16.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the time it takes for a Drag Start Gesture event to be triggered by a touch or click. This time will also affect how the Tap Event is triggered as a touch/click and release before this time is up will be considered a Tap. The time is measured in seconds and has a default value of 0.16.

</details>

[Карточка темы](../Темы/Game_Input.md#p-d93f3bc2006d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_drag_time.htm)

## gesture_get_flick_speed

`gesture_get_flick_speed()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для того, чтобы скорость, требуемая для запуска события Флик Гестр, была включена при нажатии или щелчке. Скорость измеряется в дюймах в секунду и имеет значение по умолчанию 2,0.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the speed required for a Flick Gesture event to be triggered when a touch or click is released. The speed is measured in inches per second and has a default value of 2.0.

</details>

[Карточка темы](../Темы/Game_Input.md#p-96562966121a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_flick_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_flick_speed.htm)

## gesture_get_pinch_angle_away

`gesture_get_pinch_angle_away()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для определения угла, в пределах которого прикосновение должно отходить от другого прикосновения, прежде чем может быть потенциально запущено вытяжное скопление. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the angle within which a touch must be moving away from another touch before a Pinch Out Gesture may potentially be started. The angle is measured in degrees and has a default value of 45°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-bb4c68040b7b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_away.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_away.htm)

## gesture_get_pinch_angle_towards

`gesture_get_pinch_angle_towards()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для определения угла, в котором прикосновение должно двигаться к другому прикосновению, прежде чем может быть запущен Пинч в гестре. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the angle within which a touch must be moving towards another touch before a Pinch In Gesture may potentially be started. The angle is measured in degrees and has a default value of 45°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-ddc53c2d909f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_towards.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_angle_towards.htm)

## gesture_get_pinch_distance

`gesture_get_pinch_distance()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для определения расстояния, в пределах которого вы должны прикоснуться к экрану/сцепить его и двигаться двумя пальцами перед тем, как вы запустите Pinch Gesture. Расстояние измеряется дюймами и имеет значение по умолчанию 0,1.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the distance within which you have to touch/click the screen and move with two fingers before you trigger a Pinch Gesture. The distance is measured in inches and has a default value of 0.1.

</details>

[Карточка темы](../Темы/Game_Input.md#p-b9c577b87c93) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_pinch_distance.htm)

## gesture_get_rotate_angle

`gesture_get_rotate_angle()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для получения угла, который должен превышать пару прикосновений, чтобы вызвать поворот старта гестры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the angle which a pair of touches must exceed in order to trigger a Rotate Start Gesture event.

</details>

[Карточка темы](../Темы/Game_Input.md#p-7c1460c8911f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_angle.htm)

## gesture_get_rotate_time

`gesture_get_rotate_time()` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для получения угла, который должен превышать пару прикосновений, чтобы вызвать поворот старта. Этот угол измеряется в градусах и имеет значение по умолчанию 5о.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the angle which a pair of touches must exceed in order to trigger a Rotate Start Gesture. The angle is measured in degrees and has a default value of 5°.

</details>

**Особенности применения**

- В данный момент для игры 60fps вы можете установить это максимум на одну секунду, иначе не будет обнаружено вращение.

[Карточка темы](../Темы/Game_Input.md#p-ee4382bef9e1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_rotate_time.htm)

## gesture_get_tap_count

`gesture_get_tap_count()` → `Bool`

**Статус** — Pure=`true`.

Эта функция используется для проверки того, включен ли или отключен кран. Вы можете включить или отключить кран подсчёт с помощью функции gesture_tap_count().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to check whether tap counting is enabled or disabled. You can enable or disable tap counting using the function gesture_tap_count().

</details>

[Карточка темы](../Темы/Game_Input.md#p-e5a035deddc4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_tap_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_get_tap_count.htm)

## gesture_pinch_angle_away

`gesture_pinch_angle_away(angle)` → `Real`

**Статус** — Pure=`false`.

Эта функция используется для определения угла, в пределах которого прикосновение должно отходить от другого прикосновения, прежде чем может быть потенциально запущено вытяжное скопление. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `angle` | `Undefined` | Обязательный | Угол. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the angle within which a touch must be moving away from another touch before a Pinch Out Gesture may potentially be started. The angle is measured in degrees and has a default value of 45°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-c58aa9ebedef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_away.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_away.htm)

## gesture_pinch_angle_towards

`gesture_pinch_angle_towards(angle)` → `Real`

**Статус** — Pure=`false`.

Эта функция используется для определения угла, в котором прикосновение должно двигаться к другому прикосновению, прежде чем может быть запущен Пинч в гестре. Этот угол измеряется в градусах и имеет значение по умолчанию 45°.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `angle` | `Undefined` | Обязательный | Угол. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the angle within which a touch must be moving towards another touch before a Pinch In Gesture may potentially be started. The angle is measured in degrees and has a default value of 45°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-874bb7a4a450) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_towards.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_angle_towards.htm)

## gesture_pinch_distance

`gesture_pinch_distance(distance)` → `Real`

**Статус** — Pure=`true`.

Эта функция используется для определения расстояния, в пределах которого вы должны прикоснуться к экрану/сцепить его и двигаться двумя пальцами перед тем, как вы запустите Pinch Gesture. Расстояние измеряется дюймами и имеет значение по умолчанию 0,1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `distance` | `Undefined` | Обязательный | Расстояние. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the distance within which you have to touch/click the screen and move with two fingers before you trigger a Pinch Gesture. The distance is measured in inches and has a default value of 0.1.

</details>

[Карточка темы](../Темы/Game_Input.md#p-5a4273ddcbe0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_distance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_pinch_distance.htm)

## gesture_rotate_angle

`gesture_rotate_angle(angle)` → `Real`

**Статус** — Pure=`false`.

Эта функция используется для определения угла, который должен превышать пару прикосновений, чтобы вызвать поворот старта. Этот угол измеряется в градусах и имеет значение по умолчанию 5о.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `angle` | `Undefined` | Обязательный | Угол. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the angle which a pair of touches must exceed in order to trigger a Rotate Start Gesture. The angle is measured in degrees and has a default value of 5°.

</details>

[Карточка темы](../Темы/Game_Input.md#p-7ef12b9d284c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_angle.htm)

## gesture_rotate_time

`gesture_rotate_time(time)` → `Real`

**Статус** — Pure=`false`.

Эта функция используется для определения времени, в течение которого пара прикосновений должна вращаться в последовательном направлении для запуска поворачивания стартовой гестры. Время измеряется в секундах и имеет значение по умолчанию 0,16s.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `time` | `Undefined` | Обязательный | Время, передаваемое операции. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the time within which a pair of touches must be rotating in a consistent direction for a Rotate Start Gesture to be triggered. The time is measured in seconds and has a default value of 0.16s.

</details>

**Особенности применения**

- В данный момент для игры 60fps вы можете установить это максимум на одну секунду, иначе не будет обнаружено вращение.

[Карточка темы](../Темы/Game_Input.md#p-d708e37e4a04) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_rotate_time.htm)

## gesture_tap_count

`gesture_tap_count(enable)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция используется для определения того, включен ли или отключен кран. При установке на true кабельный отсчет включен, а при установке на false он отключен, хотя вы можете проверить, в каком состоянии он находится при использовании функции gesture_get_tap_count(). Заметьте, что он включен по умолчанию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить (включить до true) или отключить (включить до false) подсчет кранов. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set whether tap counting is enabled or disabled. When set to true tap counting is enabled, and when set to false it is disabled, although you can check which state it is in using the function gesture_get_tap_count(). Note that this is enabled by default.

`enable` — Enable (set to true) or disable (set to false) tap counting.

</details>

[Карточка темы](../Темы/Game_Input.md#p-1d0e31473a41) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_tap_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Gesture_Input/gesture_tap_count.htm)

## io_clear

`io_clear()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция очистит текущий клавиатуру и состояние мыши.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will clear the current keyboard and mouse states.

</details>

**Особенности применения**

- Это очистит все клавиатуры и мыши.

[Карточка темы](../Темы/Game_Input.md#p-382c7b1f93bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/io_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/io_clear.htm)

## keyboard_check

`keyboard_check(key)` → `Bool`

**Статус** — Pure=`true`.

Проверяет, удерживается ли указанная клавиша в текущем шаге. Подходит для непрерывного движения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ, чтобы проверить состояние. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a key is held down or not. Unlike the keyboard_check_pressed() or keyboard_check_released() functions which are only triggered once when the key is pressed or released, this function is triggered every step that the key is held down for.

`key` — The key to check the down state of.

</details>

**Особенности применения**

- Функция будет принимать значение ключа, возвращаемое функцией ord (только заглавные буквы из A-Z или числа из 0-9), или любой из постоянных vk_*, перечисленных на главной странице ввода в клавиатуру.
- В отличие от функций keyboard_check_pressed или keyboard_check_released, которые приводятся в действие только один раз при нажатии или выпущении ключа, эта функция активируется каждый шаг, для которого ключ удерживается.

[Карточка темы](../Темы/Game_Input.md#p-5a4c900a0d58) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check.htm)

## keyboard_check_direct

`keyboard_check_direct(key)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если ключ с конкретным кодом нажат, или false, если это не так, путем непосредственной проверки оборудования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ, чтобы проверить состояние. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the key with the particular keycode is pressed, or false if it is not, by checking the hardware directly.

`key` — The key to check the down state of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция доступна только для стандартной цели Windows, и результат не зависит от того, какое приложение имеет фокус. На всех других платформах она ведет себя так же, как keyboard_check.
- Функция будет принимать значение ключа, возвращаемое функцией ord (только заглавные буквы из A-Z или числа из 0-9), или любой из постоянных vk_*, перечисленных на главной странице ввода в клавиатуру.

[Карточка темы](../Темы/Game_Input.md#p-12d8a9cbf59a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_direct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_direct.htm)

## keyboard_check_pressed

`keyboard_check_pressed(key)` → `Bool`

**Статус** — Pure=`true`.

Возвращает истину в шаге, в котором указанная клавиша перешла в нажатое состояние. Подходит для однократного действия, например открытия меню.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ для проверки сжатого состояния. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a key has been pressed or not. Unlike the keyboard_check() function, this function will only run once for every time the key is pressed down, so for it to trigger again, the key must be first released and then pressed again.

`key` — The key to check the pressed state of.

</details>

**Особенности применения**

- В отличие от функции keyboard_check, эта функция возвращает только true на ступеньке, ключ прижимается вниз, т.е. когда он переключается из неудержанного на предыдущем этапе, чтобы удержаться на нынешнем этапе.
- Функция будет принимать значение ключа, возвращаемое функцией ord (только заглавные буквы из A-Z или числа из 0-9), или любой из постоянных vk_*, перечисленных на главной странице ввода в клавиатуру.

[Карточка темы](../Темы/Game_Input.md#p-74e797cd3ea1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_pressed.htm)

## keyboard_check_released

`keyboard_check_released(key)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, был ли ключ выпущен или нет. В отличие от функции keyboard_check(), эта функция будет работать только один раз каждый раз, когда ключ отключается, так что для запуска снова, ключ должен быть нажат сначала и затем снова выпущен.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ для проверки отпускаемого состояния. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a key has been released or not. Unlike the keyboard_check() function, this function will only run once for every time the key is lifted, so for it to trigger again, the key must be first pressed and then released again.

`key` — The key to check the released state of.

</details>

**Особенности применения**

- В отличие от функции keyboard_check, эта функция возвращает true только после того, как ключ снимается, т.е. когда он переключается от удерживаемого на предыдущем этапе до более не удерживающегося на данном этапе.
- Функция будет принимать значение ключа, возвращаемое функцией ord (только заглавные буквы из A-Z или числа из 0-9), или любой из постоянных vk_*, перечисленных на главной странице ввода в клавиатуру.

[Карточка темы](../Темы/Game_Input.md#p-20ccb38e5a61) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_check_released.htm)

## keyboard_clear

`keyboard_clear(key)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить текущее состояние клавиатуры, что по сути означает, что если ключ удерживается, то он больше не будет распознаваться до тех пор, пока он не будет выпущен снова (что не приведет к началу события Keyboard Key Released в данном случае) и нажимается снова.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ к очистке. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear the current keyboard state, which essentially means that if the key is being held down, it will no longer be recognised until it is released again (which won't trigger the Keyboard Key Released event either on this occasion) and pressed again.

`key` — The key to clear.

</details>

[Карточка темы](../Темы/Game_Input.md#p-b730d58f90d7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_clear.htm)

## keyboard_get_map

`keyboard_get_map(key)` → `Real`

**Статус** — Pure=`true`.

Иногда вы можете получить код ASCII для картированного ключа (чтобы посмотреть, уже ли он на карте, например), который является тем, что эта функция возвращает.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Это ключ, который вы хотите получить от картографированного значения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sometimes you may wish to get the ASCII code for a mapped key (to see if it is already mapped, for example) which is what this function returns.

`key` — This is the key that you wish to get the mapped value from

</details>

**Особенности применения**

- Функция будет принимать значение ключа, возвращаемое функцией ord (только заглавные буквы из A-Z или числа из 0-9), или любой из постоянных vk_*, перечисленных на главной странице ввода в клавиатуру.

[Карточка темы](../Темы/Game_Input.md#p-0a63ba67a6f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_map.htm)

## keyboard_get_numlock

`keyboard_get_numlock()` → `Bool`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы найти статус замка с номером ключа, на который возвращается true, а на выключенный - false.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to find the status of the keypad number lock with true being returned for on, and false returned for off.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция имеется только в Windows exe, и она не будет функционировать на любом другом устройстве.

[Карточка темы](../Темы/Game_Input.md#p-ba694e2f79de) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_numlock.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_get_numlock.htm)

## keyboard_key_press

`keyboard_key_press(key)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно смоделировать прессу любого ключа на клавиатуре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ к имитации прессы. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can simulate the press of any key on the keyboard.

`key` — The key to simulate a press of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к Windows, это также вызовет заданную клавишу вне игры (например, когда другое окно находится в фокусе), если она будет неоднократно называться, например, в Step или в случае напоминания.
- Обратите внимание, что после вызова этой функции, если ключ физически нажат на клавиатуру, это пресс-событие не будет зарегистрировано снова до тех пор, пока ключ не будет физически выпущен (вызвав событие выхода и остановив эту функцию), или не будет названа соответствующая функция ключа выпуска, и ключ снова не будет нажат.

[Карточка темы](../Темы/Game_Input.md#p-c9d8ad626d5b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_press.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_press.htm)

## keyboard_key_release

`keyboard_key_release(key)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно смоделировать высвобождение любого ключа на клавиатуре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key` | `Constant.VirtualKey,Real` | Обязательный | Ключ для имитации выпуска. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can simulate the release of any key on the keyboard.

`key` — The key to simulate a release of.

</details>

[Карточка темы](../Темы/Game_Input.md#p-f8ae2a361ca4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_release.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_key_release.htm)

## keyboard_set_map

`keyboard_set_map(key1, key2)` → `Bool`

**Статус** — Pure=`false`.

Эта функция отображает ключ к другой, используя значение кода, так что любой вход из любого ключа будет интерпретироваться как один и тот же.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `key1` | `Constant.VirtualKey,Real` | Обязательный | Это ключ, который должен быть начертан для |
| `key2` | `Constant.VirtualKey,Real` | Обязательный | Это ключ, который должен быть начертан |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function maps a keyboard key to another one using the keycode value so that any input from either key will be interpreted as the same.

`key1` — This is the key that key2 is to be mapped to

`key2` — This is the key that is to be mapped

</details>

**Особенности применения**

- КЛОРИТАТ, к которому вы относитесь (ключ 1), больше не будет использоваться в качестве символа, когда вы используете эту функцию. Например, если вы нарисуете ключ вверх к "W", то вы больше не сможете обнаружить прессу ключа "W" как "W", он всегда будет рассматриваться как стрелка вверх.
- Иногда, когда играешь, ты можешь пожелать, чтобы один ключ был таким же, как другой.
- Функция получает значение ключа, возвращаемое функцией ord (только заглавные буквы из A-Z или числа из 0-9), или любой из постоянных vk_*, перечисленных на главной странице ввода в клавиатуру.

[Карточка темы](../Темы/Game_Input.md#p-7764f6a2f337) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_map.htm)

## keyboard_set_numlock

`keyboard_set_numlock(value)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для включения или выключения числа клавиш (включено до true и выключено false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `value` | `Bool` | Обязательный | Установить это на true для "в" и false для "включено" |

Подсказка имён компилятора — `keyboard_set_numlock(on)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to switch the keypad number-lock on or off (set to true for on, and false for off).

`value` — Set this to true for "on" and false for "off"

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функциональность имеется только в Windows целевые параметры, и она не будет функционировать на любом другом устройстве.

[Карточка темы](../Темы/Game_Input.md#p-9dd9009377c7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_numlock.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_set_numlock.htm)

## keyboard_unset_map

`keyboard_unset_map()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить все перепланированные ключи, чтобы они вернулись в состояние по умолчанию, т.е. все ключи для картирования сами.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear all re-mapped keys so that they return to their default state, i.e.: all keys to map to themselves.

</details>

[Карточка темы](../Темы/Game_Input.md#p-1e8e85531f95) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_unset_map.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Keyboard_Input/keyboard_unset_map.htm)

## keyboard_virtual_height

`keyboard_virtual_height()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую высоту в пикселях виртуальной клавиатуры, исходя из размера дисплея. Если клавиатура не видна, 0 будет возвращено.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current height in pixels of the virtual keyboard, based on the size of the display. If the keyboard is not visible, 0 will be returned.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительны только для целевых платформ Xbox (GDK), Android (включая AndroidTV) и iOS (включая tvOS).

[Карточка темы](../Темы/Game_Input.md#p-c89692d1fa39) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_height.htm)

## keyboard_virtual_hide

`keyboard_virtual_hide()` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для скрытия виртуальной клавиатуры на устройстве, осуществляющем игру. Назвав эту функцию, мы создадим системное асинхронное событие.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to hide the virtual keyboard on the device running the game. Calling this function will generate a System Asynchronous Event.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительны только для целевых платформ Windows, Xbox (GDK), Android (включая AndroidTV) и iOS (включая tvOS).
- В Windows эта функция отключает использование IME, которые затем могут быть вновь включены с вызовом keyboard_virtual_show.
- Для виртуального использования клавиатуры вызов этой функции приведет к системному асинхронному событию, в котором карта async_load DS будет заселена следующими парами ключей/значений:

[Карточка темы](../Темы/Game_Input.md#p-0890e6bb7fde) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_hide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_hide.htm)

## keyboard_virtual_set_position

`keyboard_virtual_set_position(x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция Windows может быть использована для определения местоположения виртуальной клавиатуры на устройстве, осуществляющем игру. Координаты, переданные в дисплее, находятся в координатах (использование application_get_position() для поиска местоположения игры в этом пространстве).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | x координаты запрашиваемой позиции. |
| `y` | `Real` | Обязательный | y координаты запрашиваемой позиции. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This Windows only function can be used to set the position of the virtual keyboard on the device running the game. The coordinates passed in are in display coordinates (use application_get_position() to find the game's position in this space).

`x` — x coordinate of the requested position.

`y` — y coordinate of the requested position.

</details>

**Особенности применения**

- Этот код позволяет виртуальную клавиатуру на Windows (для ввода IME) и определяет ее положение в позиции мыши на слое GUI.

[Карточка темы](../Темы/Game_Input.md#p-d962942b2c61) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_set_position.htm)

## keyboard_virtual_show

`keyboard_virtual_show(keyboard_type, return_key_type, autocapitalization_type, predictive_text_enabled)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для показа виртуальной клавиатуры на устройстве, осуществляющем игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `keyboard_type` | `Constant.VirtualKeyboardType` | Обязательный | Определяет набор ключей, имеющийся на виртуальной клавиатуре. |
| `return_key_type` | `Constant.VirtualKeyboardReturnType` | Обязательный | Определяет, что показано на ключе возврата/действия виртуальной клавиатуры. |
| `autocapitalization_type` | `Constant.VirtualKeyboardAutoCapitalizeType` | Обязательный | Определяет, как/если слова, набранные через виртуальную клавиатуру, будут автоматически капитализированы. |
| `predictive_text_enabled` | `Bool` | Обязательный | Установите на true/false, чтобы можно было/отключить прогнозируемый текстовый ввод. |

Подсказка имён компилятора — `keyboard_virtual_show(virtual_keyboard_type, virtual_return_key_type, auto_capitalization_type, predictive_text_enabled)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to show the virtual keyboard on the device running the game.

`keyboard_type` — Determines the keyset available on the virtual keyboard.

`return_key_type` — Determines what is shown on the return/action key of the virtual keyboard.

`autocapitalization_type` — Determines how/if the words typed via the virtual keyboard will be autocapitalized.

`predictive_text_enabled` — Set to true/false to enable/disable predictive text input.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительны только для целевых платформ Windows, Xbox (GDK), Android (включая AndroidTV) и iOS (включая tvOS).
- В Windows эта функция используется для использования IME после того, как они были отключены с keyboard_virtual_hide.
- Для виртуального использования клавиатуры нужно предусмотреть одну из следующих констант для каждого из первых трех аргументов:
- Последний аргумент заключается в том, чтобы позволить/отключить прогнозный текст, и это будет установлено на true, чтобы разрешить его, и false, но в противном случае, заметьте, что только потому, что это разрешено, не означает, что он будет использоваться, поскольку это будет зависеть от предпочтений пользователя к устройству.

[Карточка темы](../Темы/Game_Input.md#p-1825e0e50854) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_show.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_show.htm)

## keyboard_virtual_status

`keyboard_virtual_status()` → `Bool`

**Статус** — Pure=`true`.

Функция служит для получения статуса виртуальной клавиатуры на устройстве, осуществляющем игру. Функция будет возвращена true, если виртуальная клавиатура ОС видима/показана или false, если она скрыта/скрыта.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the status of the virtual keyboard on the device running the game. The function will return true if the OS virtual keyboard is visible/being shown or false if it is hidden/hiding.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительны только для целевых платформ Windows, Xbox (GDK), Android (включая AndroidTV) и iOS (включая tvOS).
- На Windows это возвращает, отключил ли бегун IME или нет (через функции keyboard_virtual_hide и keyboard_virtual_show).

[Карточка темы](../Темы/Game_Input.md#p-070de8e703f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_status.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/keyboard_virtual_status.htm)

## mouse_check_button

`mouse_check_button(numb)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращается true, если проверяемая кнопка мыши удерживается или false, если это не так.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `numb` | `Constant.MouseButton` | Обязательный | На какую кнопку мыши нужно проверить. |

Подсказка имён компилятора — `mouse_check_button(button)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the mouse button being checked is held down or false if it is not.

`numb` — Which mouse button constant to check for.

</details>

**Особенности применения**

- Вы подаете кнопку мыши для проверки с одной из следующих постоянных:

[Карточка темы](../Темы/Game_Input.md#p-26889d117da5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button.htm)

## mouse_check_button_pressed

`mouse_check_button_pressed(numb)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если кнопка мыши была нажата или false, если она не была нажата. Эта функция будет включена только один раз для любой кнопки мыши, когда она впервые нажат, и чтобы снова нажать кнопку нужно будет выпустить и нажать снова. Заметьте, что она будет считаться запущенной в течение всей ступени, и для всех случайных случаев, которые имеют любые события мыши или используют эту же функцию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `numb` | `Constant.MouseButton` | Обязательный | На какую кнопку мыши нужно проверить. |

Подсказка имён компилятора — `mouse_check_button_pressed(button)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the mouse button being checked has been pressed or false if it has not. This function will only be triggered once for any mouse button when it is first pressed and to trigger it again the button will need to have been released and pressed again. Note that it will be considered triggered for the duration of the step, and for all instances that have any mouse events or that use this same function.

`numb` — Which mouse button constant to check for.

</details>

**Особенности применения**

- Эта функция вернется только один раз для любой кнопки мыши, когда она будет впервые нажата, и для того, чтобы вернуть true снова, кнопка должна быть выпущена и нажата снова.
- Вы подаете кнопку мыши для проверки с одной из следующих постоянных:

[Карточка темы](../Темы/Game_Input.md#p-3cd5bdac5f65) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_pressed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_pressed.htm)

## mouse_check_button_released

`mouse_check_button_released(numb)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если кнопка мыши, которую проверяют, была выпущена или false, если нет. Эта функция будет включена только один раз для любой кнопки мыши, когда она будет выпущена, и чтобы снова запустить кнопку нужно будет нажать и выпустить снова.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `numb` | `Constant.MouseButton` | Обязательный | На какую кнопку мыши нужно проверить. |

Подсказка имён компилятора — `mouse_check_button_released(button)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the mouse button being checked has been released or false if it has not. This function will only be triggered once for any mouse button when it is released and to trigger it again the button will need to have been pressed and released again.

`numb` — Which mouse button constant to check for.

</details>

**Особенности применения**

- Эта функция вернется только один раз для любой кнопки мыши, когда она будет выпущена, и для того, чтобы вернуть true снова, кнопка должна быть нажата и выпущена снова.
- Вы подаете кнопку мыши для проверки с одной из следующих постоянных:

[Карточка темы](../Темы/Game_Input.md#p-29d07f2617ee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_released.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_check_button_released.htm)

## mouse_clear

`mouse_clear(button)` → `Bool`

**Статус** — Pure=`false`.

Эта функция очистит текущее состояние данной кнопки мыши. Это означает, что проверки удерживаемой кнопки не вернут true до тех пор, пока игрок не выпустит кнопку и не нажмёт ее снова (но состояние релиза все равно будет обнаружено, если чистая кнопка будет сделана, пока кнопка мыши удерживается).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `button` | `Constant.MouseButton` | Обязательный | На какую кнопку мыши нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will clear the current state of the given mouse button. This means that checks for it being held down will not return true until the player releases the button and presses it again (but the release state will still be detected if the clear is done while the mouse button is being held down).

`button` — Which mouse button constant to check for.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция только очищает состояние кнопки мыши. Выпуск будет все равно обнаружен, когда кнопка будет выпущена на мышь.
- Вы можете предоставить одну из констант кнопки мыши, перечисленных на странице ввода мыши.

[Карточка темы](../Темы/Game_Input.md#p-e07f83526015) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_clear.htm)

## mouse_wheel_down

`mouse_wheel_down()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если колесо мыши поворачивается вниз и false в остальном.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true if the mouse wheel is being rotated downwards and false otherwise.

</details>

**Особенности применения**

- Это двигает текущий объект в комнате, если колесо мыши прокручивается вниз.

[Карточка темы](../Темы/Game_Input.md#p-cc9b3be0d349) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_down.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_down.htm)

## mouse_wheel_up

`mouse_wheel_up()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если колесо мыши поворачивается вверх, и false в остальном.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true if the mouse wheel is being rotated upwards and false otherwise.

</details>

**Особенности применения**

- Это двигает текущий объект в комнате, если колесо мыши прокручивается вверх.

[Карточка темы](../Темы/Game_Input.md#p-8dbc347abbf1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_up.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Mouse_Input/mouse_wheel_up.htm)

## virtual_key_add

`virtual_key_add(x, y, w, h, keycode)` → `Real`

**Статус** — Pure=`false`.

Эта функция добавляет виртуальный ключ, который покрывает часть экрана, картируя "тушки" этой области к клавише.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты (левая сторона) виртуального ключа на экране |
| `y` | `Real` | Обязательный | Координаты y (верхняя сторона) виртуального ключа на экране |
| `w` | `Real` | Обязательный | Ширина виртуального ключа |
| `h` | `Real` | Обязательный | Высота виртуального ключа |
| `keycode` | `Real` | Обязательный | Какое событие с клавишами должно быть сработано, если оно касается этой области |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function adds a virtual key that covers a portion of the screen area, mapping "touches" of this area to a keyboard key.

`x` — The x coordinate (left side) of the virtual key on the screen

`y` — The y coordinate (top side) of the virtual key on the screen

`w` — The width of the virtual key

`h` — The height of the virtual key

`keycode` — Which keyboard key event should be triggered by touching this area

</details>

**Особенности применения**

- Эта функция позволяет вам наносить на карту "туш" зоны экрана к событиям с клавиатурой.
- Фактическое положение виртуального ключа основано на слое ГУИ, а не на месте помещения, и поэтому значения x/y используют координаты ГУИ.

[Карточка темы](../Темы/Game_Input.md#p-fa1603781d8e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_add.htm)

## virtual_key_delete

`virtual_key_delete(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет ранее добавленный виртуальный ключ.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Указатель виртуального ключа, который следует удалить. |

Подсказка имён компилятора — `virtual_key_delete(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function deletes a previously added virtual key.

`index` — The index of the virtual key to delete.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Любые виртуальные ключи автоматически удаляются из комнаты, когда комната меняется, поэтому эта функция необходима только тогда, когда вы хотите вручную удалить ключи до завершения самой комнаты.
- Если в вашей игре есть разные комнаты или объекты, чтобы контролировать меню, игровую игру и другие вещи, то вероятно, что в какой-то момент вам потребуется изменить расположение и ключевые карты ваших виртуальных ключей.

[Карточка темы](../Темы/Game_Input.md#p-0ae95d5e54a6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_delete.htm)

## virtual_key_hide

`virtual_key_hide(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция скрывает цветный прямоугольник, который нарисован для отображения данного виртуального ключа на экране.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Индекс виртуального ключа, который нужно спрятать. |

Подсказка имён компилятора — `virtual_key_hide(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function hides the coloured rectangle that's drawn to represent the given virtual key on the screen.

`index` — The index of the virtual key to hide.

</details>

**Особенности применения**

- Как только вы создадите виртуальный ключ для ваших устройств, вам, возможно, потребуется отключить и проверить, что он правильно расположен и работает, и для этого вы назовете функцию virtual_key_show.

[Карточка темы](../Темы/Game_Input.md#p-2d63ebc6f76f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_hide.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_hide.htm)

## virtual_key_show

`virtual_key_show(index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция рисует цветный прямоугольник, чтобы представить указанный виртуальный ключ на экране.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Индекс виртуального ключа для показа. |

Подсказка имён компилятора — `virtual_key_show(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws a coloured rectangle to represent the given virtual key on the screen.

`index` — The index of the virtual key to show.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ На рисунок будет влиять смешанный, цветный и альфа-вариант, определяемый соответствующими функциями чертежей.
- После создания виртуального ключа для ваших устройств, возможно, потребуется отключить и проверить правильное расположение и работу.

[Карточка темы](../Темы/Game_Input.md#p-55e6b749cd9c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_show.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Game_Input/Virtual_Keys_And_Keyboards/virtual_key_show.htm)
