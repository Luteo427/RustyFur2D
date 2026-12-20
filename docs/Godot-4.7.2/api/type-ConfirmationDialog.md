# ConfirmationDialog

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AcceptDialog](type-AcceptDialog.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConfirmationDialog.xml)

Диалог, используемый для подтверждения действий.

Диалоговое окно, используемое для подтверждения действий. Это окно похоже на [AcceptDialog](type-AcceptDialog.md), но нажатие кнопки «Отмена» может привести к другому результату, чем нажатие кнопки «ОК». Порядок кнопок зависит от операционной системы.
Для выполнения действия «Отмена» можно использовать:



```gdscript
get_cancel_button().pressed.connect(_on_canceled)
```




```csharp
GetCancelButton().Pressed += OnCanceled;
```



**Примечание:** [AcceptDialog](type-AcceptDialog.md) по умолчанию невидим. Чтобы сделать его видимым, вызовите один из методов `popup_*` из [Window](type-Window.md) узла, например, `Window.popup_centered_clamped`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-8e8ca10bbc9998"></a>

### `get_cancel_button() → Button`

[dialogs.cpp, строка 529](../source/scene/3b16d3bb3bc83e.html#f35)

Возвращает кнопку отмены.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

## Свойства

<a id="entry-cd7b67052db384"></a>

### `cancel_button_text`

Тип `String` · Запись `set_cancel_button_text` · Чтение `get_cancel_button_text` · По умолчанию `"Cancel"`

Текст, отображаемый кнопкой отмены (см. `get_cancel_button`).

<a id="entry-108633d1ca22ba"></a>

### `min_size`

Тип `Vector2i` · Запись `set_min_size` · Чтение `get_min_size` · Переопределяет `Window` · По умолчанию `Vector2i(200, 70)`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для ConfirmationDialog.

Если не равно нулю, [Window](type-Window.md) нельзя изменить, чтобы он стал меньше этого размера.
**Примечание:** Это свойство будет игнорироваться в пользу `get_contents_minimum_size`, если `wrap_controls` включен и его размер больше.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · Запись `set_size` · Чтение `get_size` · Переопределяет `Window` · По умолчанию `Vector2i(200, 100)`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для ConfirmationDialog.

Размер окна в пикселях. См. также `content_scale_size`, который не задает физический размер окна, но влияет на то, как работает масштабирование относительно текущего `content_scale_mode`.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · Переопределяет `Window` · По умолчанию `"Please Confirm..."`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для ConfirmationDialog.

Заголовок окна. Если [Window](type-Window.md) является собственным, стили заголовка, заданные в [Theme](type-Theme.md), не будут иметь никакого эффекта.

## Дополнительные методы в дампе Windows

<a id="entry-450abaa2cca794"></a>

### `set_cancel_button_text(text: String) → void`

[dialogs.cpp, строка 511](../source/scene/3b16d3bb3bc83e.html#f32)

Записывает значение свойства `cancel_button_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1cf33b43f7a90b"></a>

### `get_cancel_button_text() → String`

[dialogs.cpp, строка 515](../source/scene/3b16d3bb3bc83e.html#f33)

Возвращает значение свойства `cancel_button_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/dialogs.cpp](../source/scene/3b16d3bb3bc83e.html)
