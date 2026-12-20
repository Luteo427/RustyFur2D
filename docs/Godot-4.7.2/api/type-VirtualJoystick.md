# VirtualJoystick

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VirtualJoystick.xml)

Виртуальный джойстик для управления сенсорными экранами.

Настраиваемый экранный джойстик, разработанный для сенсорных устройств. Он позволяет пользователям вводить направления движения, перетаскивая виртуальный наконечник в пределах заданной круговой области.
Этот элемент управления может имитировать действия, направленные в нужное положение (см. `action_up`, `action_down`, `action_left` и `action_right`), которые запускаются при перемещении джойстика в соответствующих направлениях.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-371013c2a2c818"></a>

### `action_down`

Тип `StringName` · Запись `set_action_down` · Чтение `get_action_down` · По умолчанию `&"ui_down"`

Действие, которое срабатывает при перемещении джойстика вниз.

<a id="entry-5c20abb7d29241"></a>

### `action_left`

Тип `StringName` · Запись `set_action_left` · Чтение `get_action_left` · По умолчанию `&"ui_left"`

Действие, которое срабатывает при перемещении джойстика влево.

<a id="entry-42ed092ed6db3c"></a>

### `action_right`

Тип `StringName` · Запись `set_action_right` · Чтение `get_action_right` · По умолчанию `&"ui_right"`

Действие, которое срабатывает при перемещении джойстика вправо.

<a id="entry-12fbe8c8d7dda9"></a>

### `action_up`

Тип `StringName` · Запись `set_action_up` · Чтение `get_action_up` · По умолчанию `&"ui_up"`

Действие, которое срабатывает при перемещении джойстика вверх.

<a id="entry-1e90f6af89a527"></a>

### `clampzone_ratio`

Тип `float` · Запись `set_clampzone_ratio` · Чтение `get_clampzone_ratio` · По умолчанию `1.0`

Множитель, применяемый к радиусу джойстика, определяет зону зажима.
Эта зона ограничивает расстояние, на которое кончик джойстика может переместиться от своего центра, прежде чем он будет зафиксирован.
Значение `1.0` означает, что кончик может переместиться до края визуального размера джойстика.
В режиме `JOYSTICK_FOLLOWING` этот радиус также определяет, на какое расстояние может переместиться палец, прежде чем основание джойстика начнет следовать за касанием.

<a id="entry-8423ed73e1abf2"></a>

### `deadzone_ratio`

Тип `float` · Запись `set_deadzone_ratio` · Чтение `get_deadzone_ratio` · По умолчанию `0.0`

Соотношение размеров джойстика, определяющее мертвую зону джойстика. Кончик джойстика должен выйти за пределы этого соотношения, прежде чем он будет считаться активным.
Эта мертвая зона применяется перед запуском действий ввода и влияет на вектор ввода джойстика и все связанные сигналы.
Обратите внимание, что действия ввода также могут определять свои собственные мертвые зоны в InputMap. Если заданы оба параметра, сначала применяется мертвая зона джойстика, а затем мертвая зона действия.
По умолчанию это значение равно `0.0`, что означает, что джойстик не применяет свою собственную мертвую зону и полностью полагается на мертвые зоны действий InputMap.

<a id="entry-20ab71be4d0bc7"></a>

### `initial_offset_ratio`

Тип `Vector2` · Запись `set_initial_offset_ratio` · Чтение `get_initial_offset_ratio` · По умолчанию `Vector2(0.5, 0.5)`

Начальное положение джойстика определяется как отношение размера элемента управления. `(0, 0)` — это верхний левый угол, а `(1, 1)` — нижний правый угол.

<a id="entry-98012909808207"></a>

### `joystick_mode`

Тип `int` · Запись `set_joystick_mode` · Чтение `get_joystick_mode` · Перечисление `VirtualJoystick.JoystickMode` · По умолчанию `0`

Режим работы джойстика.

<a id="entry-2800b2f2f59e09"></a>

### `joystick_size`

Тип `float` · Запись `set_joystick_size` · Чтение `get_joystick_size` · По умолчанию `100.0`

Размер джойстика в пикселях.

<a id="entry-2db6696e95defd"></a>

### `tip_size`

Тип `float` · Запись `set_tip_size` · Чтение `get_tip_size` · По умолчанию `50.0`

Размер кончика джойстика в пикселях.

<a id="entry-7e656eb7a05e0e"></a>

### `visibility_mode`

Тип `int` · Запись `set_visibility_mode` · Чтение `get_visibility_mode` · Перечисление `VirtualJoystick.VisibilityMode` · По умолчанию `0`

Режим видимости при использовании.

## Элементы темы

<a id="entry-49dca72203e85a"></a>

### `normal_joystick`

Категория темы `style` · Тип `StyleBox`

Базовый джойстик [StyleBox](type-StyleBox.md).

<a id="entry-d4f333d152f225"></a>

### `normal_tip`

Категория темы `style` · Тип `StyleBox`

Подсказка для джойстика [StyleBox](type-StyleBox.md).

<a id="entry-eb3d7c060b5e0a"></a>

### `pressed_joystick`

Категория темы `style` · Тип `StyleBox`

Базовый джойстик [StyleBox](type-StyleBox.md) при нажатии.

<a id="entry-e92bd742d55252"></a>

### `pressed_tip`

Категория темы `style` · Тип `StyleBox`

Стиль [StyleBox](type-StyleBox.md) для наконечника джойстика при нажатии.

## Сигналы

<a id="entry-c74af0c86cac53"></a>

### `flick_canceled()`

Генерируется, когда наконечник входит в мертвую зону после того, как находился за ее пределами.

<a id="entry-b5033d89305ad2"></a>

### `flicked(input_vector: Vector2)`

Генерируется, когда кончик выходит за пределы мертвой зоны и джойстик отпускается. Параметр `input_vector` содержит последнее направление и силу входного сигнала перед отпусканием. Его длина находится в диапазоне от `0.0` до `1.0`.

<a id="entry-2a9985c589476c"></a>

### `pressed()`

Излучается при нажатии на джойстик.

<a id="entry-a9cb44fe3f07ad"></a>

### `released(input_vector: Vector2)`

Генерируется при отпускании джойстика. Параметр `input_vector` обозначает конечное направление и силу входного сигнала, длина которого находится в диапазоне от `0.0` до `1.0`.

<a id="entry-80a2cd0cadce59"></a>

### `tapped()`

Излучается при отпускании джойстика без перемещения его кончика.

## Константы и перечисления

<a id="entry-fe4532c1b0e63d"></a>

### `JOYSTICK_FIXED`

Значение `0` · Перечисление `JoystickMode`

Джойстик не двигается.

<a id="entry-f94dad6f2a7882"></a>

### `JOYSTICK_DYNAMIC`

Значение `1` · Перечисление `JoystickMode`

Джойстик перемещается в исходное положение касания, пока находится в пределах его зоны действия. При отпускании он возвращается в исходное положение.

<a id="entry-592a25041eceae"></a>

### `JOYSTICK_FOLLOWING`

Значение `2` · Перечисление `JoystickMode`

Джойстик перемещается в исходное положение касания, пока находится в пределах его зоны действия. Он будет следовать за касанием, если оно выйдет за пределы зоны действия джойстика. При отпускании он возвращается в исходное положение.

<a id="entry-543902332771df"></a>

### `VISIBILITY_ALWAYS`

Значение `0` · Перечисление `VisibilityMode`

Джойстик всегда на виду.

<a id="entry-5bdabb67aff570"></a>

### `VISIBILITY_WHEN_TOUCHED`

Значение `1` · Перечисление `VisibilityMode`

Джойстик виден только при прикосновении.

## Дополнительные методы в дампе Windows

<a id="entry-2b5432901c2633"></a>

### `set_joystick_mode(mode: enum::VirtualJoystick.JoystickMode) → void`

[virtual_joystick.cpp, строка 325](../source/scene/a78c3a65d9868c.html#f17)

Записывает значение свойства `joystick_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da57d5a142d887"></a>

### `get_joystick_mode() → enum::VirtualJoystick.JoystickMode`

[virtual_joystick.cpp, строка 329](../source/scene/a78c3a65d9868c.html#f18)

Возвращает значение свойства `joystick_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a61a921e2ad831"></a>

### `set_joystick_size(size: float) → void`

[virtual_joystick.cpp, строка 267](../source/scene/a78c3a65d9868c.html#f7)

Записывает значение свойства `joystick_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fcb9424a6693ae"></a>

### `get_joystick_size() → float`

[virtual_joystick.cpp, строка 275](../source/scene/a78c3a65d9868c.html#f8)

Возвращает значение свойства `joystick_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b219fc76ddcce6"></a>

### `set_tip_size(size: float) → void`

[virtual_joystick.cpp, строка 279](../source/scene/a78c3a65d9868c.html#f9)

Записывает значение свойства `tip_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1fb7047f1ecdc9"></a>

### `get_tip_size() → float`

[virtual_joystick.cpp, строка 287](../source/scene/a78c3a65d9868c.html#f10)

Возвращает значение свойства `tip_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4096ca6def9fc7"></a>

### `set_deadzone_ratio(ratio: float) → void`

[virtual_joystick.cpp, строка 291](../source/scene/a78c3a65d9868c.html#f11)

Записывает значение свойства `deadzone_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4515881a56d5bf"></a>

### `get_deadzone_ratio() → float`

[virtual_joystick.cpp, строка 298](../source/scene/a78c3a65d9868c.html#f12)

Возвращает значение свойства `deadzone_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-649da6ab8e8611"></a>

### `set_clampzone_ratio(ratio: float) → void`

[virtual_joystick.cpp, строка 302](../source/scene/a78c3a65d9868c.html#f13)

Записывает значение свойства `clampzone_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-87e253aea62f4b"></a>

### `get_clampzone_ratio() → float`

[virtual_joystick.cpp, строка 309](../source/scene/a78c3a65d9868c.html#f14)

Возвращает значение свойства `clampzone_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3e46e0c1c7c7f9"></a>

### `set_initial_offset_ratio(ratio: Vector2) → void`

[virtual_joystick.cpp, строка 313](../source/scene/a78c3a65d9868c.html#f15)

Записывает значение свойства `initial_offset_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d23c7526062658"></a>

### `get_initial_offset_ratio() → Vector2`

[virtual_joystick.cpp, строка 321](../source/scene/a78c3a65d9868c.html#f16)

Возвращает значение свойства `initial_offset_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b981fa206ea6c"></a>

### `set_action_left(action: StringName) → void`

[virtual_joystick.cpp, строка 333](../source/scene/a78c3a65d9868c.html#f19)

Записывает значение свойства `action_left`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8849dc4f8f8715"></a>

### `get_action_left() → StringName`

[virtual_joystick.cpp, строка 337](../source/scene/a78c3a65d9868c.html#f20)

Возвращает значение свойства `action_left`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d09f778f26188a"></a>

### `set_action_right(action: StringName) → void`

[virtual_joystick.cpp, строка 341](../source/scene/a78c3a65d9868c.html#f21)

Записывает значение свойства `action_right`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5298b63c690f09"></a>

### `get_action_right() → StringName`

[virtual_joystick.cpp, строка 345](../source/scene/a78c3a65d9868c.html#f22)

Возвращает значение свойства `action_right`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d96ed67b9f8bbf"></a>

### `set_action_up(action: StringName) → void`

[virtual_joystick.cpp, строка 349](../source/scene/a78c3a65d9868c.html#f23)

Записывает значение свойства `action_up`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09e8e7b391ea0d"></a>

### `get_action_up() → StringName`

[virtual_joystick.cpp, строка 353](../source/scene/a78c3a65d9868c.html#f24)

Возвращает значение свойства `action_up`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-afd1d973558a8a"></a>

### `set_action_down(action: StringName) → void`

[virtual_joystick.cpp, строка 357](../source/scene/a78c3a65d9868c.html#f25)

Записывает значение свойства `action_down`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-126be3b562448f"></a>

### `get_action_down() → StringName`

[virtual_joystick.cpp, строка 361](../source/scene/a78c3a65d9868c.html#f26)

Возвращает значение свойства `action_down`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c83d793a9098d"></a>

### `set_visibility_mode(mode: enum::VirtualJoystick.VisibilityMode) → void`

[virtual_joystick.cpp, строка 365](../source/scene/a78c3a65d9868c.html#f27)

Записывает значение свойства `visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b26303834248e"></a>

### `get_visibility_mode() → enum::VirtualJoystick.VisibilityMode`

[virtual_joystick.cpp, строка 369](../source/scene/a78c3a65d9868c.html#f28)

Возвращает значение свойства `visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/virtual_joystick.cpp](../source/scene/a78c3a65d9868c.html)
