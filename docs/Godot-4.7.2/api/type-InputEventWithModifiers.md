# InputEventWithModifiers

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventWithModifiers.xml)

Абстрактный базовый класс для событий ввода, на которые влияют клавиши-модификаторы, такие как `Shift` и `Alt`.

Сохраняет информацию о событиях ввода с помощью мыши, клавиатуры и сенсорных жестов. Сюда входит информация о том, какие клавиши-модификаторы нажаты, например `Shift` или `Alt`. См. `Node._input`.
**Примечание:** Клавиши-модификаторы считаются модификаторами только при использовании в сочетании с другой клавишей. В результате соответствующие им переменные-члены, например `ctrl_pressed`, вернут `false`, если клавиша нажата сама по себе.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Методы

<a id="entry-d052fea73fcdfc"></a>

### `get_modifiers_mask() → int`

[input_event.cpp, строка 238](../source/core/bd2f150d9c6b41.html#f31)

Модификаторы `const`

Перечисление результата `KeyModifierMask`

Возвращает комбинацию кодов клавиш-модификаторов.

<a id="entry-20082c01ca10b2"></a>

### `is_command_or_control_pressed() → bool`

[input_event.cpp, строка 185](../source/core/bd2f150d9c6b41.html#f21)

Модификаторы `const`

На macOS возвращает `true`, если нажата `Meta` (`Cmd`). 
На других платформах возвращает `true`, если нажата `Ctrl`.

## Свойства

<a id="entry-5f744812eb5c44"></a>

### `alt_pressed`

Тип `bool` · Запись `set_alt_pressed` · Чтение `is_alt_pressed` · По умолчанию `false`

Состояние модификатора `Alt`.

<a id="entry-16cba9b462bdd7"></a>

### `command_or_control_autoremap`

Тип `bool` · Запись `set_command_or_control_autoremap` · Чтение `is_command_or_control_autoremap` · По умолчанию `false`

Автоматически использовать `Meta` (`Cmd`) на macOS и `Ctrl` на других платформах. Если `true`, `ctrl_pressed` и `meta_pressed` не могут быть установлены.

<a id="entry-0dfaf83e08e689"></a>

### `ctrl_pressed`

Тип `bool` · Запись `set_ctrl_pressed` · Чтение `is_ctrl_pressed` · По умолчанию `false`

Состояние модификатора `Ctrl`.

<a id="entry-0f11ed4fe2bd3d"></a>

### `device`

Тип `int` · Запись `set_device` · Чтение `get_device` · Переопределяет `InputEvent` · По умолчанию `16`

Свойство унаследовано от [InputEvent](type-InputEvent.md). Здесь приведено значение для InputEventWithModifiers.

Идентификатор устройства события.
**Примечание:** `device` может быть отрицательным для особых случаев использования, которые не относятся к устройствам, физически присутствующим в системе. См. `DEVICE_ID_EMULATION`.

<a id="entry-f57209f7ae67d8"></a>

### `meta_pressed`

Тип `bool` · Запись `set_meta_pressed` · Чтение `is_meta_pressed` · По умолчанию `false`

Состояние модификатора `Meta`. В Windows и Linux это представляет клавишу Windows (иногда называемую «meta» или «super» в Linux). В macOS это представляет клавишу Command.

<a id="entry-8aacd96823ee7d"></a>

### `shift_pressed`

Тип `bool` · Запись `set_shift_pressed` · Чтение `is_shift_pressed` · По умолчанию `false`

Состояние модификатора `Shift`.

## Дополнительные методы в дампе Windows

<a id="entry-9665fb45ce7b85"></a>

### `set_command_or_control_autoremap(enable: bool) → void`

[input_event.cpp, строка 160](../source/core/bd2f150d9c6b41.html#f19)

Записывает значение свойства `command_or_control_autoremap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8c718060b01904"></a>

### `is_command_or_control_autoremap() → bool`

[input_event.cpp, строка 181](../source/core/bd2f150d9c6b41.html#f20)

Возвращает значение свойства `command_or_control_autoremap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e63568c649371f"></a>

### `set_alt_pressed(pressed: bool) → void`

[input_event.cpp, строка 202](../source/core/bd2f150d9c6b41.html#f24)

Записывает значение свойства `alt_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ee2686526248d"></a>

### `is_alt_pressed() → bool`

[input_event.cpp, строка 207](../source/core/bd2f150d9c6b41.html#f25)

Возвращает значение свойства `alt_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3721bb2564e1b5"></a>

### `set_shift_pressed(pressed: bool) → void`

[input_event.cpp, строка 193](../source/core/bd2f150d9c6b41.html#f22)

Записывает значение свойства `shift_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8edb08b61c619a"></a>

### `is_shift_pressed() → bool`

[input_event.cpp, строка 198](../source/core/bd2f150d9c6b41.html#f23)

Возвращает значение свойства `shift_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bf2b1f45d9ddba"></a>

### `set_ctrl_pressed(pressed: bool) → void`

[input_event.cpp, строка 211](../source/core/bd2f150d9c6b41.html#f26)

Записывает значение свойства `ctrl_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c55e49eeeecbce"></a>

### `is_ctrl_pressed() → bool`

[input_event.cpp, строка 217](../source/core/bd2f150d9c6b41.html#f27)

Возвращает значение свойства `ctrl_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-47d240ea63594c"></a>

### `set_meta_pressed(pressed: bool) → void`

[input_event.cpp, строка 221](../source/core/bd2f150d9c6b41.html#f28)

Записывает значение свойства `meta_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5dc894679689b"></a>

### `is_meta_pressed() → bool`

[input_event.cpp, строка 227](../source/core/bd2f150d9c6b41.html#f29)

Возвращает значение свойства `meta_pressed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
