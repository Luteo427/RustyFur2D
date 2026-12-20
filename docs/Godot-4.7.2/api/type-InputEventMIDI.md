# InputEventMIDI

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [InputEvent](type-InputEvent.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputEventMIDI.xml)

Представляет MIDI-сообщение от MIDI-устройства, например музыкальной клавиатуры.

InputEventMIDI хранит информацию о сообщениях с [MIDI](https://en.wikipedia.org/wiki/MIDI) (Musical Instrument Digital Interface) устройств. К ним могут относиться музыкальные клавиатуры, синтезаторы и драм-машины.
MIDI-сообщения могут быть получены через 5-контактный разъем MIDI или через USB. Если ваше устройство поддерживает оба варианта, обязательно проверьте настройки на устройстве, чтобы узнать, какой выход оно использует.
По умолчанию Godot не обнаруживает устройства MIDI. Сначала вам нужно вызвать `OS.open_midi_inputs`. Вы можете проверить, какие устройства обнаружены, с помощью `OS.get_connected_midi_inputs` и закрыть соединение с помощью `OS.close_midi_inputs`.



```gdscript
func _ready():
	OS.open_midi_inputs()
	print(OS.get_connected_midi_inputs())

func _input(input_event):
	if input_event is InputEventMIDI:
		_print_midi_info(input_event)

func _print_midi_info(midi_event):
	print(midi_event)
	print("Channel ", midi_event.channel)
	print("Message ", midi_event.message)
	print("Pitch ", midi_event.pitch)
	print("Velocity ", midi_event.velocity)
	print("Instrument ", midi_event.instrument)
	print("Pressure ", midi_event.pressure)
	print("Controller number: ", midi_event.controller_number)
	print("Controller value: ", midi_event.controller_value)
```




```csharp
public override void _Ready()
{
	OS.OpenMidiInputs();
	GD.Print(OS.GetConnectedMidiInputs());
}

public override void _Input(InputEvent inputEvent)
{
	if (inputEvent is InputEventMidi midiEvent)
	{
		PrintMIDIInfo(midiEvent);
	}
}

private void PrintMIDIInfo(InputEventMidi midiEvent)
{
	GD.Print(midiEvent);
	GD.Print($"Channel {midiEvent.Channel}");
	GD.Print($"Message {midiEvent.Message}");
	GD.Print($"Pitch {midiEvent.Pitch}");
	GD.Print($"Velocity {midiEvent.Velocity}");
	GD.Print($"Instrument {midiEvent.Instrument}");
	GD.Print($"Pressure {midiEvent.Pressure}");
	GD.Print($"Controller number: {midiEvent.ControllerNumber}");
	GD.Print($"Controller value: {midiEvent.ControllerValue}");
}
```



**Примечание:** Godot не поддерживает вывод MIDI, поэтому нет способа отправлять сообщения MIDI из Godot. Поддерживается только ввод MIDI.
**Примечание:** На веб-платформе использование ввода MIDI требует предварительного предоставления разрешения браузеру. Этот запрос разрешения выполняется при вызове `OS.open_midi_inputs`. Ввод MIDI не будет работать, пока пользователь не примет запрос разрешения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [MIDI Message Status Byte List](https://www.midi.org/specifications-old/item/table-2-expanded-messages-list-status-bytes)
- [Wikipedia General MIDI Instrument List](https://en.wikipedia.org/wiki/General_MIDI#Program_change_events)
- [Wikipedia Piano Key Frequencies List](https://en.wikipedia.org/wiki/Piano_key_frequencies#List)

## Свойства

<a id="entry-67f29ff47166a4"></a>

### `channel`

Тип `int` · Запись `set_channel` · Чтение `get_channel` · По умолчанию `0`

MIDI-канал этого сообщения, диапазон от `0` до `15`. MIDI-канал `9` зарезервирован для ударных инструментов.

<a id="entry-462906e2a74126"></a>

### `controller_number`

Тип `int` · Запись `set_controller_number` · Чтение `get_controller_number` · По умолчанию `0`

Уникальный номер контроллера, если `message` — `MIDI_MESSAGE_CONTROL_CHANGE`, в противном случае это `0`. Это значение можно использовать для идентификации ползунков громкости, баланса и панорамирования, а также переключателей и педалей на MIDI-устройстве. Небольшой список см. в [General MIDI specification](https://en.wikipedia.org/wiki/General_MIDI#Controller_events).

<a id="entry-d3c9fd91c63fb5"></a>

### `controller_value`

Тип `int` · Запись `set_controller_value` · Чтение `get_controller_value` · По умолчанию `0`

Значение, применяемое к контроллеру. Если `message` — это `MIDI_MESSAGE_CONTROL_CHANGE`, это значение варьируется от `0` до `127`, в противном случае это `0`. См. также `controller_value`.

<a id="entry-206ada40f65235"></a>

### `instrument`

Тип `int` · Запись `set_instrument` · Чтение `get_instrument` · По умолчанию `0`

Инструмент (также называемый *program* или *preset*), используемый в этом MIDI-сообщении. Это значение варьируется от `0` до `127`.
Чтобы узнать, что означает каждое значение, обратитесь к [списку инструментов General MIDI](https://en.wikipedia.org/wiki/General_MIDI#Program_change_events). Имейте в виду, что список смещен на 1, поскольку он не начинается с 0. Значение `0` соответствует акустическому роялю (grand piano).

<a id="entry-5453cc811cae40"></a>

### `message`

Тип `int` · Запись `set_message` · Чтение `get_message` · Перечисление `MIDIMessage` · По умолчанию `0`

Представляет тип сообщения MIDI (см. перечисление `MIDIMessage`).
Для получения дополнительной информации см. [таблицу байтов состояния сообщения MIDI](https://www.midi.org/specifications-old/item/table-2-expanded-messages-list-status-bytes).

<a id="entry-7ed37af334bf25"></a>

### `pitch`

Тип `int` · Запись `set_pitch` · Чтение `get_pitch` · По умолчанию `0`

Номер индекса высоты тона этого MIDI-сообщения. Это значение варьируется от `0` до `127`.
На фортепиано **middle C** — это `60`, за которым следует **C-sharp** (`61`), затем **D** (`62`) и т. д. Каждая октава разделена на смещения по 12. См. столбец «MIDI note number» в [таблице частот клавиш фортепиано](https://en.wikipedia.org/wiki/Piano_key_frequencies) полный список.

<a id="entry-79b722b0976233"></a>

### `pressure`

Тип `int` · Запись `set_pressure` · Чтение `get_pressure` · По умолчанию `0`

Сила нажатия клавиши. Это значение варьируется от `0` до `127`.
**Примечание:** Для многих устройств это значение всегда равно `0`. Другие устройства, такие как музыкальные клавиатуры, могут имитировать давление, изменяя `velocity` вместо этого.

<a id="entry-375e60fdcde7d1"></a>

### `velocity`

Тип `int` · Запись `set_velocity` · Чтение `get_velocity` · По умолчанию `0`

Скорость сообщения MIDI. Это значение находится в диапазоне от `0` до `127`. Для музыкальной клавиатуры это соответствует тому, как быстро была нажата клавиша, и на практике редко превышает `110`.
**Примечание:** Некоторые устройства MIDI могут отправлять сообщение `MIDI_MESSAGE_NOTE_ON` со скоростью `0` и ожидать, что оно будет обработано так же, как сообщение `MIDI_MESSAGE_NOTE_OFF`. При необходимости это можно обработать несколькими строками кода:


```
func _input(event):
	if event is InputEventMIDI:
		if event.message == MIDI_MESSAGE_NOTE_ON and event.velocity > 0:
			print("Note pressed!")
```

## Дополнительные методы в дампе Windows

<a id="entry-70b4f44ac21401"></a>

### `set_channel(channel: int) → void`

[input_event.cpp, строка 1800](../source/core/bd2f150d9c6b41.html#f188)

Записывает значение свойства `channel`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-255bac3d4508fc"></a>

### `get_channel() → int`

[input_event.cpp, строка 1804](../source/core/bd2f150d9c6b41.html#f189)

Возвращает значение свойства `channel`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f5dc39108bb242"></a>

### `set_message(message: enum::MIDIMessage) → void`

[input_event.cpp, строка 1808](../source/core/bd2f150d9c6b41.html#f190)

Записывает значение свойства `message`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1275ec5ce6f6b4"></a>

### `get_message() → enum::MIDIMessage`

[input_event.cpp, строка 1812](../source/core/bd2f150d9c6b41.html#f191)

Возвращает значение свойства `message`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ee25512809fbc6"></a>

### `set_pitch(pitch: int) → void`

[input_event.cpp, строка 1816](../source/core/bd2f150d9c6b41.html#f192)

Записывает значение свойства `pitch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-659f229de1312a"></a>

### `get_pitch() → int`

[input_event.cpp, строка 1820](../source/core/bd2f150d9c6b41.html#f193)

Возвращает значение свойства `pitch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1840ef3a61edf5"></a>

### `set_velocity(velocity: int) → void`

[input_event.cpp, строка 1824](../source/core/bd2f150d9c6b41.html#f194)

Записывает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-657b30898756f9"></a>

### `get_velocity() → int`

[input_event.cpp, строка 1828](../source/core/bd2f150d9c6b41.html#f195)

Возвращает значение свойства `velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b751c6c9728e12"></a>

### `set_instrument(instrument: int) → void`

[input_event.cpp, строка 1832](../source/core/bd2f150d9c6b41.html#f196)

Записывает значение свойства `instrument`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0ad3c7851b7abf"></a>

### `get_instrument() → int`

[input_event.cpp, строка 1836](../source/core/bd2f150d9c6b41.html#f197)

Возвращает значение свойства `instrument`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a713285205ee5f"></a>

### `set_pressure(pressure: int) → void`

[input_event.cpp, строка 1840](../source/core/bd2f150d9c6b41.html#f198)

Записывает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70e35c837ab47a"></a>

### `get_pressure() → int`

[input_event.cpp, строка 1844](../source/core/bd2f150d9c6b41.html#f199)

Возвращает значение свойства `pressure`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dfe4db4e52d608"></a>

### `set_controller_number(controller_number: int) → void`

[input_event.cpp, строка 1848](../source/core/bd2f150d9c6b41.html#f200)

Записывает значение свойства `controller_number`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-acad568d6bb6c8"></a>

### `get_controller_number() → int`

[input_event.cpp, строка 1852](../source/core/bd2f150d9c6b41.html#f201)

Возвращает значение свойства `controller_number`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c108bdfe1ed85"></a>

### `set_controller_value(controller_value: int) → void`

[input_event.cpp, строка 1856](../source/core/bd2f150d9c6b41.html#f202)

Записывает значение свойства `controller_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e8d68877f7bba8"></a>

### `get_controller_value() → int`

[input_event.cpp, строка 1860](../source/core/bd2f150d9c6b41.html#f203)

Возвращает значение свойства `controller_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/input/input_event.cpp](../source/core/bd2f150d9c6b41.html)
- [core/input/input_event.h](../source/core/a202bf85a65f84.html)
