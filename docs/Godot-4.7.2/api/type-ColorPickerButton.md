# ColorPickerButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Button](type-Button.md) → [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ColorPickerButton.xml)

Кнопка, при нажатии которой открывается [ColorPicker](type-ColorPicker.md).

Инкапсулирует [ColorPicker](type-ColorPicker.md), делая его доступным при нажатии кнопки. Нажатие кнопки переключит видимость [ColorPicker](type-ColorPicker.md).
См. также [BaseButton](type-BaseButton.md), который содержит общие свойства и методы, связанные с этим узлом.
**Примечание:** По умолчанию кнопка может быть недостаточно широкой для отображения образца предварительного просмотра цвета. Обязательно установите `Control.custom_minimum_size` на достаточно большое значение, чтобы предоставить кнопке достаточно места.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D GD Paint Demo](https://godotengine.org/asset-library/asset/2768)
- [GUI Drag And Drop Demo](https://godotengine.org/asset-library/asset/2767)

## Методы

<a id="entry-430a644a78009f"></a>

### `get_picker() → ColorPicker`

[color_picker.cpp, строка 2525](../source/scene/f7fb6c2c4c5d4f.html#f125)

Возвращает [ColorPicker](type-ColorPicker.md), который переключает этот узел.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-4ae0118260a9cc"></a>

### `get_popup() → PopupPanel`

[color_picker.cpp, строка 2530](../source/scene/f7fb6c2c4c5d4f.html#f126)

Возвращает [PopupPanel](type-PopupPanel.md) элемента управления, который позволяет подключаться к всплывающим сигналам. Это позволяет обрабатывать события, когда ColorPicker отображается или скрывается.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `Window.visible`.

## Свойства

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_pick_color` · Чтение `get_pick_color` · По умолчанию `Color(0, 0, 0, 1)` · keywords `colour`

Текущий выбранный цвет.

<a id="entry-2a90ffc72f2af9"></a>

### `edit_alpha`

Тип `bool` · Запись `set_edit_alpha` · Чтение `is_editing_alpha` · По умолчанию `true`

Если `true`, альфа-канал в отображаемом [ColorPicker](type-ColorPicker.md) будет виден.

<a id="entry-63646cce7e0155"></a>

### `edit_intensity`

Тип `bool` · Запись `set_edit_intensity` · Чтение `is_editing_intensity` · По умолчанию `true`

Если `true`, ползунок интенсивности в отображаемом [ColorPicker](type-ColorPicker.md) будет виден.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · Переопределяет `BaseButton` · По умолчанию `true`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для ColorPickerButton.

Если `true`, кнопка находится в режиме переключения. Заставляет кнопку переключать состояние между нажатым и ненажатым каждый раз, когда нажимается ее область.

## Элементы темы

<a id="entry-fafaa6eb648049"></a>

### `bg`

Категория темы `icon` · Тип `Texture2D`

Фон прямоугольника предварительного просмотра цвета на кнопке.

## Сигналы

<a id="entry-b404898d1f783a"></a>

### `color_changed(color: Color)`

Излучается при изменении цвета.

<a id="entry-5df2e765b2b522"></a>

### `picker_created()`

Генерируется при создании [ColorPicker](type-ColorPicker.md) (кнопка нажата в первый раз).

<a id="entry-4103c32e6ade91"></a>

### `popup_closed()`

Выдается при закрытии [ColorPicker](type-ColorPicker.md).

## Дополнительные методы в дампе Windows

<a id="entry-bd169e003288bc"></a>

### `set_pick_color(color: Color) → void`

[color_picker.cpp, строка 2481](../source/scene/f7fb6c2c4c5d4f.html#f119)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-439c694ce8f8bb"></a>

### `get_pick_color() → Color`

[color_picker.cpp, строка 2493](../source/scene/f7fb6c2c4c5d4f.html#f120)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a95df9e57381d7"></a>

### `set_edit_alpha(show: bool) → void`

[color_picker.cpp, строка 2497](../source/scene/f7fb6c2c4c5d4f.html#f121)

Записывает значение свойства `edit_alpha`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f23f308ea05aa"></a>

### `is_editing_alpha() → bool`

[color_picker.cpp, строка 2507](../source/scene/f7fb6c2c4c5d4f.html#f122)

Возвращает значение свойства `edit_alpha`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6cccee493e269b"></a>

### `set_edit_intensity(show: bool) → void`

[color_picker.cpp, строка 2511](../source/scene/f7fb6c2c4c5d4f.html#f123)

Записывает значение свойства `edit_intensity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d3a4fbb047af09"></a>

### `is_editing_intensity() → bool`

[color_picker.cpp, строка 2521](../source/scene/f7fb6c2c4c5d4f.html#f124)

Возвращает значение свойства `edit_intensity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/color_picker.cpp](../source/scene/f7fb6c2c4c5d4f.html)
