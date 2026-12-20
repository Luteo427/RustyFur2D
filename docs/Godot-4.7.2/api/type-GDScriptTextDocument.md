# GDScriptTextDocument

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/doc_classes/GDScriptTextDocument.xml)

Функциональность языкового сервера, связанная с документацией.

Предоставляет функциональность языкового сервера, связанную с документами.

**deprecated** 

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ce852814585bfa"></a>

### `codeLens(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 273](../source/modules/8887f7830a6c5a.html#f17)

Реализация 4.7.2 возвращает пустой Array для любого запроса CodeLens.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-8da875abf1cc27"></a>

### `colorPresentation(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 291](../source/modules/8887f7830a6c5a.html#f19)

Реализация 4.7.2 возвращает пустой Array представлений цвета.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-501e74782aeefc"></a>

### `completion(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 178](../source/modules/8887f7830a6c5a.html#f11)

Передаёт запрос обработчику lsp_completion и возвращает варианты дополнения для позиции в документе.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-d43f27211e15d2"></a>

### `declaration(params: Dictionary) → Variant`

[gdscript_text_document.cpp, строка 331](../source/modules/8887f7830a6c5a.html#f22)

Ищет объявление символа в указанной позиции. Для встроенного символа предусмотрен отдельный путь показа справки.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-cc5e32b60414cd"></a>

### `definition(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 324](../source/modules/8887f7830a6c5a.html#f21)

Ищет определения символа в позиции, переданной клиентом, и формирует список расположений.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-f74ccd080d07ac"></a>

### `didChange(params: Variant) → void`

[gdscript_text_document.cpp, строка 75](../source/modules/8887f7830a6c5a.html#f2)

Передаёт уведомление об изменении документа обработчику lsp_did_change.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-16ffa5c272966c"></a>

### `didClose(params: Variant) → void`

[gdscript_text_document.cpp, строка 79](../source/modules/8887f7830a6c5a.html#f3)

Передаёт уведомление о закрытии документа обработчику lsp_did_close.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-ac7bba5ee2a63b"></a>

### `didOpen(params: Variant) → void`

[gdscript_text_document.cpp, строка 71](../source/modules/8887f7830a6c5a.html#f1)

Передаёт уведомление об открытии документа обработчику lsp_did_open.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-1a927a29b2a2de"></a>

### `didSave(params: Variant) → void`

[gdscript_text_document.cpp, строка 95](../source/modules/8887f7830a6c5a.html#f5)

Повторно загружает исходный код сохранённого скрипта, обновляет экспортируемые свойства и инициирует обновление скрипта в редакторе. Для tool-скрипта используется специальный путь перезагрузки.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-ec1b5b24fc04c7"></a>

### `documentLink(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 277](../source/modules/8887f7830a6c5a.html#f18)

Собирает ссылки документа для LSP-клиента по указанному URI.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-6d6c3b31323fc4"></a>

### `documentSymbol(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 145](../source/modules/8887f7830a6c5a.html#f9)

Получает путь скрипта из URI и возвращает список символов документа.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-ed101c471f8135"></a>

### `foldingRange(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 269](../source/modules/8887f7830a6c5a.html#f16)

Реализация 4.7.2 возвращает пустой Array диапазонов сворачивания.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-79eb7ab2bf3d4c"></a>

### `hover(params: Dictionary) → Variant`

[gdscript_text_document.cpp, строка 295](../source/modules/8887f7830a6c5a.html#f20)

Разрешает символ в запрошенной позиции и формирует сведения, которые редактор клиента показывает при наведении.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-d814ef05fa8247"></a>

### `nativeSymbol(params: Dictionary) → Variant`

[gdscript_text_document.cpp, строка 131](../source/modules/8887f7830a6c5a.html#f8)

Пытается разрешить символ нативного класса и возвращает его представление для клиента.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-1179831c5a93de"></a>

### `prepareRename(params: Dictionary) → Variant`

[gdscript_text_document.cpp, строка 190](../source/modules/8887f7830a6c5a.html#f13)

Проверяет символ в позиции курсора перед переименованием и формирует ответ клиенту.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-29182c46af89d7"></a>

### `references(params: Dictionary) → Array`

[gdscript_text_document.cpp, строка 204](../source/modules/8887f7830a6c5a.html#f14)

Находит ссылки на запрошенный символ и возвращает их расположения.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-1c58e9b319e38a"></a>

### `rename(params: Dictionary) → Dictionary`

[gdscript_text_document.cpp, строка 182](../source/modules/8887f7830a6c5a.html#f12)

Использует позицию символа и новое имя, чтобы подготовить набор изменений для клиента.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-d0e0b14020c86b"></a>

### `resolve(params: Dictionary) → Dictionary`

[gdscript_text_document.cpp, строка 232](../source/modules/8887f7830a6c5a.html#f15)

Дополняет выбранный элемент автодополнения сведениями, которые можно получить после первоначальной выдачи списка.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-a81f92e4738f2f"></a>

### `show_native_symbol_in_editor(symbol_id: String) → void`

[gdscript_text_document.cpp, строка 388](../source/modules/8887f7830a6c5a.html#f25)

Ставит переход к справке по идентификатору символа в очередь редактора скриптов и выводит окно редактора на передний план.

**deprecated** Вместо этого используйте `ScriptEditor.goto_help`.

<a id="entry-dba6656f0b2a69"></a>

### `signatureHelp(params: Dictionary) → Variant`

[gdscript_text_document.cpp, строка 370](../source/modules/8887f7830a6c5a.html#f23)

Возвращает подсказку по сигнатуре для позиции вызова, указанной в запросе клиента.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

<a id="entry-e86f7b582af89f"></a>

### `willSaveWaitUntil(params: Variant) → void`

[gdscript_text_document.cpp, строка 83](../source/modules/8887f7830a6c5a.html#f4)

Разрешает путь документа и очищает справку редактора для найденного ресурса Script перед сохранением.

**deprecated** Прямой доступ к конечным точкам LSP может привести к нежелательным побочным эффектам. Подключайтесь к серверу по протоколу TCP, как обычный клиент языкового сервера.

## Реализация в исходниках

- [modules/gdscript/language_server/gdscript_text_document.cpp](../source/modules/8887f7830a6c5a.html)
