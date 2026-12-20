# InputEventMouse

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventMouse.xml)

Базовый тип событий ввода для событий мыши.

Сохраняет общую информацию о событиях мыши.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Свойства

<a id="entry-412d0405333bc6"></a>

### `button_mask`

Тип `int` · Запись `set_button_mask` · Чтение `get_button_mask` · Перечисление `MouseButtonMask` · Битовая маска `true` · По умолчанию `0`

Идентификатор маски кнопки мыши, одна из масок кнопок `MouseButton` или их побитовая комбинация.

<a id="entry-0f11ed4fe2bd3d"></a>

### `device`

Тип `int` · Запись `set_device` · Чтение `get_device` · Переопределяет `InputEvent` · По умолчанию `32`

Свойство унаследовано от [InputEvent](type-InputEvent.md). Здесь приведено значение для InputEventMouse.

Идентификатор устройства события.
**Примечание:** `device` может быть отрицательным для особых случаев использования, которые не относятся к устройствам, физически присутствующим в системе. См. `DEVICE_ID_EMULATION`.

<a id="entry-dd53d1f661f164"></a>

### `global_position`

Тип `Vector2` · Запись `set_global_position` · Чтение `get_global_position` · По умолчанию `Vector2(0, 0)`

При получении в `Node._input` или `Node._unhandled_input` возвращает позицию мыши в корне [Viewport](type-Viewport.md), используя систему координат корневого [Viewport](type-Viewport.md).
При получении в `Control._gui_input` возвращает позицию мыши в [CanvasLayer](type-CanvasLayer.md), в котором находится [Control](type-Control.md), используя систему координат [CanvasLayer](type-CanvasLayer.md).

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

При получении в `Node._input` или `Node._unhandled_input` возвращает позицию мыши в [Viewport](type-Viewport.md), в котором находится этот [Node](type-Node.md), используя систему координат этого [Viewport](type-Viewport.md).
При получении в `Control._gui_input` возвращает позицию мыши в [Control](type-Control.md), используя локальную систему координат [Control](type-Control.md).

## Дополнительные методы в дампе Windows

<a id="entry-d390eee3201936"></a>

### `set_button_mask(button_mask: bitfield::MouseButtonMask) → void`

[input_event.cpp, строка 675](../source/core/bd2f150d9c6b41.html#f63)

Записывает значение свойства `button_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b25bb62344077e"></a>

### `get_button_mask() → bitfield::MouseButtonMask`

[input_event.cpp, строка 680](../source/core/bd2f150d9c6b41.html#f64)

Возвращает значение свойства `button_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-abced804fe6b76"></a>

### `set_position(position: Vector2) → void`

[input_event.cpp, строка 684](../source/core/bd2f150d9c6b41.html#f65)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[input_event.cpp, строка 688](../source/core/bd2f150d9c6b41.html#f66)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fe96974d9a0634"></a>

### `set_global_position(global_position: Vector2) → void`

[input_event.cpp, строка 692](../source/core/bd2f150d9c6b41.html#f67)

Записывает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ec726cf6f1e1a"></a>

### `get_global_position() → Vector2`

[input_event.cpp, строка 696](../source/core/bd2f150d9c6b41.html#f68)

Возвращает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
