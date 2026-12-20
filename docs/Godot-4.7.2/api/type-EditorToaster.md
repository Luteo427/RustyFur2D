# EditorToaster

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [HBoxContainer](type-HBoxContainer.md) → [BoxContainer](type-BoxContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorToaster.xml)

Управляет всплывающими уведомлениями в редакторе.

Этот объект управляет функциональностью и отображением всплывающих уведомлений в редакторе, обеспечивая мгновенное и информативное оповещение пользователя.
**Примечание:** Этот класс не следует создавать напрямую. Вместо этого обращайтесь к синглтону с помощью `EditorInterface.get_editor_toaster`.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-dd27528d91cc00"></a>

### `push_toast(message: String, severity: int = 0, tooltip: String = "") → void`

Аргумент `severity` · Перечисление `EditorToaster.Severity`

Отправляет всплывающее уведомление редактору для отображения.

## Константы и перечисления

<a id="entry-af751c6c62d126"></a>

### `SEVERITY_INFO`

Значение `0` · Перечисление `Severity`

Отобразится уведомление с уровнем серьезности INFO.

<a id="entry-e5eb892919c360"></a>

### `SEVERITY_WARNING`

Значение `1` · Перечисление `Severity`

Уведомление будет отображаться с уровнем серьезности ПРЕДУПРЕЖДЕНИЕ и иметь соответствующий цвет.

<a id="entry-f2efb0a901c498"></a>

### `SEVERITY_ERROR`

Значение `2` · Перечисление `Severity`

Сообщение будет отображаться с уровнем серьезности ОШИБКА и иметь соответствующий цвет.

## Реализация в исходниках

- [editor/gui/editor_toaster.cpp](../source/editor/d103b5773c0b6d.html)
