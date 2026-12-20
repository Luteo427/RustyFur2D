# Object

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Object.xml)

Базовый класс для всех остальных классов в движке.

Расширенный тип [Variant](type-Variant.md). Все классы в движке наследуются от Object. Каждый класс может определять новые свойства, методы или сигналы, которые доступны всем наследующим классам. Например, экземпляр [Sprite2D](type-Sprite2D.md) может вызывать `Node.add_child`, поскольку он наследуется от [Node](type-Node.md).
Вы можете создавать новые экземпляры, используя `Object.new()` в GDScript или `new GodotObject` в C#.
Чтобы удалить экземпляр Object, вызовите `free`. Это необходимо для большинства классов, наследующих Object, поскольку они не управляют памятью самостоятельно и в противном случае вызовут утечки памяти, если больше не используются. Есть несколько классов, которые выполняют управление памятью. Например, [RefCounted](type-RefCounted.md) (и, соответственно, [Resource](type-Resource.md)) удаляет себя, когда на него больше не ссылаются, а [Node](type-Node.md) удаляет своих дочерних элементов при освобождении.
К объектам может быть прикреплен [Script](type-Script.md). После создания экземпляра [Script](type-Script.md) он фактически действует как расширение базового класса, позволяя ему определять и наследовать новые свойства, методы и сигналы.
Внутри [Script](type-Script.md) `_get_property_list` может быть переопределен для настройки свойств несколькими способами. Это позволяет им быть доступными для редактора, отображаться в виде списков параметров, подразделяться на группы, сохранять на диске и т. д. Скриптовые языки предлагают более простые способы настройки свойств, например, с помощью аннотации `@GDScript.@export`.
Godot очень динамичен. Скрипт объекта, а следовательно, и его свойства, методы и сигналы, могут быть изменены во время выполнения. Из-за этого могут быть случаи, когда, например, свойство, требуемое методом, может не существовать. Чтобы предотвратить ошибки времени выполнения, см. такие методы, как `set`, `get`, `call`, `has_method`, `has_signal` и т. д. Обратите внимание, что эти методы **намного** медленнее прямых ссылок.
В GDScript вы также можете проверить, существует ли заданное свойство, метод или имя сигнала в объекте с помощью оператора `in`:


```
var node = Node.new()
print("name" in node)         # Выводит true
print("get_parent" in node)   # Выводит true
print("tree_entered" in node) # Выводит true
print("unknown" in node)      # Выводит false
```


Уведомления — это константы [int](type-int.md), которые обычно отправляются и принимаются объектами. Например, на каждом отрисованном кадре [SceneTree](type-SceneTree.md) уведомляет узлы внутри дерева с помощью `Node.NOTIFICATION_PROCESS`. Узлы получают его и могут вызывать `Node._process` для обновления. Чтобы использовать уведомления, см. `notification` и `_notification`.
Наконец, каждый объект также может содержать метаданные (данные о данных). `set_meta` может быть полезен для хранения информации, от которой сам объект не зависит. Чтобы сохранить чистоту кода, не рекомендуется чрезмерно использовать метаданные.
**Примечание:** В отличие от ссылок на [RefCounted](type-RefCounted.md), ссылки на объект, хранящийся в переменной, могут стать недействительными, не будучи установленными в `null`. Чтобы проверить, был ли объект удален, *не* сравнивайте его с `null`. Вместо этого используйте `@GlobalScope.is_instance_valid`. Также рекомендуется наследовать от [RefCounted](type-RefCounted.md) для классов, хранящих данные вместо [Object](type-Object.md).
**Примечание:** `script` не отображается, как большинство свойств. Чтобы задать или получить [Script](type-Script.md) объекта в коде, используйте `set_script` и `get_script` соответственно.
**Примечание:** В булевом контексте [Object](type-Object.md) будет оцениваться как `false`, если он равен `null` или был освобожден. В противном случае [Object](type-Object.md) всегда будет оцениваться как `true`. См. также `@GlobalScope.is_instance_valid`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Object class introduction](../manual/engine_details/architecture/object_class.html)
- [When and how to avoid using nodes for everything](../manual/tutorials/best_practices/node_alternatives.html)
- [Object notifications](../manual/tutorials/best_practices/godot_notifications.html)

## Методы

<a id="entry-28ef106cefcc17"></a>

### `_get(property: StringName) → Variant`

[object.h, строка 543](../source/core/08af97e13610bb.html#f40)

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить поведение метода `get`. Он должен возвращать значение заданного свойства `property` или `null`, если `property` должен обрабатываться обычным образом.
В сочетании с методами `_set` и `_get_property_list` этот метод позволяет определять пользовательские свойства, что особенно полезно для плагинов редактора.
**Примечание:** Этот метод не вызывается при получении встроенных свойств объекта, включая свойства, определенные с помощью аннотации `@GDScript.@export`.



```gdscript
func _get(property):
	if property == "fake_property":
		print("Getting my property!")
		return 4
	return null

func _get_property_list():
	return [
		{ "name": "fake_property", "type": TYPE_INT }
	]
```




```csharp
public override Variant _Get(StringName property)
{
	if (property == "FakeProperty")
	{
		GD.Print("Getting my property!");
		return 4;
	}
	return default;
}

public override Godot.Collections.Array<Godot.Collections.Dictionary> _GetPropertyList()
{
	return
	[
		new Godot.Collections.Dictionary()
		{
			{ "name", "FakeProperty" },
			{ "type", (int)Variant.Type.Int },
		},
	];
}
```



**Примечание:** В отличие от других виртуальных методов, этот метод вызывается автоматически для каждого скрипта, который его переопределяет. Это означает, что базовую реализацию не следует вызывать через `super` в GDScript или его эквиваленты в других языках. Сначала будет вызван самый нижний подкласс, а последующие вызовы будут происходить по иерархии классов. Цепочка вызовов остановится на первом классе, который вернет значение, отличное от `null`.
**Предупреждение:** Этот метод должен быть [потокобезопасным](../manual/tutorials/performance/thread_safe_apis.html), если он переопределен. В противном случае движок может завершиться с ошибкой при попытке сохранить ресурс, содержащий объект.

<a id="entry-391b421df5f1bb"></a>

### `_get_property_list() → Dictionary[]`

[object.h, строка 544](../source/core/08af97e13610bb.html#f41)

Модификаторы `virtual`

Переопределите этот метод, чтобы предоставить пользовательский список дополнительных свойств для обработки движком.
Должен возвращать список свойств в виде массива [Array](type-Array.md) словарей. Результат добавляется в массив `get_property_list` и должен быть отформатирован аналогичным образом. Каждый словарь [Dictionary](type-Dictionary.md) должен содержать как минимум записи `name` и `type`.
Вы можете использовать методы `_property_can_revert` и `_property_get_revert` для настройки значений по умолчанию для свойств, добавляемых этим методом.

В приведенном ниже примере отображается список чисел, представленных словами, от `ZERO` до `FIVE`, при этом `number_count` управляет размером списка:



```gdscript
@tool
extends Node

@export var number_count = 3:
	set(nc):
		number_count = nc
		numbers.resize(number_count)
		notify_property_list_changed()

var numbers = PackedInt32Array([0, 0, 0])

func _get_property_list():
	var properties: Array[Dictionary] = []

	for i in range(number_count):
		properties.append({
			"name": "number_%d" % i,
			"type": TYPE_INT,
			"hint": PROPERTY_HINT_ENUM,
			"hint_string": "ZERO,ONE,TWO,THREE,FOUR,FIVE",
		})

	return properties

func _get(property):
	if property.begins_with("number_"):
		var index = property.get_slice("_", 1).to_int()
		return numbers[index]
	return null

func _set(property, value):
	if property.begins_with("number_"):
		var index = property.get_slice("_", 1).to_int()
		numbers[index] = value
		return true
	return false
```




```csharp
[Tool]
public partial class MyNode : Node
{
	private int _numberCount;

	[Export]
	public int NumberCount
	{
		get => _numberCount;
		set
		{
			_numberCount = value;
			_numbers.Resize(_numberCount);
			NotifyPropertyListChanged();
		}
	}

	private Godot.Collections.Array<int> _numbers = [];

	public override Godot.Collections.Array<Godot.Collections.Dictionary> _GetPropertyList()
	{
		Godot.Collections.Array<Godot.Collections.Dictionary> properties = [];

		for (int i = 0; i < _numberCount; i++)
		{
			properties.Add(new Godot.Collections.Dictionary()
			{
				{ "name", $"number_{i}" },
				{ "type", (int)Variant.Type.Int },
				{ "hint", (int)PropertyHint.Enum },
				{ "hint_string", "Zero,One,Two,Three,Four,Five" },
			});
		}

		return properties;
	}

	public override Variant _Get(StringName property)
	{
		string propertyName = property.ToString();
		if (propertyName.StartsWith("number_"))
		{
			int index = int.Parse(propertyName.Substring("number_".Length));
			return _numbers[index];
		}
		return default;
	}

	public override bool _Set(StringName property, Variant value)
	{
		string propertyName = property.ToString();
		if (propertyName.StartsWith("number_"))
		{
			int index = int.Parse(propertyName.Substring("number_".Length));
			_numbers[index] = value.As<int>();
			return true;
		}
		return false;
	}
}
```



**Примечание:** Этот метод предназначен для сложных задач. В большинстве распространенных случаев языки сценариев предлагают более простые способы обработки свойств. См. `@GDScript.@export`, `@GDScript.@export_enum`, `@GDScript.@export_group` и т. д. Если вы хотите настроить экспортируемые свойства, используйте `_validate_property`.
**Примечание:** Если скрипт объекта не является `@GDScript.@tool`, этот метод не будет вызываться в редакторе.
**Примечание:** В отличие от других виртуальных методов, этот метод вызывается автоматически для каждого скрипта, который его переопределяет. Это означает, что базовую реализацию не следует вызывать через `super` в GDScript или его эквиваленты в других языках. Сначала будет вызван самый нижний подкласс, а последующие вызовы будут происходить по иерархии классов.
**Предупреждение:** Этот метод должен быть [потокобезопасным](../manual/tutorials/performance/thread_safe_apis.html), если он переопределен. В противном случае движок может завершиться с ошибкой при попытке сохранить ресурс, содержащий объект.

<a id="entry-6d2b635d49398d"></a>

### `_init() → void`

Модификаторы `virtual`

Вызывается при создании экземпляра скрипта объекта, часто после инициализации объекта в памяти (через `Object.new()` в GDScript или `new GodotObject` в C#). Он также может быть определен для приема параметров. Этот метод похож на конструктор в большинстве языков программирования.
**Примечание:** Если `_init` определен с *обязательными* параметрами, объект со скриптом может быть создан только напрямую. Если используются любые другие средства (например, `PackedScene.instantiate` или `Node.duplicate`), инициализация скрипта завершится ошибкой.

<a id="entry-f40c1ef92fad75"></a>

### `_iter_get(iter: Variant) → Variant`

Модификаторы `virtual`

Возвращает текущее итерируемое значение. `iter` сохраняет состояние итерации, но в отличие от `_iter_init` и `_iter_next` состояние должно быть доступно только для чтения, поэтому нет оболочки [Array](type-Array.md).
**Совет:** В GDScript вы можете использовать подтип [Variant](type-Variant.md) в качестве возвращаемого типа для `_iter_get`. Указанный тип будет использоваться для установки типа переменной итератора в циклах `for`, что повышает безопасность типов.

<a id="entry-c59ee4757553f2"></a>

### `_iter_init(iter: Array) → bool`

Модификаторы `virtual`

Инициализирует итератор. `iter` хранит состояние итерации. Поскольку GDScript не поддерживает передачу аргументов по ссылке, в качестве обертки используется массив из одного элемента. Возвращает `true`, пока итератор не достигнет конца.


```
class MyRange:
	var _from
	var _to

	func _init(from, to):
		assert(from <= to)
		_from = from
		_to = to

	func _iter_init(iter):
		iter[0] = _from
		return iter[0] < _to

	func _iter_next(iter):
		iter[0] += 1
		return iter[0] < _to

	func _iter_get(iter):
		return iter

func _ready():
	var my_range = MyRange.new(2, 5)
	for x in my_range:
		print(x) # Выводит 2, 3, 4.
```


**Примечание:** Избегайте хранения состояния итератора в переменной-члене класса, используйте вместо этого параметр `iter`. В противном случае вы не сможете повторно использовать один и тот же экземпляр итератора во вложенных циклах.
См. также [онлайн-документацию](../manual/tutorials/scripting/gdscript/gdscript_advanced.html#custom-iterators).

<a id="entry-95c9500d886c86"></a>

### `_iter_next(iter: Array) → bool`

Модификаторы `virtual`

Перемещает итератор на следующую итерацию. `iter` сохраняет состояние итерации. Поскольку GDScript не поддерживает передачу аргументов по ссылке, в качестве оболочки используется одноэлементный массив. Возвращает `true` до тех пор, пока итератор не достигнет конца.

<a id="entry-67988085bc2f8b"></a>

### `_notification(what: int) → void`

[object.h, строка 548](../source/core/08af97e13610bb.html#f45)

Модификаторы `virtual`

Вызывается, когда объект получает уведомление, которое можно определить в параметре `what`, сравнив его с константой. См. также `notification`.



```gdscript
func _notification(what):
	if what == NOTIFICATION_PREDELETE:
		print("До свидания!")
```




```csharp
public override void _Notification(int what)
{
	if (what == NotificationPredelete)
	{
		GD.Print("До свидания!");
	}
}
```



**Примечание:** Базовый класс [Object](type-Object.md) определяет несколько уведомлений (`NOTIFICATION_POSTINITIALIZE` и `NOTIFICATION_PREDELETE`). Наследующие классы, такие как [Node](type-Node.md), определяют гораздо больше уведомлений, которые также принимаются этим методом.
**Примечание:** В отличие от других виртуальных методов, этот метод вызывается автоматически для каждого скрипта, который его переопределяет. Это означает, что базовую реализацию не следует вызывать через `super` в GDScript или его эквиваленты в других языках. Порядок вызова зависит от аргумента `reversed` метода `notification` и варьируется для разных уведомлений. Большинство уведомлений отправляются в прямом порядке (т.е. сначала класс Object, затем наиболее производный класс).

<a id="entry-88a8d4bcbb2b75"></a>

### `_property_can_revert(property: StringName) → bool`

[object.h, строка 546](../source/core/08af97e13610bb.html#f43)

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить поведение отмены для заданного свойства `property`. Должен возвращать `true`, если свойство `property` имеет пользовательское значение по умолчанию и может быть отменено в панели инспектора. Используйте `_property_get_revert`, чтобы указать значение по умолчанию для свойства `property`.
**Примечание:** Этот метод должен возвращать согласованное значение независимо от текущего значения свойства `property`.
**Примечание:** В отличие от других виртуальных методов, этот метод вызывается автоматически для каждого скрипта, который его переопределяет. Это означает, что базовая реализация не должна вызываться через `super` в GDScript или его эквивалентах в других языках. Сначала будет вызван самый нижний подкласс, а последующие вызовы будут происходить по иерархии классов. Цепочка вызовов остановится на первом классе, который вернет `true`.

<a id="entry-a6d31c1a616d42"></a>

### `_property_get_revert(property: StringName) → Variant`

[object.h, строка 547](../source/core/08af97e13610bb.html#f44)

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить поведение отмены для заданного свойства `property`. Должен возвращать значение по умолчанию для свойства `property`. Если значение по умолчанию отличается от текущего значения свойства `property`, в панели инспектора отображается значок отмены.
**Примечание:** Для вызова этого метода также необходимо переопределить метод `_property_can_revert`.
**Примечание:** В отличие от других виртуальных методов, этот метод вызывается автоматически для каждого скрипта, который его переопределяет. Это означает, что базовую реализацию не следует вызывать через `super` в GDScript или его эквиваленты в других языках. Сначала будет вызван самый нижний подкласс, а последующие вызовы будут происходить по иерархии классов. Цепочка вызовов остановится на первом классе, который вернет значение, отличное от `null`.

<a id="entry-ec98bcec16cce5"></a>

### `_set(property: StringName, value: Variant) → bool`

[object.h, строка 542](../source/core/08af97e13610bb.html#f39)

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить поведение `set`. Он должен устанавливать `property` в `value` и возвращать `true` или `false`, если `property` должен обрабатываться обычным образом. *Точный* способ установки `property` зависит от реализации этого метода.
В сочетании с `_get` и `_get_property_list` этот метод позволяет определять пользовательские свойства, что особенно полезно для плагинов редактора.
**Примечание:** Этот метод не вызывается при установке встроенных свойств объекта, включая свойства, определенные с помощью `@GDScript.@export`.



```gdscript
var internal_data = {}

func _set(property, value):
	if property == "fake_property":
		# Сохранение значения в fake_property.
		internal_data["fake_property"] = value
		return true
	return false

func _get_property_list():
	return [
		{ "name": "fake_property", "type": TYPE_INT }
	]
```




```csharp
private Godot.Collections.Dictionary _internalData = new Godot.Collections.Dictionary();

public override bool _Set(StringName property, Variant value)
{
	if (property == "FakeProperty")
	{
		// Сохранение значения в FakeProperty.
		_internalData["FakeProperty"] = value;
		return true;
	}

	return false;
}

public override Godot.Collections.Array<Godot.Collections.Dictionary> _GetPropertyList()
{
	return
	[
		new Godot.Collections.Dictionary()
		{
			{ "name", "FakeProperty" },
			{ "type", (int)Variant.Type.Int },
		},
	];
}
```



**Примечание:** В отличие от других виртуальных методов, этот метод вызывается автоматически для каждого скрипта, который его переопределяет. Это означает, что базовую реализацию не следует вызывать через `super` в GDScript или его эквивалентах в других языках. Первым будет вызван самый нижний подкласс, а последующие вызовы будут происходить по иерархии классов. Цепочка вызовов остановится на первом классе, который вернет `true`.

<a id="entry-b95d47707ab07c"></a>

### `_to_string() → String`

[object.cpp, строка 1832](../source/core/7b1b6d9ebe2a4e.html#f91)

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить возвращаемое значение метода `to_string` и, следовательно, представление объекта как [String](type-String.md).


```
func _to_string():
	return "Welcome to Godot 4!"

func _init():
	print(self)       # Выводит "Welcome to Godot 4!"
	var a = str(self) # a это "Welcome to Godot 4!"
```

<a id="entry-6293bb69e75e71"></a>

### `_validate_property(property: Dictionary) → void`

[object.h, строка 545](../source/core/08af97e13610bb.html#f42)

Модификаторы `virtual`

Переопределите этот метод, чтобы настроить существующие свойства. Каждая информация о свойствах проходит через этот метод, за исключением свойств, добавленных с помощью `_get_property_list`. Содержимое словаря такое же, как в `_get_property_list`.



```gdscript
@tool
extends Node

@export var is_number_editable: bool:
	set(value):
		is_number_editable = value
		notify_property_list_changed()
@export var number: int

func _validate_property(property: Dictionary):
	if property.name == "number" and not is_number_editable:
		property.usage |= PROPERTY_USAGE_READ_ONLY
```




```csharp
[Tool]
public partial class MyNode : Node
{
	private bool _isNumberEditable;

	[Export]
	public bool IsNumberEditable
	{
		get => _isNumberEditable;
		set
		{
			_isNumberEditable = value;
			NotifyPropertyListChanged();
		}
	}

	[Export]
	public int Number { get; set; }

	public override void _ValidateProperty(Godot.Collections.Dictionary property)
	{
		if (property["name"].AsStringName() == PropertyName.Number && !IsNumberEditable)
		{
			var usage = property["usage"].As<PropertyUsageFlags>() | PropertyUsageFlags.ReadOnly;
			property["usage"] = (int)usage;
		}
	}
}
```

<a id="entry-a7faa6b18b22e1"></a>

### `add_user_signal(signal: String, arguments: Array = []) → void`

[object.cpp, строка 1107](../source/core/7b1b6d9ebe2a4e.html#f50)

Добавляет определяемый пользователем сигнал с именем `signal`. Необязательные аргументы для сигнала могут быть добавлены как [Array](type-Array.md) словарей, каждый из которых определяет `name` [String](type-String.md) и `type` [int](type-int.md) (см. `Variant.Type`). См. также `has_user_signal` и `remove_user_signal`.



```gdscript
add_user_signal("hurt", [
	{ "name": "damage", "type": TYPE_INT },
	{ "name": "source", "type": TYPE_OBJECT }
])
```




```csharp
AddUserSignal("Hurt",
[
	new Godot.Collections.Dictionary()
	{
		{ "name", "damage" },
		{ "type", (int)Variant.Type.Int },
	},
	new Godot.Collections.Dictionary()
	{
		{ "name", "source" },
		{ "type", (int)Variant.Type.Object },
	},
]);
```

<a id="entry-21216068c505ed"></a>

### `call(method: StringName) → Variant`

[object.h, строка 707](../source/core/08af97e13610bb.html#f79)

Модификаторы `vararg`

Вызывает метод `method` для объекта и возвращает результат. Этот метод поддерживает переменное количество аргументов, поэтому параметры могут быть переданы в виде списка, разделенного запятыми.



```gdscript
var node = Node3D.new()
node.call("rotate", Vector3(1.0, 0.0, 0.0), 1.571)
```




```csharp
var node = new Node3D();
node.Call(Node3D.MethodName.Rotate, new Vector3(1f, 0f, 0f), 1.571f);
```



**Примечание:** В C# `method` должен быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-092a820e6f49d4"></a>

### `call_deferred(method: StringName) → Variant`

[object.h, строка 792](../source/core/08af97e13610bb.html#f83)

Модификаторы `vararg`

Вызывает метод `method` объекта во время простоя. Всегда возвращает `null`, **не** результат метода.
Простой происходит в основном в конце кадров процесса и физики. В это время отложенные вызовы будут выполняться до тех пор, пока их не останется, что означает, что вы можете откладывать вызовы из других отложенных вызовов, и они все равно будут выполняться в текущем цикле простоя. Это означает, что вы не должны вызывать отложенный метод из самого себя (или из метода, вызываемого им), так как это вызывает бесконечную рекурсию так же, как если бы вы вызвали метод напрямую.
Этот метод поддерживает переменное количество аргументов, поэтому параметры можно передавать в виде списка, разделенного запятыми.



```gdscript
var node = Node3D.new()
node.call_deferred("rotate", Vector3(1.0, 0.0, 0.0), 1.571)
```




```csharp
var node = new Node3D();
node.CallDeferred(Node3D.MethodName.Rotate, new Vector3(1f, 0f, 0f), 1.571f);
```



Для методов, отложенных из одного и того же потока, порядок выполнения в свободное время идентично порядку вызова `call_deferred`.
См. также `Callable.call_deferred`.
**Примечание:** В C# `method` должен быть в формате snake_case при обращении к встроенным методам Godot. Предпочтительнее использовать имена, предоставляемые классом `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.
**Примечание:** Если вы хотите отложить вызов функции на кадр, обратитесь к сигналам `SceneTree.process_frame` и `SceneTree.physics_frame`.


```
var node = Node3D.new()
# Создайте вызываемый Callable объект и привяжите его аргументы к вызову функции rotate() узла.
var callable = node.rotate.bind(Vector3(1.0, 0.0, 0.0), 1.571)
# Свяжите вызываемую функцию с сигналом process_frame, чтобы она вызывалась в следующем кадре процесса.
# CONNECT_ONE_SHOT гарантирует, что она будет вызвана только один раз, а не в каждом кадре.
get_tree().process_frame.connect(callable, CONNECT_ONE_SHOT)
```

<a id="entry-11bde1fade8fb7"></a>

### `callv(method: StringName, arg_array: Array) → Variant`

[object.cpp, строка 750](../source/core/7b1b6d9ebe2a4e.html#f31)

Вызывает `method` на объекте и возвращает результат. В отличие от `call`, этот метод ожидает, что все параметры будут содержаться внутри `arg_array`.



```gdscript
var node = Node3D.new()
node.callv("rotate", [Vector3(1.0, 0.0, 0.0), 1.571])
```




```csharp
var node = new Node3D();
node.Callv(Node3D.MethodName.Rotate, [new Vector3(1f, 0f, 0f), 1.571f]);
```



**Примечание:** В C# `method` должен быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-6a497e4ca65b8f"></a>

### `can_translate_messages() → bool`

[object.h, строка 816](../source/core/08af97e13610bb.html#f85)

Модификаторы `const`

Возвращает `true`, если объекту разрешено переводить сообщения с помощью `tr` и `tr_n`. См. также `set_message_translation`.

<a id="entry-20a5465979e3cd"></a>

### `cancel_free() → void`

[object.cpp, строка 216](../source/core/7b1b6d9ebe2a4e.html#f12)

Если этот метод вызывается во время `NOTIFICATION_PREDELETE`, этот объект отклонит освобождение и останется выделенным. Это в основном внутренняя функция, используемая для обработки ошибок, чтобы пользователь не освобождал объекты, когда они не предназначены для этого.

<a id="entry-a72b1d59c80d2e"></a>

### `connect(signal: StringName, callable: Callable, flags: int = 0) → int`

[object.cpp, строка 1518](../source/core/7b1b6d9ebe2a4e.html#f68)

Перечисление результата `Error`

Соединяет `signal` по имени с `callable`. Для настройки поведения соединения можно также добавить необязательные `flags` (см. константы `ConnectFlags`).
К одному и тому же [Callable](type-Callable.md) сигнал может быть подключен только один раз. Если сигнал уже подключен, этот метод возвращает `ERR_INVALID_PARAMETER` и генерирует ошибку, если только сигнал не подключен с `CONNECT_REFERENCE_COUNTED`. Чтобы предотвратить это, сначала используйте `is_connected` для проверки существующих соединений.
**Примечание:** Если объект `callable` освобождается, соединение будет потеряно.
**Примечание:** В GDScript обычно рекомендуется подключать сигналы с помощью `Signal.connect`.
**Примечание:** Этот метод, как и все другие методы, связанные с сигналами, являются потокобезопасными.

<a id="entry-58e5a5639d3a2a"></a>

### `disconnect(signal: StringName, callable: Callable) → void`

[object.cpp, строка 1627](../source/core/7b1b6d9ebe2a4e.html#f71)

Отключает `signal` по имени от заданного `callable`. Если соединение не существует, генерирует ошибку. Используйте `is_connected`, чтобы убедиться, что соединение существует.

<a id="entry-aaefcd3e318e53"></a>

### `emit_signal(signal: StringName) → int`

[object.h, строка 767](../source/core/08af97e13610bb.html#f82)

Модификаторы `vararg`

Перечисление результата `Error`

Выдает заданный `signal` по имени. Сигнал должен существовать, поэтому он должен быть встроенным сигналом этого класса или одного из его унаследованных классов, или определяемым пользователем сигналом (см. `add_user_signal`). Этот метод поддерживает переменное количество аргументов, поэтому параметры можно передавать в виде списка, разделенного запятыми.
Возвращает `ERR_UNAVAILABLE`, если `signal` не существует или параметры недопустимы.



```gdscript
emit_signal("hit", "sword", 100)
emit_signal("game_over")
```




```csharp
EmitSignal(SignalName.Hit, "sword", 100);
EmitSignal(SignalName.GameOver);
```



**Примечание:** В C# `signal` должен быть в snake_case при ссылке на встроенные сигналы Godot. Предпочитайте использовать имена, представленные в классе `SignalName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-237ddddc5963ec"></a>

### `free() → void`

keywords `delete, remove, kill, die`

Удаляет объект из памяти. Существующие ранее ссылки на объект становятся недействительными, и любая попытка доступа к ним приведет к ошибке выполнения. Проверка ссылок с помощью `@GlobalScope.is_instance_valid` вернет `false`. Это эквивалентно функции `memdelete` в GDExtension C++.

<a id="entry-fda9bb4e9d2d37"></a>

### `get(property: StringName) → Variant`

[object.cpp, строка 316](../source/core/7b1b6d9ebe2a4e.html#f16)

Модификаторы `const`

Возвращает значение [Variant](type-Variant.md) указанного `property`. Если `property` не существует, этот метод возвращает `null`.



```gdscript
var node = Node2D.new()
node.rotation = 1.5
var a = node.get("rotation") # а равно 1,5
```




```csharp
var node = new Node2D();
node.Rotation = 1.5f;
var a = node.Get(Node2D.PropertyName.Rotation); // а равно 1,5
```



**Примечание:** В C# `property` должно быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-b85e43d87e7e49"></a>

### `get_class() → String`

[object.h, строка 673](../source/core/08af97e13610bb.html#f76)

Модификаторы `const`

Возвращает встроенное имя класса объекта в виде [String](type-String.md). См. также `is_class`.
**Примечание:** Этот метод игнорирует объявления `class_name`. Если скрипт этого объекта определил `class_name`, вместо этого возвращается базовое встроенное имя класса.

<a id="entry-58fcf34d7942ad"></a>

### `get_incoming_connections() → Dictionary[]`

Модификаторы `const`

Возвращает [Array](type-Array.md) соединений сигналов, полученных этим объектом. Каждое соединение представлено как [Dictionary](type-Dictionary.md), который содержит три записи:
- `signal` — ссылка на [Signal](type-Signal.md);
- `callable` — ссылка на [Callable](type-Callable.md);
- `flags` — комбинация `ConnectFlags`.

<a id="entry-8e3e196a316a7f"></a>

### `get_indexed(property_path: NodePath) → Variant`

[object.cpp, строка 451](../source/core/7b1b6d9ebe2a4e.html#f18)

Модификаторы `const`

Получает свойство объекта, индексированное заданным `property_path`. Путь должен быть [NodePath](type-NodePath.md) относительно текущего объекта и может использовать символ двоеточия (`:`) для доступа к вложенным свойствам.
**Примеры:** `"position:x"` или `"material:next_pass:blend_mode"`.



```gdscript
var node = Node2D.new()
node.position = Vector2(5, -10)
var a = node.get_indexed("position")   # а — это Vector2(5, -10)
var b = node.get_indexed("position:y") # b это -10
```




```csharp
var node = new Node2D();
node.Position = new Vector2(5, -10);
var a = node.GetIndexed("position");   // а — это Vector2(5, -10)
var b = node.GetIndexed("position:y"); // b это -10
```



**Примечание:** В C# `property_path` должен быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.
**Примечание:** Этот метод не поддерживает фактические пути к узлам в [SceneTree](type-SceneTree.md), только пути подсвойств. В контексте узлов используйте вместо этого `Node.get_node_and_resource`.

<a id="entry-5c880ef1b0406f"></a>

### `get_instance_id() → int`

[object.h, строка 633](../source/core/08af97e13610bb.html#f69)

Модификаторы `const`

Возвращает уникальный идентификатор экземпляра объекта. Этот идентификатор можно сохранить в [EncodedObjectAsID](type-EncodedObjectAsID.md) и использовать для извлечения этого экземпляра объекта с помощью `@GlobalScope.instance_from_id`.
**Примечание:** Этот идентификатор полезен только во время текущего сеанса. Он не будет соответствовать похожему объекту, если идентификатор будет отправлен по сети или загружен из файла позднее.

<a id="entry-6a71f04f1f653a"></a>

### `get_meta(name: StringName, default: Variant = null) → Variant`

[object.cpp, строка 1048](../source/core/7b1b6d9ebe2a4e.html#f43)

Модификаторы `const`

Возвращает значение метаданных объекта для заданной записи `name`. Если запись не существует, возвращает `default`. Если `default` равен `null`, также генерируется ошибка.
**Примечание:** Имя метаданных должно быть допустимым идентификатором согласно методу `StringName.is_valid_identifier`.
**Примечание:** Метаданные, имя которых начинается с подчеркивания (`_`), считаются доступными только для редактора. Метаданные, доступные только для редактора, не отображаются в Инспекторе и не должны редактироваться, хотя их все равно можно найти с помощью этого метода.

<a id="entry-5c0f806bd762be"></a>

### `get_meta_list() → StringName[]`

[object.cpp, строка 1101](../source/core/7b1b6d9ebe2a4e.html#f49)

Модификаторы `const`

Возвращает имена записей метаданных объекта в виде [Array](type-Array.md) из [StringName](type-StringName.md).

<a id="entry-01c66adb585722"></a>

### `get_method_argument_count(method: StringName) → int`

[object.cpp, строка 681](../source/core/7b1b6d9ebe2a4e.html#f28)

Модификаторы `const`

Возвращает количество аргументов указанного `method` по имени.
**Примечание:** В C# `method` должен быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-95ed4145e45718"></a>

### `get_method_list() → Dictionary[]`

[object.cpp, строка 606](../source/core/7b1b6d9ebe2a4e.html#f23)

Модификаторы `const`

Возвращает методы этого объекта и их сигнатуры как [Array](type-Array.md) словарей. Каждый [Dictionary](type-Dictionary.md) содержит следующие записи:
- `name` — имя метода, как [String](type-String.md);
- `args` — [Array](type-Array.md) словарей, представляющих аргументы;
- `default_args` — аргументы по умолчанию как [Array](type-Array.md) вариантов;
- `flags` — комбинация `MethodFlags`;
- `id` — внутренний идентификатор метода [int](type-int.md);
- `return` — возвращаемое значение, как [Dictionary](type-Dictionary.md);
**Примечание:** Словари `args` и `return` форматируются идентично результатам `get_property_list`, хотя используются не все записи.

<a id="entry-49bd48045caece"></a>

### `get_property_list() → Dictionary[]`

[object.cpp, строка 475](../source/core/7b1b6d9ebe2a4e.html#f19)

Модификаторы `const`

Возвращает список свойств объекта как [Array](type-Array.md) словарей. Каждый [Dictionary](type-Dictionary.md) содержит следующие записи:
- `name` — имя свойства, как [String](type-String.md);
- `class_name` — пустой [StringName](type-StringName.md), если свойство не является `TYPE_OBJECT` и не наследуется от класса;
- `type` — тип свойства, как [int](type-int.md) (см. `Variant.Type`);
- `hint` — *как* свойство должно редактироваться (см. `PropertyHint`);
- `hint_string` зависит от подсказки (см. `PropertyHint`);
- `usage` — комбинация `PropertyUsageFlags`.
**Примечание:** В GDScript все члены класса рассматриваются как свойства. В C# и GDExtension может потребоваться явно пометить члены класса как свойства Godot с помощью декораторов или атрибутов.

<a id="entry-98039c1e78fb2a"></a>

### `get_script() → Variant`

[object.cpp, строка 1010](../source/core/7b1b6d9ebe2a4e.html#f40)

Модификаторы `const`

Возвращает экземпляр [Script](type-Script.md) объекта или `null`, если скрипт не прикреплен.

<a id="entry-585d294f37971f"></a>

### `get_signal_connection_list(signal: StringName) → Dictionary[]`

[object.cpp, строка 1468](../source/core/7b1b6d9ebe2a4e.html#f64)

Модификаторы `const`

Возвращает [Array](type-Array.md) соединений для заданного имени `signal`. Каждое соединение представлено как [Dictionary](type-Dictionary.md), содержащий три записи:
- `signal` — ссылка на [Signal](type-Signal.md);
- `callable` — ссылка на подключенный [Callable](type-Callable.md);
- `flags` — комбинация `ConnectFlags`.

<a id="entry-8c70ebf777b5fb"></a>

### `get_signal_list() → Dictionary[]`

[object.cpp, строка 1438](../source/core/7b1b6d9ebe2a4e.html#f62)

Модификаторы `const`

Возвращает список существующих сигналов в виде массива словарей.
**Примечание:** Из-за особенностей реализации каждый словарь имеет формат, очень похожий на возвращаемые значения метода `get_method_list`.

<a id="entry-75e1cbaec8afd3"></a>

### `get_translation_domain() → StringName`

[object.cpp, строка 1721](../source/core/7b1b6d9ebe2a4e.html#f80)

Модификаторы `const`

Возвращает имя домена перевода, используемого `tr` и `tr_n`. См. также [TranslationServer](type-TranslationServer.md).

<a id="entry-b959dc46b47249"></a>

### `has_connections(signal: StringName) → bool`

[object.cpp, строка 1607](../source/core/7b1b6d9ebe2a4e.html#f70)

Модификаторы `const`

Возвращает `true`, если существует какое-либо соединение по заданному имени `signal`.
**Примечание:** В C# `signal` должен быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `SignalName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-60f833ccdd8139"></a>

### `has_meta(name: StringName) → bool`

[object.cpp, строка 1014](../source/core/7b1b6d9ebe2a4e.html#f41)

Модификаторы `const`

Возвращает `true`, если найдена запись метаданных с указанным `name`. См. также `get_meta`, `set_meta` и `remove_meta`.
**Примечание:** Имя метаданных должно быть допустимым идентификатором согласно методу `StringName.is_valid_identifier`.
**Примечание:** Метаданные, имя которых начинается с подчеркивания (`_`), считаются доступными только для редактора. Доступные только для редактора метаданные не отображаются в Инспекторе и не должны редактироваться, хотя их все равно можно найти с помощью этого метода.

<a id="entry-d6cd72f3d68ac8"></a>

### `has_method(method: StringName) → bool`

[object.cpp, строка 655](../source/core/7b1b6d9ebe2a4e.html#f26)

Модификаторы `const`

Возвращает `true`, если заданное имя `method` существует в объекте.
**Примечание:** В C# `method` должно быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-82718ce4e6fa9b"></a>

### `has_signal(signal: StringName) → bool`

[object.cpp, строка 1422](../source/core/7b1b6d9ebe2a4e.html#f61)

Модификаторы `const`

Возвращает `true`, если заданное имя `signal` существует в объекте.
**Примечание:** В C# `signal` должен быть в snake_case при ссылке на встроенные сигналы Godot. Предпочитайте использовать имена, представленные в классе `SignalName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-71834caa23659b"></a>

### `has_user_signal(signal: StringName) → bool`

Модификаторы `const`

Возвращает `true`, если заданное пользователем имя `signal` существует. Включаются только сигналы, добавленные с помощью `add_user_signal`. См. также `remove_user_signal`.

<a id="entry-e49d3069f52de9"></a>

### `is_blocking_signals() → bool`

[object.cpp, строка 2011](../source/core/7b1b6d9ebe2a4e.html#f97)

Модификаторы `const`

Возвращает `true`, если объект блокирует передачу своих сигналов. См. `set_block_signals`.

<a id="entry-7c30ca61279a3d"></a>

### `is_class(class: StringName) → bool`

[object.cpp, строка 2112](../source/core/7b1b6d9ebe2a4e.html#f105)

Модификаторы `const`

Возвращает `true`, если объект наследуется от указанного `class`. См. также `get_class`.



```gdscript
var sprite2d = Sprite2D.new()
sprite2d.is_class("Sprite2D") # Возвращает true
sprite2d.is_class("Node")     # Возвращает true
sprite2d.is_class("Node3D")   # Возвращает false
```




```csharp
var sprite2D = new Sprite2D();
sprite2D.IsClass("Sprite2D"); // Возвращает true
sprite2D.IsClass("Node");     // Возвращает true
sprite2D.IsClass("Node3D");   // Возвращает false
```



**Примечание:** Этот метод игнорирует объявления `class_name` в скрипте объекта.

<a id="entry-2f7cb9eca36128"></a>

### `is_connected(signal: StringName, callable: Callable) → bool`

[object.cpp, строка 1586](../source/core/7b1b6d9ebe2a4e.html#f69)

Модификаторы `const`

Возвращает `true`, если существует связь между заданным именем `signal` и `callable`.
**Примечание:** В C# `signal` должен быть в snake_case при ссылке на встроенные сигналы Godot. Предпочитайте использовать имена, представленные в классе `SignalName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-d3ff46e624d174"></a>

### `is_queued_for_deletion() → bool`

[object.cpp, строка 2084](../source/core/7b1b6d9ebe2a4e.html#f100)

Модификаторы `const`

Возвращает `true`, если для объекта был вызван метод `Node.queue_free` или `SceneTree.queue_delete`.
**Примечание:** Этот метод не возвращает `true` для дочерних узлов, для которых был вызван `Node.queue_free`, даже если они будут освобождены вместе с родительским узлом.

<a id="entry-dc9b8bbd531fa1"></a>

### `notification(what: int, reversed: bool = false) → void`

[object.h, строка 721](../source/core/08af97e13610bb.html#f80)

Отправляет заданное уведомление `what` всем классам, унаследованным объектом, вызывая вызовы `_notification`, начиная с наивысшего предка (класса [Object](type-Object.md)) и спускаясь к скрипту объекта.
Если `reversed` равен `true`, порядок вызовов меняется на обратный.



```gdscript
var player = Node2D.new()
player.set_script(load("res://player.gd"))

player.notification(NOTIFICATION_ENTER_TREE)
# Порядок вызовов следующий: Object -> Node -> Node2D -> player.gd.

player.notification(NOTIFICATION_ENTER_TREE, true)
# Порядок вызовов следующий: player.gd -> Node2D -> Node -> Object.
```




```csharp
var player = new Node2D();
player.SetScript(GD.Load("res://player.gd"));

player.Notification(NotificationEnterTree);
// Порядок вызовов следующий: GodotObject -> Node -> Node2D -> player.gd.

player.Notification(NotificationEnterTree, true);
// Порядок вызовов следующий: player.gd -> Node2D -> Node -> GodotObject.
```

<a id="entry-91da33de3cb6ba"></a>

### `notify_property_list_changed() → void`

[object.cpp, строка 1828](../source/core/7b1b6d9ebe2a4e.html#f90)

Выдает сигнал `property_list_changed`. В основном он используется для обновления редактора, чтобы плагины Inspector и editor были обновлены должным образом.

<a id="entry-89619029ceac78"></a>

### `property_can_revert(property: StringName) → bool`

[object.cpp, строка 569](../source/core/7b1b6d9ebe2a4e.html#f21)

Модификаторы `const`

Возвращает `true`, если заданное `property` имеет пользовательское значение по умолчанию. Используйте `property_get_revert`, чтобы получить значение по умолчанию для `property`.
**Примечание:** Этот метод используется панелью инспектора для отображения значка возврата. Объект должен реализовать `_property_can_revert` для настройки значения по умолчанию. Если `_property_can_revert` не реализован, этот метод возвращает `false`.

<a id="entry-78601a0708c33b"></a>

### `property_get_revert(property: StringName) → Variant`

[object.cpp, строка 585](../source/core/7b1b6d9ebe2a4e.html#f22)

Модификаторы `const`

Возвращает пользовательское значение по умолчанию для указанного `property`. Используйте `property_can_revert`, чтобы проверить, имеет ли `property` пользовательское значение по умолчанию.
**Примечание:** Этот метод используется панелью инспектора для отображения значка возврата. Объект должен реализовать `_property_get_revert` для настройки значения по умолчанию. Если `_property_get_revert` не реализован, этот метод возвращает `null`.

<a id="entry-a28d6d8bc622f8"></a>

### `remove_meta(name: StringName) → void`

[object.cpp, строка 1059](../source/core/7b1b6d9ebe2a4e.html#f44)

Удаляет указанную запись `name` из метаданных объекта. См. также `has_meta`, `get_meta` и `set_meta`.
**Примечание:** Имя метаданных должно быть допустимым идентификатором согласно методу `StringName.is_valid_identifier`.
**Примечание:** Метаданные, имя которых начинается с подчеркивания (`_`), считаются доступными только для редактора. Доступные только для редактора метаданные не отображаются в Инспекторе и не должны редактироваться, хотя их все равно можно найти с помощью этого метода.

<a id="entry-ec234c2cf620fa"></a>

### `remove_user_signal(signal: StringName) → void`

Удаляет указанный пользовательский сигнал `signal` из объекта. См. также `add_user_signal` и `has_user_signal`.

<a id="entry-7d0e302318ffb6"></a>

### `set(property: StringName, value: Variant) → void`

[object.cpp, строка 233](../source/core/7b1b6d9ebe2a4e.html#f15)

Назначает `value` заданному `property`. Если свойство не существует или тип заданного `value` не совпадает, ничего не происходит.



```gdscript
var node = Node2D.new()
node.set("global_scale", Vector2(8, 2.5))
print(node.global_scale) # Prints (8.0, 2.5)
```




```csharp
var node = new Node2D();
node.Set(Node2D.PropertyName.GlobalScale, new Vector2(8, 2.5f));
GD.Print(node.GlobalScale); // Prints (8, 2.5)
```



**Примечание:** В C# `property` должно быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-95a26f82accbe2"></a>

### `set_block_signals(enable: bool) → void`

[object.cpp, строка 2007](../source/core/7b1b6d9ebe2a4e.html#f96)

Если установлено значение `true`, объект становится неспособным испускать сигналы. Таким образом, `emit_signal` и сигнальные соединения не будут работать, пока не будет установлено значение `false`.

<a id="entry-250985aa6687e3"></a>

### `set_deferred(property: StringName, value: Variant) → void`

[object.cpp, строка 2003](../source/core/7b1b6d9ebe2a4e.html#f95)

Назначает `value` заданному `property` в конце текущего кадра. Это эквивалентно вызову `set` через `call_deferred`.



```gdscript
var node = Node2D.new()
add_child(node)

node.rotation = 1.5
node.set_deferred("rotation", 3.0)
print(node.rotation) # Prints 1.5

await get_tree().process_frame
print(node.rotation) # Prints 3.0
```




```csharp
var node = new Node2D();
node.Rotation = 1.5f;
node.SetDeferred(Node2D.PropertyName.Rotation, 3f);
GD.Print(node.Rotation); // Prints 1.5

await ToSignal(GetTree(), SceneTree.SignalName.ProcessFrame);
GD.Print(node.Rotation); // Prints 3.0
```



**Примечание:** В C# `property` должно быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-c08ced688dc044"></a>

### `set_indexed(property_path: NodePath, value: Variant) → void`

[object.cpp, строка 392](../source/core/7b1b6d9ebe2a4e.html#f17)

Назначает новое `value` свойству, идентифицированному `property_path`. Путь должен быть [NodePath](type-NodePath.md) относительно этого объекта и может использовать символ двоеточия (`:`) для доступа к вложенным свойствам.



```gdscript
var node = Node2D.new()
node.set_indexed("position", Vector2(42, 0))
node.set_indexed("position:y", -10)
print(node.position) # Prints (42.0, -10.0)
```




```csharp
var node = new Node2D();
node.SetIndexed("position", new Vector2(42, 0));
node.SetIndexed("position:y", -10);
GD.Print(node.Position); // Prints (42, -10)
```



**Примечание:** В C# `property_path` должен быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-6bf0b7fcb3b639"></a>

### `set_message_translation(enable: bool) → void`

[object.h, строка 815](../source/core/08af97e13610bb.html#f84)

Если установлено значение `true`, позволяет объекту переводить сообщения с помощью `tr` и `tr_n`. Включено по умолчанию. См. также `can_translate_messages`.

<a id="entry-4142c0aef2eb61"></a>

### `set_meta(name: StringName, value: Variant) → void`

[object.cpp, строка 1018](../source/core/7b1b6d9ebe2a4e.html#f42)

Добавляет или изменяет запись `name` внутри метаданных объекта. Метаданные `value` могут быть любым [Variant](type-Variant.md), хотя некоторые типы не могут быть сериализованы правильно.
Если `value` равно `null`, запись удаляется. Это эквивалентно использованию `remove_meta`. См. также `has_meta` и `get_meta`.
**Примечание:** Имя метаданных должно быть допустимым идентификатором согласно методу `StringName.is_valid_identifier`.
**Примечание:** Метаданные, имя которых начинается с подчеркивания (`_`), считаются доступными только для редактора. Метаданные, доступные только для редактора, не отображаются в Инспекторе и не должны редактироваться, хотя их все равно можно найти с помощью этого метода.

<a id="entry-5b8fad307fa313"></a>

### `set_script(script: Variant) → void`

[object.cpp, строка 968](../source/core/7b1b6d9ebe2a4e.html#f38)

Прикрепляет `script` к объекту и создает его экземпляр. В результате вызывается `_init` скрипта. [Script](type-Script.md) используется для расширения функциональности объекта.
Если скрипт уже существует, его экземпляр отсоединяется, а его значения свойств и состояние теряются. Встроенные значения свойств по-прежнему сохраняются.

<a id="entry-41c41f63d55a11"></a>

### `set_translation_domain(domain: StringName) → void`

[object.cpp, строка 1725](../source/core/7b1b6d9ebe2a4e.html#f81)

Устанавливает имя домена перевода, используемого `tr` и `tr_n`. См. также [TranslationServer](type-TranslationServer.md).

<a id="entry-4965745eae4ef6"></a>

### `to_string() → String`

[object.cpp, строка 948](../source/core/7b1b6d9ebe2a4e.html#f37)

Возвращает [String](type-String.md), представляющую объект. По умолчанию `"<ClassName#RID>"`. Переопределите `_to_string`, чтобы настроить строковое представление объекта.

<a id="entry-a8daf955d20327"></a>

### `tr(message: StringName, context: StringName = &"") → String`

[object.cpp, строка 1729](../source/core/7b1b6d9ebe2a4e.html#f82)

Модификаторы `const`

Переводит `message`, используя каталоги перевода, настроенные в настройках проекта. Для помощи с переводом можно указать дополнительный `context`. Обратите внимание, что большинство узлов [Control](type-Control.md) автоматически переводят свои строки, поэтому этот метод в основном полезен для форматированных строк или нарисованного текста.
Если `can_translate_messages` равен `false` или перевод недоступен, этот метод возвращает `message` без изменений. См. `set_message_translation`.
Подробные примеры см. в [Интернационализация игр](../manual/tutorials/i18n/internationalizing_games.html).
**Примечание:** Этот метод нельзя использовать без экземпляра [Object](type-Object.md), так как для него требуется метод `can_translate_messages`. Чтобы перевести строки в статическом контексте, используйте `TranslationServer.translate`.

<a id="entry-1d04ccea6d7a88"></a>

### `tr_n(message: StringName, plural_message: StringName, n: int, context: StringName = &"") → String`

[object.cpp, строка 1738](../source/core/7b1b6d9ebe2a4e.html#f83)

Модификаторы `const`

Переводит `message` или `plural_message`, используя каталоги перевода, настроенные в настройках проекта. Для помощи с переводом можно указать дополнительный `context`.
Если `can_translate_messages` равен `false` или перевод недоступен, этот метод возвращает `message` или `plural_message` без изменений. См. `set_message_translation`.
`n` — это номер или количество темы сообщения. Он используется системой перевода для получения правильной формы множественного числа для текущего языка.
Подробные примеры см. в [Локализация с использованием gettext](../manual/tutorials/i18n/localization_using_gettext.html).
**Примечание:** Отрицательные и [float](type-float.md) числа могут неправильно применяться к некоторым исчисляемым темам. Рекомендуется обрабатывать эти случаи с помощью `tr`.
**Примечание:** Этот метод нельзя использовать без экземпляра [Object](type-Object.md), так как он требует метод `can_translate_messages`. Для перевода строк в статическом контексте используйте `TranslationServer.translate_plural`.

## Сигналы

<a id="entry-1ba5b4847678d3"></a>

### `property_list_changed()`

Вызывается при вызове `notify_property_list_changed`.

<a id="entry-74d102993265c0"></a>

### `script_changed()`

Вызывается при изменении скрипта объекта.
**Примечание:** Когда вызывается этот сигнал, новый скрипт еще не инициализирован. Если вам нужно получить доступ к новому скрипту, отложите подключения к этому сигналу с помощью `CONNECT_DEFERRED`.

## Константы и перечисления

<a id="entry-ef8840b9f96556"></a>

### `NOTIFICATION_POSTINITIALIZE`

Значение `0`

Уведомление получено при инициализации объекта, до присоединения его скрипта. Используется внутренне.

<a id="entry-739a4e2e7c469d"></a>

### `NOTIFICATION_PREDELETE`

Значение `1`

Уведомление, полученное, когда объект собирается быть удален. Может использоваться как деструкторы в объектно-ориентированных языках программирования.
Это уведомление отправляется в обратном порядке.

<a id="entry-52120b480fa3e0"></a>

### `NOTIFICATION_EXTENSION_RELOADED`

Значение `2`

Уведомление получено, когда объект завершает горячую перезагрузку. Это уведомление отправляется только для классов расширений и производных.

<a id="entry-2a4bcf4cbd3d42"></a>

### `CONNECT_DEFERRED`

Значение `1` · Перечисление `ConnectFlags` · Битовая маска `true`

Отложенные соединения активируют свои [Callable](type-Callable.md) во время простоя (в конце кадра), а не мгновенно.

<a id="entry-45bd029c330354"></a>

### `CONNECT_PERSIST`

Значение `2` · Перечисление `ConnectFlags` · Битовая маска `true`

Сохраняющиеся соединения сигналов сохраняются при сериализации объекта (например, при использовании `PackedScene.pack`). В редакторе соединения, созданные через панель сигналов, всегда сохраняются.
**Примечание:** Соединения с лямбда-функциями (то есть, когда код функции встроен в вызов `connect`) не могут быть сделаны постоянными.

<a id="entry-b36b394e11a7e9"></a>

### `CONNECT_ONE_SHOT`

Значение `4` · Перечисление `ConnectFlags` · Битовая маска `true`

Одноразовые соединения автоматически отключаются после выброса.

<a id="entry-649cf02acf5f94"></a>

### `CONNECT_REFERENCE_COUNTED`

Значение `8` · Перечисление `ConnectFlags` · Битовая маска `true`

Ссылки-подсчетные соединения могут быть назначены одному и тому же [Callable](type-Callable.md) несколько раз. Каждое отключение уменьшает внутренний счетчик. Сигнал полностью отключается только тогда, когда счетчик достигает 0.

<a id="entry-e52c7b126dd8d5"></a>

### `CONNECT_APPEND_SOURCE_OBJECT`

Значение `16` · Перечисление `ConnectFlags` · Битовая маска `true`

При отправке сигнала исходный объект автоматически добавляется после исходных аргументов сигнала, независимо от отвязок подключенного [Callable](type-Callable.md), которые влияют только на исходные аргументы сигнала (см. `Callable.unbind`, `Callable.get_unbound_arguments_count`).


```
extends Object

signal test_signal

func test():
	print(self) # Выводит <Object#35332818393> итд.
	test_signal.connect(prints.unbind(1), CONNECT_APPEND_SOURCE_OBJECT)
	test_signal.emit("emit_arg_1", "emit_arg_2") # Выводит emit_arg_1 <Object#35332818393>
```

## Реализация в исходниках

- [core/object/object.compat.inc](../source/core/7d67e633401050.html)
- [core/object/object.cpp](../source/core/7b1b6d9ebe2a4e.html)
- [core/object/object.h](../source/core/08af97e13610bb.html)
