# Expression

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Expression.xml)

Класс, хранящий выражение, которое вы можете выполнить.

Выражение может быть создано из любой арифметической операции, вызова встроенной математической функции, вызова метода переданного экземпляра или вызова встроенной конструкции типа.
Пример текста выражения с использованием встроенных математических функций может быть `sqrt(pow(3, 2) + pow(4, 2))`.
В следующем примере мы используем узел [LineEdit](type-LineEdit.md) для записи нашего выражения и отображения результата.



```gdscript
var expression = Expression.new()

func _ready():
	$LineEdit.text_submitted.connect(self._on_text_submitted)

func _on_text_submitted(command):
	var error = expression.parse(command)
	if error != OK:
		print(expression.get_error_text())
		return
	var result = expression.execute()
	if not expression.has_execute_failed():
		$LineEdit.text = str(result)
```




```csharp
private Expression _expression = new Expression();

public override void _Ready()
{
	GetNode<LineEdit>("LineEdit").TextSubmitted += OnTextEntered;
}

private void OnTextEntered(string command)
{
	Error error = _expression.Parse(command);
	if (error != Error.Ok)
	{
		GD.Print(_expression.GetErrorText());
		return;
	}
	Variant result = _expression.Execute();
	if (!_expression.HasExecuteFailed())
	{
		GetNode<LineEdit>("LineEdit").Text = result.ToString();
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Evaluating Expressions](../manual/tutorials/scripting/evaluating_expressions.html)

## Методы

<a id="entry-37f3f35a55ad34"></a>

### `execute(inputs: Array = [], base_instance: Object = null, show_error: bool = true, const_calls_only: bool = false) → Variant`

[expression.cpp, строка 1494](../source/core/38f5f835b7be8d.html#f6)

Выполняет выражение, которое было ранее проанализировано `parse`, и возвращает результат. Перед использованием возвращенного объекта следует проверить, не завершился ли метод сбоем, вызвав `has_execute_failed`.
Если вы определили входные переменные в `parse`, вы можете указать их значения в массиве inputs в том же порядке.

<a id="entry-526b9aedc3b62e"></a>

### `get_error_text() → String`

[expression.cpp, строка 1514](../source/core/38f5f835b7be8d.html#f8)

Модификаторы `const`

Возвращает текст ошибки, если `parse` или `execute` завершились неудачей.

<a id="entry-e9ef34a5c121d5"></a>

### `has_execute_failed() → bool`

[expression.cpp, строка 1510](../source/core/38f5f835b7be8d.html#f7)

Модификаторы `const`

Возвращает `true`, если `execute` не удалось.

<a id="entry-be966f9bd81c10"></a>

### `parse(expression: String, input_names: PackedStringArray = PackedStringArray()) → int`

[expression.cpp, строка 1467](../source/core/38f5f835b7be8d.html#f5)

Перечисление результата `Error`

Анализирует выражение и возвращает код `Error`.
При желании можно указать имена переменных, которые могут появляться в выражении с помощью `input_names`, чтобы можно было связать их при его выполнении.

## Реализация в исходниках

- [core/math/expression.cpp](../source/core/38f5f835b7be8d.html)
- [core/math/expression.h](../source/core/9b0573bab83e6e.html)
