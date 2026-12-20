# EditorFileDialog

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [FileDialog](type-FileDialog.md) → [ConfirmationDialog](type-ConfirmationDialog.md) → [AcceptDialog](type-AcceptDialog.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorFileDialog.xml)

Модифицированная версия [FileDialog](type-FileDialog.md), используемая редактором.

[EditorFileDialog](type-EditorFileDialog.md) — это [FileDialog](type-FileDialog.md), адаптированный для работы в редакторе. Он автоматически обрабатывает списки избранных и недавно открытых каталогов и синхронизирует некоторые свойства с соответствующими настройками редактора.
[EditorFileDialog](type-EditorFileDialog.md) автоматически отобразит нативное диалоговое окно на основе настройки редактора `EditorSettings.interface/editor/appearance/use_native_file_dialogs` и игнорирует `FileDialog.use_native_dialog`.
**Примечание:** [EditorFileDialog](type-EditorFileDialog.md) по умолчанию невидим. Чтобы сделать его видимым, вызовите один из методов `popup_*` из [Window](type-Window.md) узла, например, `Window.popup_centered_clamped`.
**Примечание:** В Linux и macOS изолированные приложения всегда используют нативные диалоговые окна для доступа к файловой системе хоста.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-1270cdd4750f7a"></a>

### `add_side_menu(menu: Control, title: String = "") → void`

[editor_file_dialog.h, строка 57](../source/editor/9e81dcc552a6e1.html#f0)

Этот метод сохранен для обеспечения совместимости и ничего не делает. В качестве альтернативы вы можете отобразить другое диалоговое окно после показа диалогового окна выбора файла.

**deprecated** Данная функция больше не поддерживается.

## Свойства

<a id="entry-f954e0249b1dc4"></a>

### `disable_overwrite_warning`

Тип `bool` · Запись `set_disable_overwrite_warning` · Чтение `is_overwrite_warning_disabled` · По умолчанию `false`

Если `true`, [EditorFileDialog](type-EditorFileDialog.md) не будет предупреждать пользователя перед перезаписью файлов.

**deprecated** Вместо этого используйте `FileDialog.overwrite_warning_enabled`.

## Дополнительные методы в дампе Windows

<a id="entry-5368d2989280c2"></a>

### `set_disable_overwrite_warning(disable: bool) → void`

[editor_file_dialog.h, строка 58](../source/editor/9e81dcc552a6e1.html#f1)

Записывает значение свойства `disable_overwrite_warning`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-359dcfb75da09e"></a>

### `is_overwrite_warning_disabled() → bool`

[editor_file_dialog.h, строка 59](../source/editor/9e81dcc552a6e1.html#f2)

Возвращает значение свойства `disable_overwrite_warning`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/gui/editor_file_dialog.cpp](../source/editor/0ec0dcf9f971ee.html)
- [editor/gui/editor_file_dialog.h](../source/editor/9e81dcc552a6e1.html)
