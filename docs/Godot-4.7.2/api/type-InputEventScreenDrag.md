# InputEventScreenDrag

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventScreenDrag.xml)

Представляет событие перетаскивания экрана.

Сохраняет информацию о событиях перетаскивания экрана. См. `Node._input`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-5c2d3e20991514"></a>

### `index`

Тип `int` · Запись `set_index` · Чтение `get_index` · По умолчанию `0`

Индекс события перетаскивания в случае события множественного перетаскивания.

<a id="entry-634d2f79763e8a"></a>

### `pen_inverted`

Тип `bool` · Запись `set_pen_inverted` · Чтение `get_pen_inverted` · По умолчанию `false`

Возвращает `true` при использовании ластика на конце стилуса.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

Положение перетаскивания в области просмотра, в которой находится узел, с использованием системы координат этой области просмотра (viewport)-а.

<a id="entry-79b722b0976233"></a>

### `pressure`

Тип `float` · Запись `set_pressure` · Чтение `get_pressure` · По умолчанию `0.0`

Представляет давление, которое пользователь оказывает на ручку. Диапазон от `0.0` до `1.0`.

<a id="entry-47a3244ffb121a"></a>

### `relative`

Тип `Vector2` · Запись `set_relative` · Чтение `get_relative` · По умолчанию `Vector2(0, 0)`

Положение перетаскивания относительно предыдущего положения (положение в последнем кадре).
**Примечание:** `relative` автоматически масштабируется в соответствии с коэффициентом масштабирования содержимого, который определяется настройками режима растяжения проекта. Это означает, что чувствительность к прикосновению будет отличаться в зависимости от разрешения при использовании `relative` в скрипте, который обрабатывает сенсорное наведение. Чтобы избежать этого, используйте вместо этого `screen_relative`.

<a id="entry-755222cb5f11dc"></a>

### `screen_relative`

Тип `Vector2` · Запись `set_screen_relative` · Чтение `get_screen_relative` · По умолчанию `Vector2(0, 0)`

Немасштабированная позиция перетаскивания относительно предыдущей позиции в экранных координатах (позиция в последнем кадре). Эта позиция *не* масштабируется в соответствии с коэффициентом масштабирования содержимого или вызовами `InputEvent.xformed_by`. Это должно быть предпочтительнее, чем `relative` для сенсорного наведения независимо от режима растяжения проекта.

<a id="entry-5a3c2c14a64de3"></a>

### `screen_velocity`

Тип `Vector2` · Запись `set_screen_velocity` · Чтение `get_screen_velocity` · По умолчанию `Vector2(0, 0)`

Немасштабированная скорость перетаскивания в пикселях в секунду в экранных координатах. Эта скорость *не* масштабируется в соответствии с коэффициентом масштабирования содержимого или вызовами `InputEvent.xformed_by`. Это должно быть предпочтительнее, чем `velocity` для сенсорного наведения независимо от режима растяжения проекта.

<a id="entry-273dd541377388"></a>

### `tilt`

Тип `Vector2` · Запись `set_tilt` · Чтение `get_tilt` · По умолчанию `Vector2(0, 0)`

Представляет углы наклона пера. Положительное значение координаты X указывает на наклон вправо. Положительное значение координаты Y указывает на наклон в сторону пользователя. Диапазон от `-1.0` до `1.0` для обеих осей.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `Vector2` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `Vector2(0, 0)`

Скорость перетаскивания.
**Примечание:** `velocity` автоматически масштабируется в соответствии с коэффициентом масштабирования контента, который определяется настройками режима растяжения проекта. Это означает, что чувствительность к прикосновению будет отличаться в зависимости от разрешения при использовании `velocity` в скрипте, который обрабатывает сенсорное наведение. Чтобы избежать этого, используйте вместо этого `screen_velocity`.

## Дополнительные методы в дампе Windows

<a id="entry-6a3949fa2d7e60"></a>

### `set_index(index: int) → void`

[input_event.cpp, строка 1433](../source/core/bd2f150d9c6b41.html#f137)

Записывает значение свойства `index`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-555de9b8c35a74"></a>

### `get_index() → int`

[input_event.cpp, строка 1437](../source/core/bd2f150d9c6b41.html#f138)

Возвращает значение свойства `index`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d65d3a2f1841ea"></a>

### `set_tilt(tilt: Vector2) → void`

[input_event.cpp, строка 1441](../source/core/bd2f150d9c6b41.html#f139)

Записывает значение свойства `tilt`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-888efbb6f98c12"></a>

### `get_tilt() → Vector2`

[input_event.cpp, строка 1445](../source/core/bd2f150d9c6b41.html#f140)

Возвращает значение свойства `tilt`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-723512a2397cb8"></a>

### `set_pressure(pressure: float) → void`

[input_event.cpp, строка 1449](../source/core/bd2f150d9c6b41.html#f141)

Записывает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a82d0f0499ae9"></a>

### `get_pressure() → float`

[input_event.cpp, строка 1453](../source/core/bd2f150d9c6b41.html#f142)

Возвращает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-089feda420aa2b"></a>

### `set_pen_inverted(pen_inverted: bool) → void`

[input_event.cpp, строка 1457](../source/core/bd2f150d9c6b41.html#f143)

Записывает значение свойства `pen_inverted`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da46bf5b061197"></a>

### `get_pen_inverted() → bool`

[input_event.cpp, строка 1461](../source/core/bd2f150d9c6b41.html#f144)

Возвращает значение свойства `pen_inverted`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-abced804fe6b76"></a>

### `set_position(position: Vector2) → void`

[input_event.cpp, строка 1465](../source/core/bd2f150d9c6b41.html#f145)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[input_event.cpp, строка 1469](../source/core/bd2f150d9c6b41.html#f146)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4470f339ae94cc"></a>

### `set_relative(relative: Vector2) → void`

[input_event.cpp, строка 1473](../source/core/bd2f150d9c6b41.html#f147)

Записывает значение свойства `relative`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e4309880bcd6fa"></a>

### `get_relative() → Vector2`

[input_event.cpp, строка 1477](../source/core/bd2f150d9c6b41.html#f148)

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

[input_event.cpp, строка 1489](../source/core/bd2f150d9c6b41.html#f151)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ea966c76acefe9"></a>

### `get_velocity() → Vector2`

[input_event.cpp, строка 1493](../source/core/bd2f150d9c6b41.html#f152)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-194ee8f2a8540b"></a>

### `set_screen_velocity(velocity: Vector2) → void`

[input_event.cpp, строка 1497](../source/core/bd2f150d9c6b41.html#f153)

Записывает значение свойства `screen_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bab7a892929d98"></a>

### `get_screen_velocity() → Vector2`

[input_event.cpp, строка 1501](../source/core/bd2f150d9c6b41.html#f154)

Возвращает значение свойства `screen_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
