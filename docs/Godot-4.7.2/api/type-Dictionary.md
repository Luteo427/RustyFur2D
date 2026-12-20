# Dictionary

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Dictionary.xml)

Встроенная структура данных, содержащая пары ключ-значение.

Dictionaries (Словари) — это ассоциативные контейнеры, содержащие значения, на которые ссылаются уникальные ключи. Словари сохраняют порядок добавления новых записей. В других языках программирования эта структура данных часто называется "hash map" или ассоциативным массивом.
Вы можете определить словарь, поместив список пар `ключ: значение`, разделенных запятыми, в фигурные скобки `{}`.
Создание словаря:



```gdscript
var my_dict = {} # Создает пустой словарь.

var dict_variable_key = "Another key name"
var dict_variable_value = "value2"
var another_dict = {
	"Some key name": "value1",
	dict_variable_key: dict_variable_value,
}

var points_dict = { "White": 50, "Yellow": 75, "Orange": 100 }

# Альтернативный синтаксис в стиле Lua.
# Не требует заключения ключей в кавычки, но в качестве имен ключей можно использовать только строковые константы.
# Кроме того, имена ключей должны начинаться с буквы или символа подчеркивания.
# Здесь `some_key` — это строковый литерал, а не переменная!
another_dict = {
	some_key = 42,
}
```




```csharp
var myDict = new Godot.Collections.Dictionary(); // Создает пустой словарь.
var pointsDict = new Godot.Collections.Dictionary
{
	{ "White", 50 },
	{ "Yellow", 75 },
	{ "Orange", 100 },
};
```



Доступ к значению словаря можно получить, указав соответствующий ключ. В приведенном выше примере `points_dict["White"]` вернет `50`. Вы также можете написать `points_dict.White`, что эквивалентно. Однако вам придется использовать синтаксис скобок, если ключ, с помощью которого вы обращаетесь к словарю, не является фиксированной строкой (например, числом или переменной).



```gdscript
@export_enum("White", "Yellow", "Orange") var my_color: String
var points_dict = { "White": 50, "Yellow": 75, "Orange": 100 }
func _ready():
	# Здесь мы не можем использовать точечный синтаксис, поскольку `my_color` — это переменная.
	var points = points_dict[my_color]
```




```csharp
[Export(PropertyHint.Enum, "White,Yellow,Orange")]
public string MyColor { get; set; }
private Godot.Collections.Dictionary _pointsDict = new Godot.Collections.Dictionary
{
	{ "White", 50 },
	{ "Yellow", 75 },
	{ "Orange", 100 },
};

public override void _Ready()
{
	int points = (int)_pointsDict[MyColor];
}
```



В приведенном выше коде `points` будет присвоено значение, которое сочетается с соответствующим цветом, выбранным в `my_color`.
Словари могут содержать более сложные данные:



```gdscript
var my_dict = {
	"First Array": [1, 2, 3, 4] # Назначает Массив Строковому ключу (String key).
}
```




```csharp
var myDict = new Godot.Collections.Dictionary
{
	{ "First Array", new Godot.Collections.Array { 1, 2, 3, 4 } }
};
```



Чтобы добавить ключ в существующий словарь, получите к нему доступ как к существующему ключу и назначьте ему:



```gdscript
var points_dict = { "White": 50, "Yellow": 75, "Orange": 100 }
points_dict["Blue"] = 150 # Add "Blue" as a key and assign 150 as its value.
```




```csharp
var pointsDict = new Godot.Collections.Dictionary
{
	{ "White", 50 },
	{ "Yellow", 75 },
	{ "Orange", 100 },
};
pointsDict["Blue"] = 150; // Add "Blue" as a key and assign 150 as its value.
```



Наконец, нетипизированные словари могут содержать различные типы ключей и значений в одном и том же словаре:



```gdscript
# Это действительный словарь.
# Чтобы получить доступ к строке "Nested value" (Вложенное значение) ниже, используйте `my_dict.sub_dict.sub_key` или`my_dict["sub_dict"]["sub_key"]`.
# Стили индексации можно комбинировать и подбирать в зависимости от ваших потребностей.
var my_dict = {
	"String Key": 5,
	4: [1, 2, 3],
	7: "Hello",
	"sub_dict": { "sub_key": "Nested value" },
}
```




```csharp
// Это действительный словарь.
// Чтобы получить доступ к строке "Nested value" ниже, используйте `((Godot.Collections.Dictionary)myDict["sub_dict"])["sub_key"]`.
var myDict = new Godot.Collections.Dictionary {
	{ "String Key", 5 },
	{ 4, new Godot.Collections.Array { 1, 2, 3 } },
	{ 7, "Hello" },
	{ "sub_dict", new Godot.Collections.Dictionary { { "sub_key", "Nested value" } } },
};
```



Ключи словаря можно перебирать с помощью ключевого слова `for`:



```gdscript
var groceries = { "Orange": 20, "Apple": 2, "Banana": 4 }
for fruit in groceries:
	var amount = groceries[fruit]
```




```csharp
var groceries = new Godot.Collections.Dictionary { { "Orange", 20 }, { "Apple", 2 }, { "Banana", 4 } };
foreach (var (fruit, amount) in groceries)
{
	// `fruit` - ключ, `amount` - значение.
}
```



Чтобы обеспечить определённый тип ключей и значений, можно создать *typed dictionary*. Типизированные словари могут содержать только ключи и значения заданных типов или наследуемые от заданных классов:



```gdscript
# Создает типизированный словарь со строковыми ключами и целочисленными значениями.
# Попытка использовать любой другой тип для ключей или значений приведет к ошибке.
var typed_dict: Dictionary[String, int] = {
	"some_key": 1,
	"some_other_key": 2,
}

# Создает типизированный словарь со строковыми ключами и значениями любого типа.
# Попытка использовать любой другой тип ключей приведет к ошибке.
var typed_dict_key_only: Dictionary[String, Variant] = {
	"some_key": 12.34,
	"some_other_key": "string",
}
```




```csharp
// Создает типизированный словарь со строковыми ключами и целочисленными значениями.
// Попытка использовать любой другой тип для ключей или значений приведет к ошибке.
var typedDict = new Godot.Collections.Dictionary<String, int> {
	{"some_key", 1},
	{"some_other_key", 2},
};

// Создает типизированный словарь со строковыми ключами и значениями любого типа.
// Попытка использовать любой другой тип ключей приведет к ошибке.
var typedDictKeyOnly = new Godot.Collections.Dictionary<String, Variant> {
	{"some_key", 12.34},
	{"some_other_key", "string"},
};
```



**Примечание:** Словари всегда передаются по ссылке. Чтобы получить копию словаря, которую можно изменять независимо от исходного, используйте `duplicate`.
**Примечание:** Удаление элементов при итерации по словарям **не** поддерживается и приведет к непредсказуемому поведению.
**Примечание:** В логическом контексте словарь будет оцениваться как `false`, если он пуст (`{}`). В противном случае словарь всегда будет оцениваться как `true`.

## Руководства

- [GDScript basics: Dictionary](../manual/tutorials/scripting/gdscript/gdscript_basics.html#dictionary)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)
- [Operating System Testing Demo](https://godotengine.org/asset-library/asset/2789)

## Методы

<a id="entry-0b5dc7ecbd6340"></a>

### `assign(dictionary: Dictionary) → void`

[dictionary.cpp, строка 426](../source/core/d175fc9b060e02.html#f37)

Назначает элементы другого `dictionary` в словарь. Изменяет размер словаря для соответствия `dictionary`. Выполняет преобразования типов, если словарь типизирован.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[dictionary.cpp, строка 310](../source/core/d175fc9b060e02.html#f26)

Очищает словарь, удаляя из него все записи.

<a id="entry-1745866f687ba7"></a>

### `duplicate(deep: bool = false) → Dictionary`

[dictionary.cpp, строка 591](../source/core/d175fc9b060e02.html#f39)

Модификаторы `const`

Возвращает новую копию словаря.
По умолчанию возвращается **поверхностная** копия: все вложенные ключи и значения [Array](type-Array.md), [Dictionary](type-Dictionary.md) и [Resource](type-Resource.md) используются совместно с исходным словарем. Изменение любого из них в одном словаре также повлияет на них в другом.
Если `deep` равен `true`, возвращается **глубокая** копия: все вложенные массивы и словари также дублируются (рекурсивно). Однако любой [Resource](type-Resource.md) по-прежнему используется совместно с исходным словарем.

<a id="entry-5225e1d84012b9"></a>

### `duplicate_deep(deep_subresources_mode: int = 1) → Dictionary`

[dictionary.cpp, строка 595](../source/core/d175fc9b060e02.html#f40)

Модификаторы `const`

Дублирует этот словарь, глубоко, как `duplicate` при передаче `true`, с дополнительным контролем над обработкой подресурсов.
`deep_subresources_mode` должен быть одним из значений из `Resource.DeepDuplicateMode`. По умолчанию дублируются только внутренние ресурсы (рекурсивно).

<a id="entry-f71cc4127cb4f6"></a>

### `erase(key: Variant) → bool`

[dictionary.cpp, строка 248](../source/core/d175fc9b060e02.html#f18)

Удаляет запись словаря по ключу, если она существует. Возвращает `true`, если заданный `key` существовал в словаре, в противном случае `false`.
**Примечание:** Не удаляйте записи при итерации по словарю. Вместо этого вы можете итерировать по массиву `keys`.

<a id="entry-f312109f26a6dc"></a>

### `find_key(value: Variant) → Variant`

[dictionary.cpp, строка 237](../source/core/d175fc9b060e02.html#f17)

Модификаторы `const`

Находит и возвращает первый ключ, связанное значение которого равно `value` или `null`, если он не найден.
**Примечание:** `null` также является допустимым ключом. Если внутри словаря, `find_key` может дать вводящие в заблуждение результаты.

<a id="entry-ee96c3264e9504"></a>

### `get(key: Variant, default: Variant = null) → Variant`

[dictionary.cpp, строка 178](../source/core/d175fc9b060e02.html#f10)

Модификаторы `const`

Возвращает соответствующее значение для заданного `key` в словаре. Если `key` не существует, возвращает `default` или `null`, если параметр опущен.
**Примечание:** Если аргумент `default` является вычислительно затратным или имеет нежелательные побочные эффекты, рассмотрите возможность использования метода `has` вместо него:


```
# Всегда вызывает `expensive_function()`.
dict.get("key", expensive_function())
# Вызывает `expensive_function()` только если ключ не существует.
dict.get("key") if dict.has("key") else expensive_function()
```

<a id="entry-1046048d3a46b6"></a>

### `get_or_add(key: Variant, default: Variant = null) → Variant`

[dictionary.cpp, строка 189](../source/core/d175fc9b060e02.html#f11)

Получает значение и обеспечивает установку ключа. Если `key` существует в словаре, это ведет себя как `get`. В противном случае значение `default` вставляется в словарь и возвращается.

<a id="entry-1ecb60affbd38c"></a>

### `get_typed_key_builtin() → int`

[dictionary.cpp, строка 710](../source/core/d175fc9b060e02.html#f55)

Модификаторы `const`

Возвращает встроенный тип [Variant](type-Variant.md) ключей типизированного словаря как константу `Variant.Type`. Если ключи не типизированы, возвращает `TYPE_NIL`. См. также `is_typed_key`.

<a id="entry-6a3564d7f35007"></a>

### `get_typed_key_class_name() → StringName`

[dictionary.cpp, строка 718](../source/core/d175fc9b060e02.html#f57)

Модификаторы `const`

Возвращает **встроенное** имя класса ключей типизированного словаря, если встроенный тип [Variant](type-Variant.md) — `TYPE_OBJECT`. В противном случае возвращает пустой [StringName](type-StringName.md). См. также `is_typed_key` и `Object.get_class`.

<a id="entry-4f2cfab836e6c0"></a>

### `get_typed_key_script() → Variant`

[dictionary.cpp, строка 726](../source/core/d175fc9b060e02.html#f59)

Модификаторы `const`

Возвращает экземпляр [Script](type-Script.md), связанный с ключами этого типизированного словаря, или `null`, если он не существует. См. также `is_typed_key`.

<a id="entry-b72d87c8648b28"></a>

### `get_typed_value_builtin() → int`

[dictionary.cpp, строка 714](../source/core/d175fc9b060e02.html#f56)

Модификаторы `const`

Возвращает встроенный тип [Variant](type-Variant.md) значений типизированного словаря как константу `Variant.Type`. Если значения не типизированы, возвращает `TYPE_NIL`. См. также `is_typed_value`.

<a id="entry-794c1cded05d87"></a>

### `get_typed_value_class_name() → StringName`

[dictionary.cpp, строка 722](../source/core/d175fc9b060e02.html#f58)

Модификаторы `const`

Возвращает **встроенное** имя класса значений типизированного словаря, если встроенный тип [Variant](type-Variant.md) — `TYPE_OBJECT`. В противном случае возвращает пустой [StringName](type-StringName.md). См. также `is_typed_value` и `Object.get_class`.

<a id="entry-9282dabcb1df16"></a>

### `get_typed_value_script() → Variant`

[dictionary.cpp, строка 730](../source/core/d175fc9b060e02.html#f60)

Модификаторы `const`

Возвращает экземпляр [Script](type-Script.md), связанный со значениями этого типизированного словаря, или `null`, если он не существует. См. также `is_typed_value`.

<a id="entry-a75aa7cb286e67"></a>

### `has(key: Variant) → bool`

[dictionary.cpp, строка 220](../source/core/d175fc9b060e02.html#f15)

Модификаторы `const`

Возвращает `true`, если словарь содержит запись с заданным `key`.



```gdscript
var my_dict = {
	"Godot" : 4,
	210 : null,
}

print(my_dict.has("Godot")) # Выводит true
print(my_dict.has(210))     # Выводит true
print(my_dict.has(4))       # Выводит false
```




```csharp
var myDict = new Godot.Collections.Dictionary
{
	{ "Godot", 4 },
	{ 210, default },
};

GD.Print(myDict.ContainsKey("Godot")); // Выводит True
GD.Print(myDict.ContainsKey(210));     // Выводит True
GD.Print(myDict.ContainsKey(4));       // Выводит False
```



В GDScript это эквивалентно оператору `in`:


```
if "Godot" in { "Godot": 4 }:
	print("Ключ здесь!") # Будет напечатано.
```


**Примечание:** Этот метод возвращает `true` до тех пор, пока существует `key`, даже если его соответствующее значение равно `null`.

<a id="entry-565a44dbeb055e"></a>

### `has_all(keys: Array) → bool`

[dictionary.cpp, строка 226](../source/core/d175fc9b060e02.html#f16)

Модификаторы `const`

Возвращает `true`, если словарь содержит все ключи в заданном массиве `keys`.


```
var data = { "width": 10, "height": 20 }
data.has_all(["height", "width"]) # Возвращает true
```

<a id="entry-f153d0206a7651"></a>

### `hash() → int`

[dictionary.cpp, строка 365](../source/core/d175fc9b060e02.html#f33)

Модификаторы `const`

Возвращает хешированное 32-битное целое значение, представляющее содержимое словаря.



```gdscript
var dict1 = { "A": 10, "B": 2 }
var dict2 = { "A": 10, "B": 2 }

print(dict1.hash() == dict2.hash()) # Выводит true
```




```csharp
var dict1 = new Godot.Collections.Dictionary { { "A", 10 }, { "B", 2 } };
var dict2 = new Godot.Collections.Dictionary { { "A", 10 }, { "B", 2 } };

// В Godot.Collections.Dictionary нет метода Hash(). Вместо него используйте GD.Hash().
GD.Print(GD.Hash(dict1) == GD.Hash(dict2)); // Выводит True
```



**Примечание:** Словари с одинаковыми записями, но в разном порядке, будут иметь разные хэши.
**Примечание:** Словари с одинаковыми значениями хэшей *не* гарантированно будут одинаковыми из-за коллизий хэшей. Напротив, словари с разными значениями хэшей гарантированно будут разными.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[dictionary.cpp, строка 216](../source/core/d175fc9b060e02.html#f14)

Модификаторы `const`

Возвращает `true`, если словарь пуст (его размер `0`). См. также `size`.

<a id="entry-f95a77a6faf11b"></a>

### `is_read_only() → bool`

[dictionary.cpp, строка 604](../source/core/d175fc9b060e02.html#f42)

Модификаторы `const`

Возвращает `true`, если словарь доступен только для чтения. См. `make_read_only`. Словари автоматически доступны только для чтения, если объявлены с ключевым словом `const`.

<a id="entry-c78a0bfbc42ebe"></a>

### `is_same_typed(dictionary: Dictionary) → bool`

[dictionary.cpp, строка 682](../source/core/d175fc9b060e02.html#f50)

Модификаторы `const`

Возвращает `true`, если словарь имеет тот же тип, что и `dictionary`.

<a id="entry-012c908f626380"></a>

### `is_same_typed_key(dictionary: Dictionary) → bool`

[dictionary.cpp, строка 686](../source/core/d175fc9b060e02.html#f51)

Модификаторы `const`

Возвращает `true`, если ключи словаря введены так же, как ключи `dictionary`.

<a id="entry-cba0857c40e4ff"></a>

### `is_same_typed_value(dictionary: Dictionary) → bool`

[dictionary.cpp, строка 690](../source/core/d175fc9b060e02.html#f52)

Модификаторы `const`

Возвращает `true`, если значения словаря типизированы так же, как значения `dictionary`.

<a id="entry-1d17342cdf1799"></a>

### `is_typed() → bool`

[dictionary.cpp, строка 666](../source/core/d175fc9b060e02.html#f46)

Модификаторы `const`

Возвращает `true`, если словарь типизирован. Типизированные словари могут хранить только ключи/значения своего связанного типа и обеспечивают безопасность типов для оператора `[]`. Методы типизированного словаря по-прежнему возвращают [Variant](type-Variant.md).

<a id="entry-289f29380add2a"></a>

### `is_typed_key() → bool`

[dictionary.cpp, строка 670](../source/core/d175fc9b060e02.html#f47)

Модификаторы `const`

Возвращает `true`, если введены ключи словаря.

<a id="entry-2c910cd4ab7f74"></a>

### `is_typed_value() → bool`

[dictionary.cpp, строка 674](../source/core/d175fc9b060e02.html#f48)

Модификаторы `const`

Возвращает `true`, если значения словаря типизированы.

<a id="entry-ee2e5c33f481f1"></a>

### `keys() → Array`

[dictionary.cpp, строка 386](../source/core/d175fc9b060e02.html#f35)

Модификаторы `const`

Возвращает список ключей в словаре.

<a id="entry-13a16f84c494dd"></a>

### `make_read_only() → void`

[dictionary.cpp, строка 599](../source/core/d175fc9b060e02.html#f41)

Делает словарь доступным только для чтения, т. е. отключает возможность изменения содержимого словаря. Не применяется к вложенному содержимому, например, содержимому вложенных словарей.

<a id="entry-15487ef7b36b59"></a>

### `merge(dictionary: Dictionary, overwrite: bool = false) → void`

[dictionary.cpp, строка 332](../source/core/d175fc9b060e02.html#f30)

Добавляет записи из `dictionary` в этот словарь. По умолчанию дублирующиеся ключи не копируются, если только `overwrite` не равен `true`.



```gdscript
var dict = { "item": "sword", "quantity": 2 }
var other_dict = { "quantity": 15, "color": "silver" }

# Перезапись существующих ключей по умолчанию отключена.
dict.merge(other_dict)
print(dict)  # { "item": "sword", "quantity": 2, "color": "silver" }

# С возможностью перезаписи существующих ключей.
dict.merge(other_dict, true)
print(dict)  # { "item": "sword", "quantity": 15, "color": "silver" }
```




```csharp
var dict = new Godot.Collections.Dictionary
{
	["item"] = "sword",
	["quantity"] = 2,
};

var otherDict = new Godot.Collections.Dictionary
{
	["quantity"] = 15,
	["color"] = "silver",
};

// Перезапись существующих ключей по умолчанию отключена.
dict.Merge(otherDict);
GD.Print(dict); // { "item": "sword", "quantity": 2, "color": "silver" }

// С возможностью перезаписи существующих ключей.
dict.Merge(otherDict, true);
GD.Print(dict); // { "item": "sword", "quantity": 15, "color": "silver" }
```



**Примечание:** `merge` *не* рекурсивен. Вложенные словари рассматриваются как ключи, которые могут быть перезаписаны или нет в зависимости от значения `overwrite`, но они никогда не будут объединены вместе.

<a id="entry-f16ec4813104db"></a>

### `merged(dictionary: Dictionary, overwrite: bool = false) → Dictionary`

[dictionary.cpp, строка 345](../source/core/d175fc9b060e02.html#f31)

Модификаторы `const`

Возвращает копию этого словаря, объединенную с другим `dictionary`. По умолчанию дублирующиеся ключи не копируются, если только `overwrite` не равна `true`. См. также `merge`. 
Этот метод полезен для быстрого создания словарей со значениями по умолчанию:


```
var base = { "fruit": "apple", "vegetable": "potato" }
var extra = { "fruit": "orange", "dressing": "vinegar" }
# Выводит { "fruit": "orange", "vegetable": "potato", "dressing": "vinegar" }
print(extra.merged(base))
# Выводит { "fruit": "apple", "vegetable": "potato", "dressing": "vinegar" }
print(extra.merged(base, true))
```

<a id="entry-5d1d6488ea5292"></a>

### `recursive_equal(dictionary: Dictionary, recursion_count: int) → bool`

[dictionary.cpp, строка 263](../source/core/d175fc9b060e02.html#f23)

Модификаторы `const`

Возвращает `true`, если два словаря содержат одинаковые ключи и значения, внутренние ключи и значения [Dictionary](type-Dictionary.md) и [Array](type-Array.md) сравниваются рекурсивно.

<a id="entry-37f2e3081c28dc"></a>

### `set(key: Variant, value: Variant) → bool`

[dictionary.cpp, строка 202](../source/core/d175fc9b060e02.html#f12)

Устанавливает значение элемента по заданному ключу `key` равным заданному значению `value`. Возвращает `true`, если значение установлено успешно. В случае ошибки возвращает `false`, если словарь доступен только для чтения или если `key` и `value` не соответствуют типам словаря. Это аналогично использованию оператора `[]` (`dict[key] = value`).

<a id="entry-5f2e8df81dbe9a"></a>

### `size() → int`

[dictionary.cpp, строка 212](../source/core/d175fc9b060e02.html#f13)

Модификаторы `const`

Возвращает количество записей в словаре. Пустые словари (`{ }`) всегда возвращают `0`. См. также `is_empty`.

<a id="entry-2afa618df51000"></a>

### `sort() → void`

[dictionary.cpp, строка 327](../source/core/d175fc9b060e02.html#f29)

Сортирует словарь в порядке возрастания по ключу. Окончательный порядок зависит от сравнения «меньше чем» (`<`) между ключами.



```gdscript
var numbers = { "c": 2, "a": 0, "b": 1 }
numbers.sort()
print(numbers) # Выводит { "a": 0, "b": 1, "c": 2 }
```



Этот метод гарантирует, что записи словаря будут упорядочены последовательно, когда вызываются `keys` или `values`, или когда словарь необходимо преобразовать в строку с помощью `@GlobalScope.str` или `JSON.stringify`.

<a id="entry-03ca03a2681efb"></a>

### `values() → Array`

[dictionary.cpp, строка 406](../source/core/d175fc9b060e02.html#f36)

Модификаторы `const`

Возвращает список значений в этом словаре.

## Конструкторы

<a id="entry-a29671a5bd149b"></a>

### `Dictionary() → Dictionary`

[dictionary.cpp, строка 753](../source/core/d175fc9b060e02.html#f66) · [dictionary.cpp, строка 760](../source/core/d175fc9b060e02.html#f67) · [dictionary.cpp, строка 765](../source/core/d175fc9b060e02.html#f68) · [dictionary.cpp, строка 770](../source/core/d175fc9b060e02.html#f69) · [Dictionary.cs, строка 32](../source/modules/6ad5c52c284ba0.html#f0) · [Dictionary.cs, строка 38](../source/modules/6ad5c52c284ba0.html#f1) · [Dictionary.cs, строка 527](../source/modules/6ad5c52c284ba0.html#f24) · [Dictionary.cs, строка 547](../source/modules/6ad5c52c284ba0.html#f25) · [Dictionary.cs, строка 561](../source/modules/6ad5c52c284ba0.html#f26) · [Dictionary.cs, строка 580](../source/modules/6ad5c52c284ba0.html#f27)

Создает пустой [Dictionary](type-Dictionary.md).

<a id="entry-266e48a05b01fd"></a>

### `Dictionary(base: Dictionary, key_type: int, key_class_name: StringName, key_script: Variant, value_type: int, value_class_name: StringName, value_script: Variant) → Dictionary`

[dictionary.cpp, строка 753](../source/core/d175fc9b060e02.html#f66) · [dictionary.cpp, строка 760](../source/core/d175fc9b060e02.html#f67) · [dictionary.cpp, строка 765](../source/core/d175fc9b060e02.html#f68) · [dictionary.cpp, строка 770](../source/core/d175fc9b060e02.html#f69) · [Dictionary.cs, строка 32](../source/modules/6ad5c52c284ba0.html#f0) · [Dictionary.cs, строка 38](../source/modules/6ad5c52c284ba0.html#f1) · [Dictionary.cs, строка 527](../source/modules/6ad5c52c284ba0.html#f24) · [Dictionary.cs, строка 547](../source/modules/6ad5c52c284ba0.html#f25) · [Dictionary.cs, строка 561](../source/modules/6ad5c52c284ba0.html#f26) · [Dictionary.cs, строка 580](../source/modules/6ad5c52c284ba0.html#f27)

Создает типизированный словарь из словаря `base`. Типизированный словарь может содержать только ключи и значения указанных типов или наследуемые от указанных классов, как описано параметрами этого конструктора.

<a id="entry-eba65744e329e9"></a>

### `Dictionary(from: Dictionary) → Dictionary`

[dictionary.cpp, строка 753](../source/core/d175fc9b060e02.html#f66) · [dictionary.cpp, строка 760](../source/core/d175fc9b060e02.html#f67) · [dictionary.cpp, строка 765](../source/core/d175fc9b060e02.html#f68) · [dictionary.cpp, строка 770](../source/core/d175fc9b060e02.html#f69) · [Dictionary.cs, строка 32](../source/modules/6ad5c52c284ba0.html#f0) · [Dictionary.cs, строка 38](../source/modules/6ad5c52c284ba0.html#f1) · [Dictionary.cs, строка 527](../source/modules/6ad5c52c284ba0.html#f24) · [Dictionary.cs, строка 547](../source/modules/6ad5c52c284ba0.html#f25) · [Dictionary.cs, строка 561](../source/modules/6ad5c52c284ba0.html#f26) · [Dictionary.cs, строка 580](../source/modules/6ad5c52c284ba0.html#f27)

Возвращает тот же словарь, что и `from`. Если вам нужна копия словаря, используйте `duplicate`.

## Операторы

<a id="entry-45460386f45bb6"></a>

### `operator !=(right: Dictionary) → bool`

Возвращает `true`, если два словаря не содержат одинаковые ключи и значения.

<a id="entry-a49611213fe394"></a>

### `operator ==(right: Dictionary) → bool`

Возвращает `true`, если два словаря содержат одинаковые ключи и значения. Порядок записей не имеет значения.
**Примечание:** В C# по соглашению этот оператор сравнивает по **ссылке**. Если вам нужно сравнить по значению, выполните итерацию по обоим словарям.

<a id="entry-4e0e50b1587908"></a>

### `operator [](key: Variant) → Variant`

Возвращает соответствующее значение для указанного `key` в словаре. Если запись не существует, происходит сбой и возвращается `null`. Для безопасного доступа используйте `get` или `has`.

## Реализация в исходниках

- [core/variant/dictionary.cpp](../source/core/d175fc9b060e02.html)
- [platform/android/java/lib/src/main/java/org/godotengine/godot/Dictionary.java](../source/platform/c2b6ea996bc530.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `Variant`

Отдельный деструктор · да. Доступ по ключу · да.

- `Dictionary == Variant → bool`
- `Dictionary != Variant → bool`
- `Dictionary not  → bool`
- `Dictionary == Dictionary → bool`
- `Dictionary != Dictionary → bool`
- `Dictionary in Dictionary → bool`
- `Dictionary in Array → bool`
- Конструктор ABI №0 · `Dictionary()`
- Конструктор ABI №1 · `Dictionary(from: Dictionary)`
- Конструктор ABI №2 · `Dictionary(base: Dictionary, key_type: int, key_class_name: StringName, key_script: Variant, value_type: int, value_class_name: StringName, value_script: Variant)`
