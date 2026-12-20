# EditorTranslationParserPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorTranslationParserPlugin.xml)

Плагин для добавления пользовательских парсеров для извлечения строк, которые необходимо перевести, из пользовательских файлов (.csv, .json и т. д.).

[EditorTranslationParserPlugin](type-EditorTranslationParserPlugin.md) вызывается при разборе файла для извлечения строк, требующих перевода. Для определения логики разбора и извлечения строк переопределите метод `_parse_file` в скрипте.
Возвращаемое значение должно представлять собой массив [Array](type-Array.md) из [PackedStringArray](type-PackedStringArray.md), по одному для каждой извлеченной переводимой строки. Каждая запись должна содержать `[msgid, msgctxt, msgid_plural, comment, source_line]`, где все, кроме `msgid`, являются необязательными. Пустые строки будут игнорироваться.
Извлеченные строки будут записаны в файл шаблона перевода, выбранный пользователем в разделе «Генерация шаблонов» на вкладке «Локализация» в меню «Настройки проекта».
Ниже приведен пример пользовательского парсера, который извлекает строки из CSV-файла для записи в шаблон.



```gdscript
@tool
extends EditorTranslationParserPlugin

func _parse_file(path):
	var ret: Array[PackedStringArray] = []
	var file = FileAccess.open(path, FileAccess.READ)
	var text = file.get_as_text()
	var split_strs = text.split(",", false)
	for s in split_strs:
		ret.append(PackedStringArray([s]))
		#print("Извлеченная строка: " + s)

	return ret

func _get_recognized_extensions():
	return ["csv"]
```




```csharp
using Godot;

[Tool]
public partial class CustomParser : EditorTranslationParserPlugin
{
	public override Godot.Collections.Array<string[]> _ParseFile(string path)
	{
		Godot.Collections.Array<string[]> ret;
		using var file = FileAccess.Open(path, FileAccess.ModeFlags.Read);
		string text = file.GetAsText();
		string[] splitStrs = text.Split(",", allowEmpty: false);
		foreach (string s in splitStrs)
		{
			ret.Add([s]);
			//GD.Print($"Извлеченная строка: {s}");
		}
		return ret;
	}

	public override string[] _GetRecognizedExtensions()
	{
		return ["csv"];
	}
}
```



Чтобы добавить переводимую строку, связанную с контекстом, множественным числом, комментарием или исходной строкой:



```gdscript
# Это добавит сообщение с msgid "Test 1", msgctxt "context", msgid_plural "test 1 plurals", comment "test 1 comment" и строкой источника "7".
ret.append(PackedStringArray(["Test 1", "context", "test 1 plurals", "test 1 comment", "7"]))
# Это добавит сообщение с идентификатором msgid "Тест без контекста" и значением msgid_plural "множественное число".
ret.append(PackedStringArray(["A test without context", "", "plurals"]))
# Это добавит сообщение с идентификатором msgid "Только с контекстом" и текстом msgctxt "дружественный контекст".
ret.append(PackedStringArray(["Only with context", "a friendly context"]))
```




```csharp
// Это добавит сообщение с msgid "Test 1", msgctxt "context", msgid_plural "test 1 plurals", comment "test 1 comment" и строкой источника "7".
ret.Add(["Test 1", "context", "test 1 plurals", "test 1 comment", "7"]);
// Это добавит сообщение с идентификатором msgid "Тест без контекста" и значением msgid_plural "множественное число".
ret.Add(["A test without context", "", "plurals"]);
// Это добавит сообщение с идентификатором msgid "Только с контекстом" и текстом msgctxt "дружественный контекст".
ret.Add(["Only with context", "a friendly context"]);
```



**Примечание:** Если вы переопределяете логику парсинга для стандартных типов скриптов (GDScript, C# и т. д.), лучше загружать аргумент `path` с помощью `ResourceLoader.load`. Это связано с тем, что встроенные скрипты загружаются как тип [Resource](type-Resource.md), а не [FileAccess](type-FileAccess.md). Например:



```gdscript
func _parse_file(path):
	var res = ResourceLoader.load(path, "Script")
	var text = res.source_code
	# Логика синтаксического анализа.

func _get_recognized_extensions():
	return ["gd"]
```




```csharp
public override Godot.Collections.Array<string[]> _ParseFile(string path)
{
	var res = ResourceLoader.Load<Script>(path, "Script");
	string text = res.SourceCode;
	// Логика синтаксического анализа.
}

public override string[] _GetRecognizedExtensions()
{
	return ["gd"];
}
```



Чтобы использовать [EditorTranslationParserPlugin](type-EditorTranslationParserPlugin.md), сначала зарегистрируйте его с помощью `EditorPlugin.add_translation_parser_plugin`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-0d55f3a0de5d77"></a>

### `_customize_strings(strings: PackedStringArray[]) → PackedStringArray[]`

Модификаторы `virtual const`

Вызывается после анализа всех файлов. Вы можете изменить массив `strings`, чтобы добавить или удалить элементы из итогового списка строк, а затем вернуть его после внесения изменений. Каждый элемент представляет собой [PackedStringArray](type-PackedStringArray.md), как объяснено в описании [EditorTranslationParserPlugin](type-EditorTranslationParserPlugin.md).


```
@tool
extends EditorTranslationParserPlugin

func _customize_strings(strings):
	# Добавить новую строку.
	strings.append(["Test 1", "context", "test 1 plurals", "test 1 comment"])

	# Удалите все строки, начинающиеся с $.
	strings = strings.filter(func(s): return not s[0].begins_with("$"))

	return strings
```

<a id="entry-2ae5f6297f2ece"></a>

### `_get_recognized_extensions() → PackedStringArray`

Модификаторы `virtual const`

Получает список расширений файлов для связи с этим анализатором, например, `["csv"]`.

<a id="entry-3d9226494ed377"></a>

### `_parse_file(path: String) → PackedStringArray[]`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить пользовательскую логику анализа для извлечения переводимых строк.

## Реализация в исходниках

- [editor/translations/editor_translation_parser.cpp](../source/editor/e2f9805865e181.html)
