# GDScriptSyntaxHighlighter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorSyntaxHighlighter](type-EditorSyntaxHighlighter.md) → [SyntaxHighlighter](type-SyntaxHighlighter.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/doc_classes/GDScriptSyntaxHighlighter.xml)

Подсветка синтаксиса GDScript, которую можно использовать с узлами [TextEdit](type-TextEdit.md) и [CodeEdit](type-CodeEdit.md).

**Примечание:** Этот класс можно использовать только для плагинов редактора, поскольку он зависит от настроек редактора.



```gdscript
var code_preview = TextEdit.new()
var highlighter = GDScriptSyntaxHighlighter.new()
code_preview.syntax_highlighter = highlighter
```




```csharp
var codePreview = new TextEdit();
var highlighter = new GDScriptSyntaxHighlighter();
codePreview.SyntaxHighlighter = highlighter;
```

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/gdscript/editor/gdscript_highlighter.cpp](../source/modules/fcb6695fcdc586.html)
