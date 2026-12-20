# EditorDebuggerPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorDebuggerPlugin.xml)

Базовый класс для реализации плагинов отладчика.

[EditorDebuggerPlugin](type-EditorDebuggerPlugin.md) предоставляет функции, связанные с редакторской стороной отладчика.
Для взаимодействия с отладчиком экземпляр этого класса должен быть добавлен в редактор с помощью `EditorPlugin.add_debugger_plugin`.
После добавления обратный вызов `_setup_session` будет вызываться для каждого [EditorDebuggerSession](type-EditorDebuggerSession.md), доступного плагину, и при создании новых (сеансы могут быть неактивны на этом этапе).
Вы можете получить доступные [EditorDebuggerSession](type-EditorDebuggerSession.md) с помощью `get_sessions` или получить определенный с помощью `get_session`.



```gdscript
@tool
extends EditorPlugin

class ExampleEditorDebugger extends EditorDebuggerPlugin:

	func _has_capture(capture):
		# Верните true, если вы хотите обрабатывать сообщения с префиксом «my_plugin:».
		return capture == "my_plugin"

	func _capture(message, data, session_id):
		if message == "my_plugin:ping":
			get_session(session_id).send_message("my_plugin:echo", data)
			return true
		return false

	func _setup_session(session_id):
		# Добавьте новую вкладку в пользовательский интерфейс сеанса отладчика, содержащую метку.
		var label = Label.new()
		label.name = "Example plugin" # Will be used as the tab title.
		label.text = "Example plugin"
		var session = get_session(session_id)
		# Прослушивает сигналы начала и окончания сеанса.
		session.started.connect(func (): print("Session started"))
		session.stopped.connect(func (): print("Session stopped"))
		session.add_session_tab(label)

var debugger = ExampleEditorDebugger.new()

func _enter_tree():
	add_debugger_plugin(debugger)

func _exit_tree():
	remove_debugger_plugin(debugger)
```



Для подключения на стороне запущенной игры используйте синглтон [EngineDebugger](type-EngineDebugger.md):



```gdscript
extends Node

func _ready():
	EngineDebugger.register_message_capture("my_plugin", _capture)
	EngineDebugger.send_message("my_plugin:ping", ["test"])

func _capture(message, data):
	# Обратите внимание, что префикс «my_plugin:» здесь не используется.
	if message == "echo":
		prints("Echo received:", data)
		return true
	return false
```



**Примечание:** Во время работы игры `@GlobalScope.print` и подобные функции, *вызываемые в редакторе*, ничего не печатают, в журнале вывода печатаются только игровые сообщения.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-47170d14ddcdf8"></a>

### `_breakpoint_set_in_tree(script: Script, line: int, enabled: bool) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы получать уведомления при установке точки останова в редакторе.

<a id="entry-54de6eab4a9cf8"></a>

### `_breakpoints_cleared_in_tree() → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы получать уведомления об очистке всех точек останова в редакторе.

<a id="entry-a23d15182c27b6"></a>

### `_capture(message: String, data: Array, session_id: int) → bool`

Модификаторы `virtual`

Переопределите этот метод для обработки входящих сообщений. `session_id` — это идентификатор [EditorDebuggerSession](type-EditorDebuggerSession.md), который получил `message`. Используйте `get_session` для извлечения сеанса. Этот метод должен возвращать `true`, если сообщение распознано.

<a id="entry-5eb5bbfcf2d138"></a>

### `_goto_script_line(script: Script, line: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы получать уведомления при щелчке по строке точки останова на панели точек останова отладчика.

<a id="entry-dcab0167151388"></a>

### `_has_capture(capture: String) → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы включить получение сообщений от отладчика. Если `capture` — это "my_message", то сообщения, начинающиеся с "my_message:", будут переданы методу `_capture`.

<a id="entry-7b80c7d2ed59d5"></a>

### `_setup_session(session_id: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы получать уведомления всякий раз, когда создается новый [EditorDebuggerSession](type-EditorDebuggerSession.md). Обратите внимание, что сеанс может быть неактивен на этом этапе.

<a id="entry-59652d9f8958a2"></a>

### `get_session(id: int) → EditorDebuggerSession`

[editor_debugger_plugin.cpp, строка 160](../source/editor/73f2735a26796e.html#f19)

Возвращает [EditorDebuggerSession](type-EditorDebuggerSession.md) с указанным `id`.

<a id="entry-69c72312bb6179"></a>

### `get_sessions() → Array`

[editor_debugger_plugin.cpp, строка 165](../source/editor/73f2735a26796e.html#f20)

Возвращает массив [EditorDebuggerSession](type-EditorDebuggerSession.md), в настоящее время доступный этому плагину отладчика.
**Примечание:** Сеансы в массиве могут быть неактивны, проверьте их состояние с помощью `EditorDebuggerSession.is_active`.

## Реализация в исходниках

- [editor/debugger/editor_debugger_plugin.cpp](../source/editor/73f2735a26796e.html)
