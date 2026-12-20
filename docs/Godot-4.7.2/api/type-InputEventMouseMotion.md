# InputEventMouseMotion

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventMouse](type-InputEventMouse.md) → [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventMouseMotion.xml)

Представляет собой движение мыши или пера.

Сохраняет информацию о движении мыши или пера. Сюда входит относительное положение, абсолютное положение и скорость. См. `Node._input`.
**Примечание:** По умолчанию это событие генерируется только один раз за отрисованный кадр. Если вам нужна более точная отчетность о вводе, установите `Input.use_accumulated_input` на `false`, чтобы события генерировались как можно чаще. Если вы используете InputEventMouseMotion для рисования линий, рассмотрите возможность использования `Geometry2D.bresenham_line`, чтобы избежать видимых пробелов в линиях, если пользователь быстро перемещает мышь.
**Примечание:** Это событие может генерироваться, даже если мышь не двигалась, как операционной системой, так и самим Godot. Если вам действительно нужно знать, переместилась ли мышь (например, чтобы отключить отображение подсказки), вам следует проверить, что `relative.is_zero_approx()` равно `false`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)
- [Mouse and input coordinates](../manual/tutorials/inputs/mouse_and_input_coordinates.html)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-634d2f79763e8a"></a>

### `pen_inverted`

Тип `bool` · Запись `set_pen_inverted` · Чтение `get_pen_inverted` · По умолчанию `false`

Возвращает `true` при использовании ластика на конце стилуса.
**Примечание:** Это свойство реализовано в Linux, macOS и Windows.

<a id="entry-79b722b0976233"></a>

### `pressure`

Тип `float` · Запись `set_pressure` · Чтение `get_pressure` · По умолчанию `0.0`

Представляет давление, которое пользователь оказывает на ручку. Диапазон от `0.0` до `1.0`.

<a id="entry-47a3244ffb121a"></a>

### `relative`

Тип `Vector2` · Запись `set_relative` · Чтение `get_relative` · По умолчанию `Vector2(0, 0)`

Положение мыши относительно предыдущего положения (положение в последнем кадре).
**Примечание:** Поскольку [InputEventMouseMotion](type-InputEventMouseMotion.md) может быть вызвано только при перемещении мыши, невозможно надежно определить, когда мышь прекратила движение, проверив это свойство. Может потребоваться отдельный короткий таймер.
**Примечание:** `relative` автоматически масштабируется в соответствии с коэффициентом масштабирования содержимого, который определяется настройками режима растяжения проекта. Это означает, что чувствительность мыши будет отличаться в зависимости от разрешения при использовании `relative` в скрипте, который обрабатывает прицеливание мыши с режимом мыши `Input.MOUSE_MODE_CAPTURED`. Чтобы избежать этого, используйте вместо этого `screen_relative`.

<a id="entry-755222cb5f11dc"></a>

### `screen_relative`

Тип `Vector2` · Запись `set_screen_relative` · Чтение `get_screen_relative` · По умолчанию `Vector2(0, 0)`

Немасштабированное положение мыши относительно предыдущего положения в системе координат экрана (положение в последнем кадре).
**Примечание:** Поскольку [InputEventMouseMotion](type-InputEventMouseMotion.md) может быть выдано только при перемещении мыши, невозможно надежно определить, когда мышь прекратила движение, проверив это свойство. Может потребоваться отдельный короткий таймер.
**Примечание:** Эта координата *не* масштабируется в соответствии с коэффициентом масштабирования содержимого или вызовами `InputEvent.xformed_by`. Это должно быть предпочтительнее, чем `relative` для наведения мыши при использовании режима мыши `Input.MOUSE_MODE_CAPTURED`, независимо от режима растяжения проекта.

<a id="entry-5a3c2c14a64de3"></a>

### `screen_velocity`

Тип `Vector2` · Запись `set_screen_velocity` · Чтение `get_screen_velocity` · По умолчанию `Vector2(0, 0)`

Скорость мыши без масштабирования в пикселях в секунду в экранных координатах. Эта скорость *не* масштабируется в соответствии с коэффициентом масштабирования содержимого или вызовами `InputEvent.xformed_by`.
**Примечание:** В режиме `Input.MOUSE_MODE_CAPTURED` `screen_velocity` возвращает `(0, 0)`, поскольку курсор мыши скрыт и заблокирован. Используйте `screen_relative` для прицеливания мышью в режиме `Input.MOUSE_MODE_CAPTURED`.

<a id="entry-273dd541377388"></a>

### `tilt`

Тип `Vector2` · Запись `set_tilt` · Чтение `get_tilt` · По умолчанию `Vector2(0, 0)`

Представляет углы наклона пера. Положительное значение координаты X указывает на наклон вправо. Положительное значение координаты Y указывает на наклон в сторону пользователя. Диапазон от `-1.0` до `1.0` для обеих осей.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector2` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector2(0, 0)`

Скорость мыши в пикселях в секунду.
**Примечание:** `velocity` автоматически масштабируется в соответствии с коэффициентом масштабирования содержимого, который определяется настройками режима растяжения проекта. Это означает, что чувствительность мыши может выглядеть по-разному в зависимости от разрешения.
**Примечание:** В режиме `Input.MOUSE_MODE_CAPTURED` `velocity` возвращает `(0, 0)`, поскольку курсор мыши скрыт и заблокирован. Используйте `screen_relative` для прицеливания мышью в режиме `Input.MOUSE_MODE_CAPTURED`.

## Дополнительные методы в дампе Windows

<a id="entry-d65d3a2f1841ea"></a>

### `set_tilt(tilt: Vector2) → void`

[input_event.cpp, строка 920](../source/core/bd2f150d9c6b41.html#f85)

Записывает значение свойства `tilt`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-888efbb6f98c12"></a>

### `get_tilt() → Vector2`

[input_event.cpp, строка 924](../source/core/bd2f150d9c6b41.html#f86)

Возвращает значение свойства `tilt`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-723512a2397cb8"></a>

### `set_pressure(pressure: float) → void`

[input_event.cpp, строка 928](../source/core/bd2f150d9c6b41.html#f87)

Записывает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a82d0f0499ae9"></a>

### `get_pressure() → float`

[input_event.cpp, строка 932](../source/core/bd2f150d9c6b41.html#f88)

Возвращает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-089feda420aa2b"></a>

### `set_pen_inverted(pen_inverted: bool) → void`

[input_event.cpp, строка 936](../source/core/bd2f150d9c6b41.html#f89)

Записывает значение свойства `pen_inverted`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da46bf5b061197"></a>

### `get_pen_inverted() → bool`

[input_event.cpp, строка 940](../source/core/bd2f150d9c6b41.html#f90)

Возвращает значение свойства `pen_inverted`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4470f339ae94cc"></a>

### `set_relative(relative: Vector2) → void`

[input_event.cpp, строка 944](../source/core/bd2f150d9c6b41.html#f91)

Записывает значение свойства `relative`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e4309880bcd6fa"></a>

### `get_relative() → Vector2`

[input_event.cpp, строка 948](../source/core/bd2f150d9c6b41.html#f92)

Возвращает значение свойства `relative`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ebdb9b7c62846"></a>

### `set_screen_relative(relative: Vector2) → void`

Записывает значение свойства `screen_relative`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6a396cb94974aa"></a>

### `get_screen_relative() → Vector2`

Возвращает значение свойства `screen_relative`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-345e601e19d895"></a>

### `set_velocity(velocity: Vector2) → void`

[input_event.cpp, строка 960](../source/core/bd2f150d9c6b41.html#f95)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea966c76acefe9"></a>

### `get_velocity() → Vector2`

[input_event.cpp, строка 964](../source/core/bd2f150d9c6b41.html#f96)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-194ee8f2a8540b"></a>

### `set_screen_velocity(velocity: Vector2) → void`

[input_event.cpp, строка 968](../source/core/bd2f150d9c6b41.html#f97)

Записывает значение свойства `screen_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bab7a892929d98"></a>

### `get_screen_velocity() → Vector2`

[input_event.cpp, строка 972](../source/core/bd2f150d9c6b41.html#f98)

Возвращает значение свойства `screen_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
