# XMLParser

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XMLParser.xml)

Предоставляет низкоуровневый интерфейс для создания парсеров XML-файлов.

Предоставляет низкоуровневый интерфейс для создания парсеров для файлов [XML](https://en.wikipedia.org/wiki/XML). Этот класс может служить основой для создания пользовательских парсеров XML.
Для парсинга XML необходимо открыть файл с помощью метода `open` или буфер с помощью метода `open_buffer`. Затем необходимо вызвать метод `read` для парсинга следующих узлов. Большинство методов учитывают текущий парсерируемый узел.
Вот пример использования [XMLParser](type-XMLParser.md) для парсинга файла SVG (который основан на XML), выводя каждый элемент и его атрибуты в виде словаря:



```gdscript
var parser = XMLParser.new()
parser.open("path/to/file.svg")
while parser.read() != ERR_FILE_EOF:
	if parser.get_node_type() == XMLParser.NODE_ELEMENT:
		var node_name = parser.get_node_name()
		var attributes_dict = {}
		for idx in range(parser.get_attribute_count()):
			attributes_dict[parser.get_attribute_name(idx)] = parser.get_attribute_value(idx)
		print("Элемент ", node_name, " имеет следующие атрибуты: ", attributes_dict)
```




```csharp
var parser = new XmlParser();
parser.Open("path/to/file.svg");
while (parser.Read() != Error.FileEof)
{
	if (parser.GetNodeType() == XmlParser.NodeType.Element)
	{
		var nodeName = parser.GetNodeName();
		var attributesDict = new Godot.Collections.Dictionary();
		for (int idx = 0; idx < parser.GetAttributeCount(); idx++)
		{
			attributesDict[parser.GetAttributeName(idx)] = parser.GetAttributeValue(idx);
		}
		GD.Print($"Элемент {nodeName} имеет следующие атрибуты: {attributesDict}");
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-6c1c619e5c6b05"></a>

### `get_attribute_count() → int`

[xml_parser.cpp, строка 401](../source/core/963cac694e732e.html#f15)

Модификаторы `const`

Возвращает количество атрибутов в текущем анализируемом элементе.
**Примечание:** Если этот метод используется, когда текущий анализируемый узел не является `NODE_ELEMENT` или `NODE_ELEMENT_END`, это количество не будет обновлено и по-прежнему будет отражать последний элемент.

<a id="entry-8952a78e1d479d"></a>

### `get_attribute_name(idx: int) → String`

[xml_parser.cpp, строка 405](../source/core/963cac694e732e.html#f16)

Модификаторы `const`

Возвращает имя атрибута текущего анализируемого элемента, заданного индексом `idx`.

<a id="entry-b887a7683ef5cb"></a>

### `get_attribute_value(idx: int) → String`

[xml_parser.cpp, строка 410](../source/core/963cac694e732e.html#f17)

Модификаторы `const`

Возвращает значение атрибута текущего анализируемого элемента, указанного индексом `idx`.

<a id="entry-6c0628e31cec8e"></a>

### `get_current_line() → int`

[xml_parser.cpp, строка 550](../source/core/963cac694e732e.html#f27)

Модификаторы `const`

Возвращает текущую строку в проанализированном файле, начиная с 0.

<a id="entry-46f20a41cdbad2"></a>

### `get_named_attribute_value(name: String) → String`

[xml_parser.cpp, строка 425](../source/core/963cac694e732e.html#f19)

Модификаторы `const`

Возвращает значение атрибута текущего анализируемого элемента, указанного его `name`. Этот метод вызовет ошибку, если элемент не имеет такого атрибута.

<a id="entry-5b5040b567ff8f"></a>

### `get_named_attribute_value_safe(name: String) → String`

[xml_parser.cpp, строка 439](../source/core/963cac694e732e.html#f20)

Модификаторы `const`

Возвращает значение атрибута текущего анализируемого элемента, указанного его `name`. Этот метод вернет пустую строку, если элемент не имеет такого атрибута.

<a id="entry-abd2e109f5743b"></a>

### `get_node_data() → String`

[xml_parser.cpp, строка 391](../source/core/963cac694e732e.html#f13)

Модификаторы `const`

Возвращает содержимое текстового узла. Этот метод вызовет ошибку, если текущий проанализированный узел имеет любой другой тип.

<a id="entry-74122ad28855e0"></a>

### `get_node_name() → String`

[xml_parser.cpp, строка 396](../source/core/963cac694e732e.html#f14)

Модификаторы `const`

Возвращает имя узла. Этот метод вызовет ошибку, если текущий анализируемый узел является текстовым узлом.
**Примечание:** Содержимое узла `NODE_CDATA` и строка комментария узла `NODE_COMMENT` также считаются именами.

<a id="entry-d1818e205ea239"></a>

### `get_node_offset() → int`

[xml_parser.cpp, строка 336](../source/core/963cac694e732e.html#f8)

Модификаторы `const`

Возвращает смещение байта текущего анализируемого узла с начала файла или буфера. Обычно это эквивалентно количеству символов до позиции чтения.

<a id="entry-864af315812b77"></a>

### `get_node_type() → int`

[xml_parser.cpp, строка 387](../source/core/963cac694e732e.html#f12)

Перечисление результата `XMLParser.NodeType`

Возвращает тип текущего узла. Сравните с константами `NodeType`.

<a id="entry-cee6108b2f0dbb"></a>

### `has_attribute(name: String) → bool`

[xml_parser.cpp, строка 415](../source/core/963cac694e732e.html#f18)

Модификаторы `const`

Возвращает `true`, если текущий анализируемый элемент имеет атрибут с `name`.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[xml_parser.cpp, строка 454](../source/core/963cac694e732e.html#f21)

Модификаторы `const`

Возвращает `true`, если текущий обработанный элемент пуст, например `<element />`.

<a id="entry-05a1376a36e269"></a>

### `open(file: String) → int`

[xml_parser.cpp, строка 494](../source/core/963cac694e732e.html#f24)

Перечисление результата `Error`

Открывает XML `file` для разбора. Этот метод возвращает код ошибки.

<a id="entry-afc1cbf4e0fd37"></a>

### `open_buffer(buffer: PackedByteArray) → int`

[xml_parser.cpp, строка 458](../source/core/963cac694e732e.html#f22)

Перечисление результата `Error`

Открывает XML raw `buffer` для разбора. Этот метод возвращает код ошибки.

<a id="entry-dd77cd1e06719c"></a>

### `read() → int`

[xml_parser.cpp, строка 377](../source/core/963cac694e732e.html#f11)

Перечисление результата `Error`

Анализирует следующий узел в файле. Этот метод возвращает код ошибки.

<a id="entry-06a8daa3e922ec"></a>

### `seek(position: int) → int`

[xml_parser.cpp, строка 340](../source/core/963cac694e732e.html#f9)

Перечисление результата `Error`

Перемещает курсор буфера на определенное смещение (от начала) и считывает следующий узел там. Этот метод возвращает код ошибки.

<a id="entry-2ca2b0b76f0073"></a>

### `skip_section() → void`

[xml_parser.cpp, строка 518](../source/core/963cac694e732e.html#f25)

Пропускает текущий раздел. Если текущий анализируемый узел содержит больше внутренних узлов, они будут проигнорированы, а курсор перейдет к закрытию текущего элемента.

## Константы и перечисления

<a id="entry-54f83dbc74a298"></a>

### `NODE_NONE`

Значение `0` · Перечисление `NodeType`

Нет узла (файл или буфер не открыты).

<a id="entry-b3d04105d33c0b"></a>

### `NODE_ELEMENT`

Значение `1` · Перечисление `NodeType`

Тип узла элемента, также известный как тег, например, `<title>`.

<a id="entry-bb49456cd8593a"></a>

### `NODE_ELEMENT_END`

Значение `2` · Перечисление `NodeType`

Конец типа узла элемента, например `</title>`.

<a id="entry-5ab632312d1951"></a>

### `NODE_TEXT`

Значение `3` · Перечисление `NodeType`

Тип текстового узла, т.е. текст, который не находится внутри элемента. Сюда входят пробелы.

<a id="entry-cdda0261702467"></a>

### `NODE_COMMENT`

Значение `4` · Перечисление `NodeType`

Тип узла комментария, например, `<!--A comment-->`.

<a id="entry-bd29d0d8f31256"></a>

### `NODE_CDATA`

Значение `5` · Перечисление `NodeType`

Тип узла для разделов CDATA (символьные данные), например, `<![CDATA[CDATA section]]>`.

<a id="entry-7f2ba833a332f5"></a>

### `NODE_UNKNOWN`

Значение `6` · Перечисление `NodeType`

Неизвестный тип узла.

## Реализация в исходниках

- [core/io/xml_parser.cpp](../source/core/963cac694e732e.html)
- [core/io/xml_parser.h](../source/core/c8972b69a3a77f.html)
