# GDScriptLanguageProtocol

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [JSONRPC](type-JSONRPC.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/doc_classes/GDScriptLanguageProtocol.xml)

Языковой сервер GDScript.

Предоставляет доступ к определенным функциям, реализованным в языковом сервере.
**Примечание:** Этот класс не является клиентом языкового сервера, который можно использовать для доступа к функциональности LSP. Он предоставляет доступ только к ограниченному набору функций, реализованных на той же технической основе, что и языковой сервер.

**experimental** 

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-e9a5f27052c39e"></a>

### `get_text_document() → GDScriptTextDocument`

[gdscript_language_protocol.h, строка 133](../source/modules/71fd4a7dd18d11.html#f2)

Возвращает экземпляр [GDScriptTextDocument](type-GDScriptTextDocument.md) языкового сервера.

**deprecated** [GDScriptTextDocument](type-GDScriptTextDocument.md) устарел.

<a id="entry-b6ee6d41d3d783"></a>

### `get_workspace() → GDScriptWorkspace`

[gdscript_language_protocol.h, строка 132](../source/modules/71fd4a7dd18d11.html#f1)

Возвращает экземпляр [GDScriptWorkspace](type-GDScriptWorkspace.md) языкового сервера.

<a id="entry-083a212ebe59ea"></a>

### `initialize(params: Dictionary) → Variant`

[gdscript_language_protocol.cpp, строка 212](../source/modules/864a20c71ea74b.html#f10)

Обрабатывает начальный запрос LSP, сопоставляет рабочую область клиента с проектом и возвращает поддерживаемые сервером возможности.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-b90e858345933b"></a>

### `initialized(params: Variant) → void`

[gdscript_language_protocol.cpp, строка 282](../source/modules/864a20c71ea74b.html#f11)

Обрабатывает подтверждение инициализации клиента и формирует сведения о встроенных классах Godot для расширений протокола.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-cf762d65de5c15"></a>

### `is_initialized() → bool`

[gdscript_language_protocol.h, строка 136](../source/modules/71fd4a7dd18d11.html#f4)

Модификаторы `const`

Возвращает `true`, если языковой сервер был инициализирован клиентом языкового сервера, `false` в противном случае.

<a id="entry-2db7c07ce22fe8"></a>

### `is_smart_resolve_enabled() → bool`

[gdscript_language_protocol.cpp, строка 399](../source/modules/864a20c71ea74b.html#f17)

Модификаторы `const`

Возвращает `true`, если языковой сервер предоставляет функцию интеллектуального разрешения имен, `false` в противном случае. Эту функцию можно настроить в параметрах редактора.

<a id="entry-d000b233c545f8"></a>

### `notify_client(method: String, params: Variant = null, client_id: int = -1) → void`

[gdscript_language_protocol.cpp, строка 358](../source/modules/864a20c71ea74b.html#f15)

Формирует уведомление протокола с именем операции и параметрами для клиента языкового сервера.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

<a id="entry-7416958f4a3769"></a>

### `on_client_connected() → int`

[gdscript_language_protocol.cpp, строка 142](../source/modules/864a20c71ea74b.html#f3)

Перечисление результата `Error`

Обрабатывает подключение клиента к языковому серверу.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

<a id="entry-5ee255f935bc6f"></a>

### `on_client_disconnected(client_id: int) → void`

[gdscript_language_protocol.cpp, строка 153](../source/modules/864a20c71ea74b.html#f4)

Обрабатывает завершение соединения клиента с языковым сервером.

**deprecated** Может привести к нежелательным побочным эффектам для подключенных клиентов.

## Реализация в исходниках

- [modules/gdscript/language_server/gdscript_language_protocol.cpp](../source/modules/864a20c71ea74b.html)
- [modules/gdscript/language_server/gdscript_language_protocol.h](../source/modules/71fd4a7dd18d11.html)
