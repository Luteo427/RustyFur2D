# StatusIndicator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StatusIndicator.xml)

Индикатор состояния приложения (он же значок в области уведомлений).
**Примечание:** Индикатор состояния реализован в macOS и Windows.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-7e0472bf397443"></a>

### `get_rect() → Rect2`

[status_indicator.cpp, строка 190](../source/scene/2c91827256f822.html#f11)

Модификаторы `const`

Возвращает прямоугольник индикатора состояния в экранных координатах. Если этот индикатор состояния не виден, возвращает пустой [Rect2](type-Rect2.md).

## Свойства

<a id="entry-f8b00582578585"></a>

### `icon`

Тип `Texture2D` · Запись `set_icon` · Чтение `get_icon`

Значок индикатора состояния.

<a id="entry-f6c57c65fbe9ba"></a>

### `menu`

Тип `NodePath` · Запись `set_menu` · Чтение `get_menu` · По умолчанию `NodePath("")`

Индикатор состояния собственного всплывающего меню. Если это установлено, сигнал `pressed` не выдается.
**Примечание:** Собственное всплывающее меню поддерживается только в том случае, если [NativeMenu](type-NativeMenu.md) поддерживает функцию `NativeMenu.FEATURE_POPUP_MENU`.

<a id="entry-30dafa54307de1"></a>

### `tooltip`

Тип `String` · Запись `set_tooltip` · Чтение `get_tooltip` · По умолчанию `""`

Подсказка индикатора состояния.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible` · По умолчанию `true`

Если `true`, индикатор состояния виден.

## Сигналы

<a id="entry-698c6ca79537bc"></a>

### `pressed(mouse_button: int, mouse_position: Vector2i)`

Издается при нажатии индикатора состояния.

## Дополнительные методы в дампе Windows

<a id="entry-2f9712d324c6c6"></a>

### `set_tooltip(tooltip: String) → void`

[status_indicator.cpp, строка 112](../source/scene/2c91827256f822.html#f5)

Записывает значение свойства `tooltip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-005a33d83c8e7d"></a>

### `get_tooltip() → String`

[status_indicator.cpp, строка 120](../source/scene/2c91827256f822.html#f6)

Возвращает значение свойства `tooltip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-34429750db144d"></a>

### `set_icon(texture: Texture2D) → void`

[status_indicator.cpp, строка 100](../source/scene/2c91827256f822.html#f3)

Записывает значение свойства `icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e72c0f11dff5cc"></a>

### `get_icon() → Texture2D`

[status_indicator.cpp, строка 108](../source/scene/2c91827256f822.html#f4)

Возвращает значение свойства `icon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5982e8e3c6cfd"></a>

### `set_visible(visible: bool) → void`

[status_indicator.cpp, строка 148](../source/scene/2c91827256f822.html#f9)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[status_indicator.cpp, строка 186](../source/scene/2c91827256f822.html#f10)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d60b43c0c678b6"></a>

### `set_menu(menu: NodePath) → void`

[status_indicator.cpp, строка 124](../source/scene/2c91827256f822.html#f7)

Записывает значение свойства `menu`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ebdef177902e99"></a>

### `get_menu() → NodePath`

[status_indicator.cpp, строка 144](../source/scene/2c91827256f822.html#f8)

Возвращает значение свойства `menu`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/status_indicator.cpp](../source/scene/2c91827256f822.html)
