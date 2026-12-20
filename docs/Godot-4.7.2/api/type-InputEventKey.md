# InputEventKey

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEventWithModifiers](type-InputEventWithModifiers.md) → [InputEventFromWindow](type-InputEventFromWindow.md) → [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventKey.xml)

Представляет собой нажатие или отпускание клавиши на клавиатуре.

Событие ввода для клавиш на клавиатуре. Поддерживает нажатия клавиш, отпускания клавиш и события `echo`. Его также можно получить в `Node._unhandled_key_input`.
**Примечание:** События, полученные с клавиатуры, обычно имеют все установленные свойства. Сопоставления событий должны иметь только один из `keycode`, `physical_keycode` или `unicode`.
При сравнении событий свойства проверяются в следующем приоритете - `keycode`, `physical_keycode` и `unicode`. События с первым совпадающим значением будут считаться равными.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using InputEvent](../manual/tutorials/inputs/inputevent.html)

## Методы

<a id="entry-f851325925b0e0"></a>

### `as_text_key_label() → String`

[input_event.cpp, строка 440](../source/core/bd2f150d9c6b41.html#f54)

Модификаторы `const`

Возвращает [String](type-String.md)-представление `key_label` события и модификаторов.

<a id="entry-fa7e0ebd69270f"></a>

### `as_text_keycode() → String`

[input_event.cpp, строка 423](../source/core/bd2f150d9c6b41.html#f53)

Модификаторы `const`

Возвращает [String](type-String.md) представление `keycode` и модификаторов события.

<a id="entry-cdf0b7c800038b"></a>

### `as_text_location() → String`

[input_event.cpp, строка 457](../source/core/bd2f150d9c6b41.html#f55)

Модификаторы `const`

Возвращает [String](type-String.md) представление `location` события. Это будет пустая строка, если событие не относится к конкретному местоположению.

<a id="entry-e700381871a619"></a>

### `as_text_physical_keycode() → String`

[input_event.cpp, строка 406](../source/core/bd2f150d9c6b41.html#f52)

Модификаторы `const`

Возвращает [String](type-String.md)-представление `physical_keycode` события и модификаторов.

<a id="entry-891df464a11c11"></a>

### `get_key_label_with_modifiers() → int`

[input_event.cpp, строка 402](../source/core/bd2f150d9c6b41.html#f51)

Модификаторы `const`

Перечисление результата `Key`

Возвращает локализованную метку клавиши в сочетании с модификаторами, такими как `Shift` или `Alt`. См. также [InputEventWithModifiers](type-InputEventWithModifiers.md).
Чтобы получить понятное человеку представление [InputEventKey](type-InputEventKey.md) с модификаторами, используйте `OS.get_keycode_string(event.get_key_label_with_modifiers())`, где `event` — это [InputEventKey](type-InputEventKey.md).

<a id="entry-b252bdf6e76716"></a>

### `get_keycode_with_modifiers() → int`

[input_event.cpp, строка 394](../source/core/bd2f150d9c6b41.html#f49)

Модификаторы `const`

Перечисление результата `Key`

Возвращает латинский код клавиши в сочетании с модификаторами, такими как `Shift` или `Alt`. См. также [InputEventWithModifiers](type-InputEventWithModifiers.md).
Чтобы получить понятное человеку представление [InputEventKey](type-InputEventKey.md) с модификаторами, используйте `OS.get_keycode_string(event.get_keycode_with_modifiers())`, где `event` — это [InputEventKey](type-InputEventKey.md).

<a id="entry-56845004d7f922"></a>

### `get_physical_keycode_with_modifiers() → int`

[input_event.cpp, строка 398](../source/core/bd2f150d9c6b41.html#f50)

Модификаторы `const`

Перечисление результата `Key`

Возвращает физический код клавиши в сочетании с модификаторами, такими как `Shift` или `Alt`. См. также [InputEventWithModifiers](type-InputEventWithModifiers.md).
Чтобы получить понятное человеку представление [InputEventKey](type-InputEventKey.md) с модификаторами, используйте `OS.get_keycode_string(event.get_physical_keycode_with_modifiers())`, где `event` — это [InputEventKey](type-InputEventKey.md).

## Свойства

<a id="entry-51384c051d0634"></a>

### `echo`

Тип `bool` · Запись `set_echo` · Чтение `is_echo` · По умолчанию `false` · keywords `repeat`

Если `true`, клавиша уже была нажата до этого события. Событие эха — это повторяющееся событие клавиши, отправляемое, когда пользователь удерживает клавишу.
**Примечание:** Скорость отправки событий эха обычно составляет около 20 событий в секунду (после удержания клавиши примерно полсекунды). Однако пользователь может изменить задержку/скорость повтора клавиши или полностью отключить ее в настройках операционной системы. Чтобы убедиться, что ваш проект работает правильно во всех конфигурациях, не предполагайте, что у пользователя есть определенная конфигурация повтора клавиши в поведении вашего проекта.

<a id="entry-6439e21a8d1b68"></a>

### `key_label`

Тип `int` · Запись `set_key_label` · Чтение `get_key_label` · Перечисление `Key` · По умолчанию `0`

Представляет локализованную метку, напечатанную на клавише в текущей раскладке клавиатуры, которая соответствует одной из констант `Key` или любому допустимому символу Unicode. Метки клавиш предназначены для подсказок при нажатии клавиш.
Для раскладок клавиатуры с одной меткой на клавише это эквивалентно `keycode`.
Чтобы получить удобочитаемое представление [InputEventKey](type-InputEventKey.md), используйте `OS.get_keycode_string(event.key_label)`, где `event` — это [InputEventKey](type-InputEventKey.md).


```
+-----+ +-----+
| Q   | | Q   | - "Q" - keycode
|   Й | |  ض | - "Й" and "ض" - key_label
+-----+ +-----+
```

<a id="entry-745d5344fbfd2e"></a>

### `keycode`

Тип `int` · Запись `set_keycode` · Чтение `get_keycode` · Перечисление `Key` · По умолчанию `0`

Латинская метка, напечатанная на клавише в текущей раскладке клавиатуры, соответствует одной из констант `Key`. Коды клавиш предназначены для сочетаний клавиш, выражаемых с помощью стандартной латинской клавиатуры, например, `Ctrl + S` для сочетания клавиш «Сохранить».
Чтобы получить удобочитаемое представление [InputEventKey](type-InputEventKey.md), используйте `OS.get_keycode_string(event.keycode)`, где `event` — это [InputEventKey](type-InputEventKey.md).


```
+-----+ +-----+
| Q   | | Q   | - "Q" - keycode
|   Й | |  ض | - "Й" and "ض" - key_label
+-----+ +-----+
```

<a id="entry-3be648fddac0c0"></a>

### `location`

Тип `int` · Запись `set_location` · Чтение `get_location` · Перечисление `KeyLocation` · По умолчанию `0`

Обозначает расположение клавиши, которая имеет как левую, так и правую версии, например `Shift` или `Alt`.

<a id="entry-4ca104583f368a"></a>

### `physical_keycode`

Тип `int` · Запись `set_physical_keycode` · Чтение `get_physical_keycode` · Перечисление `Key` · По умолчанию `0`

Представляет физическое местоположение клавиши на 101/102-клавишной американской клавиатуре QWERTY, соответствующее одной из констант `Key`. Физические коды клавиш, предназначенные для игрового ввода, например, для перемещения с помощью WASD, где важно только местоположение клавиш.
Для получения удобочитаемого представления [InputEventKey](type-InputEventKey.md) используйте `OS.get_keycode_string` в сочетании с `DisplayServer.keyboard_get_keycode_from_physical` или `DisplayServer.keyboard_get_label_from_physical`:



```gdscript
func _input(event):
	if event is InputEventKey:
		var keycode = DisplayServer.keyboard_get_keycode_from_physical(event.physical_keycode)
		var label = DisplayServer.keyboard_get_label_from_physical(event.physical_keycode)
		print(OS.get_keycode_string(keycode))
		print(OS.get_keycode_string(label))
```




```csharp
public override void _Input(InputEvent @event)
{
	if (@event is InputEventKey inputEventKey)
	{
		var keycode = DisplayServer.KeyboardGetKeycodeFromPhysical(inputEventKey.PhysicalKeycode);
		var label = DisplayServer.KeyboardGetLabelFromPhysical(inputEventKey.PhysicalKeycode);
		GD.Print(OS.GetKeycodeString(keycode));
		GD.Print(OS.GetKeycodeString(label));
	}
}
```

<a id="entry-f689db92680c6c"></a>

### `pressed`

Тип `bool` · Запись `set_pressed` · Чтение `is_pressed` · По умолчанию `false`

Если `true`, состояние клавиши нажато. Если `false`, состояние клавиши отпущено.

<a id="entry-dafc670ee68360"></a>

### `unicode`

Тип `int` · Запись `set_unicode` · Чтение `get_unicode` · По умолчанию `0`

Основной код символа Unicode (если применимо), сдвинутый клавишами-модификаторами. Коды символов Unicode для составных символов и сложных шрифтов могут быть недоступны, если не активен режим ввода IME. См. `Window.set_ime_active` для получения дополнительной информации. Коды символов Unicode предназначены для ввода текста.
**Примечание:** Это свойство устанавливается движком только для события нажатия. Если событие отправляется IME или виртуальной клавиатурой, соответствующее событие отпускания клавиши не отправляется.

## Дополнительные методы в дампе Windows

<a id="entry-4ccc02c538a989"></a>

### `set_pressed(pressed: bool) → void`

[input_event.cpp, строка 335](../source/core/bd2f150d9c6b41.html#f36)

Записывает значение свойства `pressed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e735a456403c24"></a>

### `set_keycode(keycode: enum::Key) → void`

[input_event.cpp, строка 340](../source/core/bd2f150d9c6b41.html#f37)

Записывает значение свойства `keycode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2bae860c1ae275"></a>

### `get_keycode() → enum::Key`

[input_event.cpp, строка 345](../source/core/bd2f150d9c6b41.html#f38)

Возвращает значение свойства `keycode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-de7686830a3681"></a>

### `set_physical_keycode(physical_keycode: enum::Key) → void`

[input_event.cpp, строка 358](../source/core/bd2f150d9c6b41.html#f41)

Записывает значение свойства `physical_keycode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f7b5a58b5c452f"></a>

### `get_physical_keycode() → enum::Key`

[input_event.cpp, строка 363](../source/core/bd2f150d9c6b41.html#f42)

Возвращает значение свойства `physical_keycode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4d5d39fa06eab6"></a>

### `set_key_label(key_label: enum::Key) → void`

[input_event.cpp, строка 349](../source/core/bd2f150d9c6b41.html#f39)

Записывает значение свойства `key_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bf2b51dc00382"></a>

### `get_key_label() → enum::Key`

[input_event.cpp, строка 354](../source/core/bd2f150d9c6b41.html#f40)

Возвращает значение свойства `key_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dbe33d322519e0"></a>

### `set_unicode(unicode: int) → void`

[input_event.cpp, строка 367](../source/core/bd2f150d9c6b41.html#f43)

Записывает значение свойства `unicode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c3d1ee3b430804"></a>

### `get_unicode() → int`

[input_event.cpp, строка 372](../source/core/bd2f150d9c6b41.html#f44)

Возвращает значение свойства `unicode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6671a6df0df9d0"></a>

### `set_location(location: enum::KeyLocation) → void`

[input_event.cpp, строка 376](../source/core/bd2f150d9c6b41.html#f45)

Записывает значение свойства `location`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a2f805e39a897"></a>

### `get_location() → enum::KeyLocation`

[input_event.cpp, строка 381](../source/core/bd2f150d9c6b41.html#f46)

Возвращает значение свойства `location`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e303cf8b2df893"></a>

### `set_echo(echo: bool) → void`

[input_event.cpp, строка 385](../source/core/bd2f150d9c6b41.html#f47)

Записывает значение свойства `echo`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
