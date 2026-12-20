# Callable

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Callable.xml)

Встроенный тип, представляющий метод или отдельную функцию.

[Callable](type-Callable.md) — это встроенный тип [Variant](type-Variant.md), представляющий функцию. Он может быть либо методом в экземпляре [Object](type-Object.md), либо пользовательской вызываемой функцией, используемой для других целей (см. `is_custom`). Как и все типы [Variant](type-Variant.md), он может храниться в переменных и передаваться другим функциям. Чаще всего он используется для обратных вызовов сигналов.



```gdscript
func print_args(arg1, arg2, arg3 = ""):
	prints(arg1, arg2, arg3)

func test():
	var callable = Callable(self, "print_args")
	callable.call("hello", "world")  # Выводит "hello world ".
	callable.call(Vector2.UP, 42, callable)  # Выводит "(0.0, -1.0) 42 Node(node.gd)::print_args"
	callable.call("invalid")  # Недопустимый вызов, должен содержать как минимум 2 аргумента.
```




```csharp
// Значения параметров по умолчанию не поддерживаются.
public void PrintArgs(Variant arg1, Variant arg2, Variant arg3 = default)
{
	GD.PrintS(arg1, arg2, arg3);
}

public void Test()
{
	// Некорректные вызовы завершаются с ошибкой без предупреждения.
	Callable callable = new Callable(this, MethodName.PrintArgs);
	callable.Call("hello", "world"); // Значения параметров по умолчанию не поддерживаются, должно быть 3 аргумента.
	callable.Call(Vector2.Up, 42, callable); // Выводит "(0, -1) 42 Node(Node.cs)::PrintArgs"
	callable.Call("invalid"); // Недопустимый вызов, должен содержать 3 аргумента.
}
```



В GDScript можно создавать лямбда-функции внутри метода. Лямбда-функции — это вызываемые функции, не связанные с экземпляром [Object](type-Object.md). При желании лямбда-функции также могут быть именованы. Имя будет отображаться в отладчике или при вызове `get_method`.


```
func _init():
	var my_lambda = func (message):
		print(message)

	# Выводит "Hello everyone!"
	my_lambda.call("Hello everyone!")

	# Выводит "Attack!" при срабатывании сигнала button_pressed.
	button_pressed.connect(func(): print("Attack!"))
```


В GDScript доступ к методам и глобальным функциям осуществляется через [Callable](type-Callable.md):


```
tween.tween_callback(node.queue_free)  # Методы объекта.
tween.tween_callback(array.clear)  # Методы встроенных типов.
tween.tween_callback(print.bind("Test"))  # Глобальные функции.
```


**Примечание:** [Dictionary](type-Dictionary.md) не поддерживает вышеуказанное из-за неоднозначности с ключами.


```
var dictionary = { "hello": "world" }

# Это не сработает, `clear` рассматривается как ключ.
tween.tween_callback(dictionary.clear)

# Это сработает.
tween.tween_callback(Callable.create(dictionary, "clear"))
```


**Примечание:** В контексте логических значений вызываемая функция вернет значение `false`, если она равна null (см. `is_null`). В противном случае вызываемая функция всегда вернет значение `true`.

## Методы

<a id="entry-c741f17535d622"></a>

### `bind() → Callable`

[variant.h, строка 937](../source/core/73e583f1bfffeb.html#f57)

Модификаторы `vararg const`

Возвращает копию этого [Callable](type-Callable.md) с одним или несколькими связанными аргументами. При вызове связанные аргументы передаются *после* аргументов, предоставленных `call`. См. также `unbind`.
**Примечание:** Когда этот метод связан с другими похожими методами, порядок изменения списка аргументов считывается справа налево.

<a id="entry-83f07be1c34f0a"></a>

### `bindv(arguments: Array) → Callable`

[callable.cpp, строка 135](../source/core/6f02bd891aa01c.html#f5)

Возвращает копию этого [Callable](type-Callable.md) с одним или несколькими связанными аргументами, считывая их из массива. При вызове связанные аргументы передаются *после* аргументов, предоставленных `call`. См. также `unbind`.
**Примечание:** Когда этот метод связан с другими похожими методами, порядок изменения списка аргументов считывается справа налево.

<a id="entry-9d4322d4dabc3b"></a>

### `call() → Variant`

[variant.h, строка 923](../source/core/73e583f1bfffeb.html#f56)

Модификаторы `vararg const`

Вызывает метод, представленный этим [Callable](type-Callable.md). Аргументы могут быть переданы и должны соответствовать сигнатуре метода.

<a id="entry-88d5bf8cbeae7e"></a>

### `call_deferred() → void`

[callable.h, строка 78](../source/core/f06e1fee2cd20a.html#f0)

Модификаторы `vararg const`

Вызывает метод, представленный этим [Callable](type-Callable.md), в отложенном режиме, т. е. в конце текущего кадра. Аргументы могут быть переданы и должны соответствовать сигнатуре метода.



```gdscript
func _ready():
	grab_focus.call_deferred()
```




```csharp
public override void _Ready()
{
	Callable.From(GrabFocus).CallDeferred();
}
```



**Примечание:** Отложенные вызовы обрабатываются во время простоя. Время простоя в основном происходит в конце кадров процесса и физики. В нем отложенные вызовы будут выполняться до тех пор, пока не останется ни одного, что означает, что вы можете отложить вызовы из других отложенных вызовов, и они все равно будут выполняться в текущем цикле времени простоя. Это означает, что вы не должны вызывать метод, отложенный из самого себя (или из метода, вызванного им), так как это вызывает бесконечную рекурсию так же, как если бы вы вызвали метод напрямую.
См. также `Object.call_deferred`.

<a id="entry-ae9d54867659ee"></a>

### `callv(arguments: Array) → Variant`

[callable.cpp, строка 74](../source/core/6f02bd891aa01c.html#f2)

Модификаторы `const`

Вызывает метод, представленный этим [Callable](type-Callable.md). В отличие от `call`, этот метод ожидает, что все аргументы будут содержаться внутри `arguments` [Array](type-Array.md).

<a id="entry-1422b4923d6b7c"></a>

### `create(variant: Variant, method: StringName) → Callable`

[callable.cpp, строка 379](../source/core/6f02bd891aa01c.html#f28)

Модификаторы `static`

Создает новый [Callable](type-Callable.md) для метода с именем `method` в указанном `variant`. Для представления метода встроенного типа [Variant](type-Variant.md) используется пользовательский вызываемый объект (см. `is_custom`). Если `variant` — это [Object](type-Object.md), то вместо него будет создан стандартный вызываемый объект.
**Примечание:** Этот метод всегда необходим для типа [Dictionary](type-Dictionary.md), так как для доступа к его записям используется синтаксис свойств. Вы также можете использовать этот метод, когда тип `variant` заранее неизвестен (для полиморфизма).

<a id="entry-f2d08f6ad3b84c"></a>

### `get_argument_count() → int`

[callable.cpp, строка 188](../source/core/6f02bd891aa01c.html#f11)

Модификаторы `const`

Возвращает общее количество аргументов, которые должен принимать этот [Callable](type-Callable.md), включая необязательные аргументы. Это означает, что любые аргументы, связанные с `bind`, *вычитаются* из результата, а любые аргументы, несвязанные с `unbind`, *добавляются* к результату.

<a id="entry-e8e0add7040b07"></a>

### `get_bound_arguments() → Array`

[callable.cpp, строка 218](../source/core/6f02bd891aa01c.html#f14)

Модификаторы `const`

Возвращает массив аргументов, связанных через последовательные вызовы `bind` или `unbind`. Эти аргументы будут добавлены *после* аргументов, переданных вызову, из которого `get_unbound_arguments_count` аргументов справа были ранее исключены.


```
func get_effective_arguments(callable, call_args):
	assert(call_args.size() - callable.get_unbound_arguments_count() >= 0)
	var result = call_args.slice(0, call_args.size() - callable.get_unbound_arguments_count())
	result.append_array(callable.get_bound_arguments())
	return result
```

<a id="entry-4050599fdc261e"></a>

### `get_bound_arguments_count() → int`

[callable.cpp, строка 202](../source/core/6f02bd891aa01c.html#f12)

Модификаторы `const`

Возвращает общее количество аргументов, связанных через последовательные вызовы `bind` или `unbind`. Это то же самое, что и размер массива, возвращаемого `get_bound_arguments`. Подробности см. в `get_bound_arguments`.
**Примечание:** Методы `get_bound_arguments_count` и `get_unbound_arguments_count` могут возвращать положительные значения.

<a id="entry-4dd2bd3930cce5"></a>

### `get_method() → StringName`

[callable.cpp, строка 181](../source/core/6f02bd891aa01c.html#f10)

Модификаторы `const`

Возвращает имя метода, представленного этим [Callable](type-Callable.md). Если вызываемый объект является лямбда-функцией GDScript, возвращает имя функции или `"<anonymous lambda>"`.

<a id="entry-a90e7a85e4c366"></a>

### `get_object() → Object`

[callable.cpp, строка 161](../source/core/6f02bd891aa01c.html#f8)

Модификаторы `const`

Возвращает объект, для которого вызывается этот [Callable](type-Callable.md).

<a id="entry-a5d1f264e4fd99"></a>

### `get_object_id() → int`

[callable.cpp, строка 171](../source/core/6f02bd891aa01c.html#f9)

Модификаторы `const`

Возвращает идентификатор этого объекта [Callable](type-Callable.md) (см. `Object.get_instance_id`).

<a id="entry-0b58a69fe7fb13"></a>

### `get_unbound_arguments_count() → int`

[callable.cpp, строка 229](../source/core/6f02bd891aa01c.html#f15)

Модификаторы `const`

Возвращает общее количество аргументов, освобожденных с помощью последовательных вызовов `bind` или `unbind`. Подробности см. в `get_bound_arguments`.
**Примечание:** Методы `get_bound_arguments_count` и `get_unbound_arguments_count` могут возвращать положительные значения.

<a id="entry-f153d0206a7651"></a>

### `hash() → int`

[callable.cpp, строка 255](../source/core/6f02bd891aa01c.html#f18)

Модификаторы `const`

Возвращает 32-битное хэш-значение этого объекта [Callable](type-Callable.md).
**Примечание:** [Callable](type-Callable.md) с одинаковым содержимым всегда будут выдавать идентичные хэш-значения. Однако обратное неверно. Возврат идентичных хэш-значений не ** означает, что вызываемые объекты равны, поскольку разные вызываемые объекты могут иметь идентичные хэш-значения из-за коллизий хэшей. Движок использует 32-битный хэш-алгоритм для `hash`.

<a id="entry-558bd516bd47d6"></a>

### `is_custom() → bool`

[callable.h, строка 92](../source/core/f06e1fee2cd20a.html#f2)

Модификаторы `const`

Возвращает `true`, если этот [Callable](type-Callable.md) является пользовательским вызываемым. Пользовательские вызываемые используются:
- для привязки/отмены привязки аргументов (см. `bind` и `unbind`);
- для представления методов встроенных типов [Variant](type-Variant.md) (см. `create`);
- для представления глобальных, лямбда-функций и функций RPC в GDScript;
- для других целей в ядре, GDExtension и C#.

<a id="entry-76d9fc1f268ec0"></a>

### `is_null() → bool`

[callable.h, строка 89](../source/core/f06e1fee2cd20a.html#f1)

Модификаторы `const`

Возвращает `true`, если у этого [Callable](type-Callable.md) нет цели для вызова метода. Эквивалентно `callable == Callable()`.
**Примечание:** Это *не* то же самое, что `not is_valid()`, и использование `not is_null()` *не* гарантирует, что этот вызываемый может быть вызван. Вместо этого используйте `is_valid`.

<a id="entry-6bfa27421e1083"></a>

### `is_standard() → bool`

[callable.h, строка 95](../source/core/f06e1fee2cd20a.html#f3)

Модификаторы `const`

Возвращает `true`, если этот [Callable](type-Callable.md) является стандартным вызываемым. Этот метод противоположен `is_custom`. Возвращает `false`, если этот вызываемый является лямбда-функцией.

<a id="entry-ebb3dc3bccb2fd"></a>

### `is_valid() → bool`

[callable.cpp, строка 153](../source/core/6f02bd891aa01c.html#f7)

Модификаторы `const`

Возвращает `true`, если вызываемый объект существует и имеет назначенное допустимое имя метода или является пользовательским вызываемым объектом.

<a id="entry-6b7679cf54ef01"></a>

### `rpc() → void`

Модификаторы `vararg const`

Выполнить RPC (удаленный вызов процедуры) на всех подключенных пирах. Это используется для многопользовательской игры и обычно недоступно, если только вызываемая функция не помечена как *RPC* (используя `@GDScript.@rpc` или `Node.rpc_config`). Вызов этого метода для неподдерживаемых функций приведет к ошибке. См. `Node.rpc`.

<a id="entry-42aaef3374f0ee"></a>

### `rpc_id(peer_id: int) → void`

Модификаторы `vararg const`

Выполнить RPC (удаленный вызов процедуры) для определенного идентификатора однорангового сервера (см. документацию по многопользовательской игре для справки). Это используется для многопользовательской игры и обычно недоступно, если вызываемая функция не помечена как *RPC* (используя `@GDScript.@rpc` или `Node.rpc_config`). Вызов этого метода для неподдерживаемых функций приведет к ошибке. См. `Node.rpc_id`.

<a id="entry-80ecaacc53b117"></a>

### `unbind(argcount: int) → Callable`

[callable.cpp, строка 148](../source/core/6f02bd891aa01c.html#f6)

Модификаторы `const`

Возвращает копию этого [Callable](type-Callable.md) с несколькими несвязанными аргументами. Другими словами, когда вызывается новый вызываемый, последние несколько аргументов, предоставленных пользователем, игнорируются в соответствии с `argcount`. Оставшиеся аргументы передаются вызываемому. Это позволяет использовать исходный вызываемый в контексте, который пытается передать больше аргументов, чем этот вызываемый может обработать, например, сигнал с фиксированным количеством аргументов. См. также `bind`.
**Примечание:** Когда этот метод связан с другими похожими методами, порядок, в котором изменяется список аргументов, считывается справа налево.


```
func _ready():
	foo.unbind(1).call(1, 2) # Вызывает foo(1).
	foo.bind(3, 4).unbind(1).call(1, 2) # Вызывает foo(1, 3, 4), обратите внимание, что он не изменяет аргументы из bind.
```

## Конструкторы

<a id="entry-5fdb637b364f54"></a>

### `Callable() → Callable`

[callable.cpp, строка 392](../source/core/6f02bd891aa01c.html#f29) · [callable.cpp, строка 406](../source/core/6f02bd891aa01c.html#f30) · [callable.cpp, строка 416](../source/core/6f02bd891aa01c.html#f31) · [callable.cpp, строка 426](../source/core/6f02bd891aa01c.html#f32) · [callable.h, строка 135](../source/core/f06e1fee2cd20a.html#f4) · [Callable.cs, строка 63](../source/modules/ddf7c150a402c5.html#f0)

Создает пустой [Callable](type-Callable.md) без привязанных объектов и методов.

<a id="entry-300557c7f73813"></a>

### `Callable(from: Callable) → Callable`

[callable.cpp, строка 392](../source/core/6f02bd891aa01c.html#f29) · [callable.cpp, строка 406](../source/core/6f02bd891aa01c.html#f30) · [callable.cpp, строка 416](../source/core/6f02bd891aa01c.html#f31) · [callable.cpp, строка 426](../source/core/6f02bd891aa01c.html#f32) · [callable.h, строка 135](../source/core/f06e1fee2cd20a.html#f4) · [Callable.cs, строка 63](../source/modules/ddf7c150a402c5.html#f0)

Создает [Callable](type-Callable.md) как копию заданного [Callable](type-Callable.md).

<a id="entry-afcfb30d36c841"></a>

### `Callable(object: Object, method: StringName) → Callable`

[callable.cpp, строка 392](../source/core/6f02bd891aa01c.html#f29) · [callable.cpp, строка 406](../source/core/6f02bd891aa01c.html#f30) · [callable.cpp, строка 416](../source/core/6f02bd891aa01c.html#f31) · [callable.cpp, строка 426](../source/core/6f02bd891aa01c.html#f32) · [callable.h, строка 135](../source/core/f06e1fee2cd20a.html#f4) · [Callable.cs, строка 63](../source/modules/ddf7c150a402c5.html#f0)

Создает новый [Callable](type-Callable.md) для метода с именем `method` в указанном `object`.
**Примечание:** Для методов встроенных типов [Variant](type-Variant.md) используйте вместо этого `create`.

## Операторы

<a id="entry-8b464a0ae9aa0b"></a>

### `operator !=(right: Callable) → bool`

Возвращает `true`, если оба [Callable](type-Callable.md) вызывают разные цели.

<a id="entry-4ea6e85775349d"></a>

### `operator ==(right: Callable) → bool`

Возвращает `true`, если оба [Callable](type-Callable.md) вызывают одну и ту же пользовательскую цель.

## Реализация в исходниках

- [core/variant/callable.cpp](../source/core/6f02bd891aa01c.html)
- [core/variant/callable.h](../source/core/f06e1fee2cd20a.html)
- [core/variant/variant.h](../source/core/73e583f1bfffeb.html)
- [modules/mono/glue/GodotSharp/GodotSharp/Core/Callable.generics.cs](../source/modules/cd47c9fbb79cd1.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · да. Доступ по ключу · нет.

- `Callable == Variant → bool`
- `Callable != Variant → bool`
- `Callable not  → bool`
- `Callable == Callable → bool`
- `Callable != Callable → bool`
- `Callable in Dictionary → bool`
- `Callable in Array → bool`
- Конструктор ABI №0 · `Callable()`
- Конструктор ABI №1 · `Callable(from: Callable)`
- Конструктор ABI №2 · `Callable(object: Object, method: StringName)`
