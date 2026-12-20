# TouchScreenButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TouchScreenButton.xml)

Кнопка для игрового процесса на устройствах с сенсорным экраном.

TouchScreenButton позволяет создавать экранные кнопки для сенсорных устройств. Он предназначен для использования в игровом процессе, например, в качестве юнита, которого нужно коснуться для перемещения. В отличие от [Button](type-Button.md), TouchScreenButton поддерживает мультитач из коробки. Несколько TouchScreenButton можно нажимать одновременно с помощью сенсорного ввода.
Этот узел наследуется от [Node2D](type-Node2D.md). В отличие от узлов [Control](type-Control.md), вы не можете устанавливать на нем якоря. Если вы хотите создать меню или пользовательские интерфейсы, вы можете вместо этого использовать узлы [Button](type-Button.md). Чтобы узлы кнопок реагировали на события касания, вы можете включить `ProjectSettings.input_devices/pointing/emulate_mouse_from_touch` в настройках проекта.
Вы можете настроить TouchScreenButton так, чтобы он был виден только на сенсорных устройствах, что поможет вам разрабатывать игру как для настольных компьютеров, так и для мобильных устройств.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-88f27be8838ba7"></a>

### `is_pressed() → bool`

[touch_screen_button.cpp, строка 223](../source/scene/4c423ef0fd8512.html#f14)

Модификаторы `const`

Возвращает `true`, если эта кнопка в данный момент нажата.

## Свойства

<a id="entry-4629071ee431bc"></a>

### `action`

Тип `String` · Запись `set_action` · Чтение `get_action` · По умолчанию `""`

Действие кнопки. Действия могут быть обработаны с помощью [InputEventAction](type-InputEventAction.md).

<a id="entry-9c3d3ad5379c5c"></a>

### `bitmask`

Тип `BitMap` · Запись `set_bitmask` · Чтение `get_bitmask`

Битмаска кнопки.

<a id="entry-b246673c027a36"></a>

### `passby_press`

Тип `bool` · Запись `set_passby_press` · Чтение `is_passby_press_enabled` · По умолчанию `false`

Если `true`, сигналы `press` и `release` издаются всякий раз, когда нажатый палец входит и выходит из кнопки, даже если нажатие началось за пределами активной области кнопки.
**Примечание:** Это режим нажатия «pass-by» (не «bypass»).

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `Shape2D` · Запись `set_shape` · Чтение `get_shape`

Форма кнопки.

<a id="entry-d850b675ce3648"></a>

### `shape_centered`

Тип `bool` · Запись `set_shape_centered` · Чтение `is_shape_centered` · По умолчанию `true`

Если `true`, форма кнопки центрируется в предоставленной текстуре. Если текстура не используется, это свойство не имеет никакого эффекта.

<a id="entry-e680ace18a5120"></a>

### `shape_visible`

Тип `bool` · Запись `set_shape_visible` · Чтение `is_shape_visible` · По умолчанию `true`

Если `true`, форма кнопки будет видна в редакторе.

<a id="entry-8e3cad729d2609"></a>

### `texture_normal`

Тип `Texture2D` · Запись `set_texture_normal` · Чтение `get_texture_normal`

Текстура кнопки для обычного состояния.

<a id="entry-fa2462e6a8462a"></a>

### `texture_pressed`

Тип `Texture2D` · Запись `set_texture_pressed` · Чтение `get_texture_pressed`

Текстура кнопки в нажатом состоянии.

<a id="entry-7e656eb7a05e0e"></a>

### `visibility_mode`

Тип `int` · Запись `set_visibility_mode` · Чтение `get_visibility_mode` · Перечисление `TouchScreenButton.VisibilityMode` · По умолчанию `0`

Режим видимости кнопки.

## Сигналы

<a id="entry-2a9985c589476c"></a>

### `pressed()`

Издается при нажатии кнопки (вниз).

<a id="entry-7f70f38394eed9"></a>

### `released()`

Издается при отпускании кнопки (вверх).

## Константы и перечисления

<a id="entry-543902332771df"></a>

### `VISIBILITY_ALWAYS`

Значение `0` · Перечисление `VisibilityMode`

Всегда видно.

<a id="entry-5651c71771f248"></a>

### `VISIBILITY_TOUCHSCREEN_ONLY`

Значение `1` · Перечисление `VisibilityMode`

Видно только на сенсорных экранах.

## Дополнительные методы в дампе Windows

<a id="entry-4f4f0d7f841ade"></a>

### `set_texture_normal(texture: Texture2D) → void`

[touch_screen_button.cpp, строка 42](../source/scene/4c423ef0fd8512.html#f0)

Записывает значение свойства `texture_normal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4663d8968ebd2"></a>

### `get_texture_normal() → Texture2D`

[touch_screen_button.cpp, строка 56](../source/scene/4c423ef0fd8512.html#f1)

Возвращает значение свойства `texture_normal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9950b973724e2f"></a>

### `set_texture_pressed(texture: Texture2D) → void`

[touch_screen_button.cpp, строка 60](../source/scene/4c423ef0fd8512.html#f2)

Записывает значение свойства `texture_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe0bdd2f482727"></a>

### `get_texture_pressed() → Texture2D`

[touch_screen_button.cpp, строка 74](../source/scene/4c423ef0fd8512.html#f3)

Возвращает значение свойства `texture_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-109290e4da0a32"></a>

### `set_bitmask(bitmask: BitMap) → void`

[touch_screen_button.cpp, строка 78](../source/scene/4c423ef0fd8512.html#f4)

Записывает значение свойства `bitmask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-597b7ee2fc672f"></a>

### `get_bitmask() → BitMap`

[touch_screen_button.cpp, строка 82](../source/scene/4c423ef0fd8512.html#f5)

Возвращает значение свойства `bitmask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33712281084eb5"></a>

### `set_shape(shape: Shape2D) → void`

[touch_screen_button.cpp, строка 86](../source/scene/4c423ef0fd8512.html#f6)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8204a943bb76f"></a>

### `get_shape() → Shape2D`

[touch_screen_button.cpp, строка 100](../source/scene/4c423ef0fd8512.html#f7)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc248f5228d2b5"></a>

### `set_shape_centered(bool: bool) → void`

[touch_screen_button.cpp, строка 104](../source/scene/4c423ef0fd8512.html#f8)

Записывает значение свойства `shape_centered`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2509934647ebbe"></a>

### `is_shape_centered() → bool`

[touch_screen_button.cpp, строка 118](../source/scene/4c423ef0fd8512.html#f11)

Возвращает значение свойства `shape_centered`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-87c2d6d4cb1343"></a>

### `set_shape_visible(bool: bool) → void`

[touch_screen_button.cpp, строка 113](../source/scene/4c423ef0fd8512.html#f10)

Записывает значение свойства `shape_visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a025b771962ec3"></a>

### `is_shape_visible() → bool`

[touch_screen_button.cpp, строка 109](../source/scene/4c423ef0fd8512.html#f9)

Возвращает значение свойства `shape_visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e4bbf2bfc441b7"></a>

### `set_action(action: String) → void`

[touch_screen_button.cpp, строка 227](../source/scene/4c423ef0fd8512.html#f15)

Записывает значение свойства `action`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b4a38f9809f89"></a>

### `get_action() → String`

[touch_screen_button.cpp, строка 231](../source/scene/4c423ef0fd8512.html#f16)

Возвращает значение свойства `action`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79fa6b9a88f3df"></a>

### `set_visibility_mode(mode: enum::TouchScreenButton.VisibilityMode) → void`

[touch_screen_button.cpp, строка 381](../source/scene/4c423ef0fd8512.html#f24)

Записывает значение свойства `visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e09975cad119b7"></a>

### `get_visibility_mode() → enum::TouchScreenButton.VisibilityMode`

[touch_screen_button.cpp, строка 386](../source/scene/4c423ef0fd8512.html#f25)

Возвращает значение свойства `visibility_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12675f7c5680cb"></a>

### `set_passby_press(enabled: bool) → void`

[touch_screen_button.cpp, строка 390](../source/scene/4c423ef0fd8512.html#f26)

Записывает значение свойства `passby_press`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-491561fae82be1"></a>

### `is_passby_press_enabled() → bool`

[touch_screen_button.cpp, строка 394](../source/scene/4c423ef0fd8512.html#f27)

Возвращает значение свойства `passby_press`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/touch_screen_button.cpp](../source/scene/4c423ef0fd8512.html)
