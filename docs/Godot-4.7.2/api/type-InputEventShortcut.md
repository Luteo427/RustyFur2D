# InputEventShortcut

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventShortcut.xml)

Представляет собой активированную клавиатуру [Shortcut](type-Shortcut.md).

InputEventShortcut — это особое событие, которое может быть получено в `Node._input`, `Node._shortcut_input` и `Node._unhandled_input`. Обычно оно отправляется палитрой команд редактора для запуска действий, но также может быть отправлено вручную с помощью `Viewport.push_input`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7f645e10c782a9"></a>

### `shortcut`

Тип `Shortcut` · Запись `set_shortcut` · Чтение `get_shortcut`

[Shortcut](type-Shortcut.md), представленный этим событием. Его метод `Shortcut.matches_event` всегда будет возвращать `true` для этого события.

## Дополнительные методы в дампе Windows

<a id="entry-6f859ad4ce02e7"></a>

### `set_shortcut(shortcut: Shortcut) → void`

[input_event.cpp, строка 1922](../source/core/bd2f150d9c6b41.html#f207)

Записывает значение свойства `shortcut`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1eae191d291962"></a>

### `get_shortcut() → Shortcut`

[input_event.cpp, строка 1927](../source/core/bd2f150d9c6b41.html#f208)

Возвращает значение свойства `shortcut`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
