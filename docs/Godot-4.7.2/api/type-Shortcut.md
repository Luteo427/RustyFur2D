# Shortcut

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Shortcut.xml)

Сочетание клавиш для привязки ввода.

Сочетания клавиш (также известные как горячие клавиши) — это контейнеры ресурсов [InputEvent](type-InputEvent.md). Они обычно используются для взаимодействия с элементом [Control](type-Control.md) из [InputEvent](type-InputEvent.md).
Один ярлык может содержать несколько ресурсов [InputEvent](type-InputEvent.md), что позволяет запускать одно действие с несколькими различными входами.
**Пример:** Захватите сочетание клавиш `Ctrl + S` с помощью ресурса [Shortcut](type-Shortcut.md):



```gdscript
extends Node

var save_shortcut = Shortcut.new()
func _ready():
	var key_event = InputEventKey.new()
	key_event.keycode = KEY_S
	key_event.ctrl_pressed = true
	key_event.command_or_control_autoremap = true # Заменяет Ctrl на Command на Mac.
	save_shortcut.events = [key_event]

func _input(event):
	if save_shortcut.matches_event(event) and event.is_pressed() and not event.is_echo():
		print("Save shortcut pressed!")
		get_viewport().set_input_as_handled()
```




```csharp
using Godot;

public partial class MyNode : Node
{
	private readonly Shortcut _saveShortcut = new Shortcut();

	public override void _Ready()
	{
		InputEventKey keyEvent = new InputEventKey
		{
			Keycode = Key.S,
			CtrlPressed = true,
			CommandOrControlAutoremap = true, // Заменяет Ctrl на Command на Mac.
		};

		_saveShortcut.Events = [keyEvent];
	}

	public override void _Input(InputEvent @event)
	{
		if (@event is InputEventKey keyEvent &&
			_saveShortcut.MatchesEvent(@event) &&
			keyEvent.Pressed && !keyEvent.Echo)
		{
			GD.Print("Save shortcut pressed!");
			GetViewport().SetInputAsHandled();
		}
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7230107cc07c27"></a>

### `get_as_text() → String`

[shortcut.cpp, строка 78](../source/core/eae6aa2a3a1067.html#f4)

Модификаторы `const`

Возвращает первое допустимое [InputEvent](type-InputEvent.md) сочетания клавиш в виде [String](type-String.md).

<a id="entry-172f8a9cfafcd4"></a>

### `has_valid_event() → bool`

[shortcut.cpp, строка 101](../source/core/eae6aa2a3a1067.html#f6)

Модификаторы `const`

Возвращает, содержит ли `events` допустимое [InputEvent](type-InputEvent.md).

<a id="entry-ebe9c03e192849"></a>

### `matches_event(event: InputEvent) → bool`

[shortcut.cpp, строка 57](../source/core/eae6aa2a3a1067.html#f3)

Модификаторы `const`

Возвращает, равен ли [InputEvent](type-InputEvent.md) в `events` этому `event`. Для сравнения событий используется `InputEvent.is_match`.

## Свойства

<a id="entry-68bc284ed2eed1"></a>

### `events`

Тип `Array` · Запись `set_events` · Чтение `get_events` · По умолчанию `[]`

Массив [InputEvent](type-InputEvent.md) ярлыка.
Обычно используемый [InputEvent](type-InputEvent.md) — это [InputEventKey](type-InputEventKey.md), хотя это может быть любой [InputEvent](type-InputEvent.md), включая [InputEventAction](type-InputEventAction.md).

## Дополнительные методы в дампе Windows

<a id="entry-c82728cd9ce7b2"></a>

### `set_events(events: Array) → void`

[shortcut.cpp, строка 35](../source/core/eae6aa2a3a1067.html#f0)

Записывает значение свойства `events`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7f2de816f88fb2"></a>

### `get_events() → Array`

[shortcut.cpp, строка 53](../source/core/eae6aa2a3a1067.html#f2)

Возвращает значение свойства `events`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/shortcut.cpp](../source/core/eae6aa2a3a1067.html)
