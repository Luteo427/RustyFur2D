# Array

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Array.xml)

Встроенная структура данных, содержащая последовательность элементов.

Структура данных типа массив, которая по умолчанию может содержать последовательность элементов любого типа [Variant](type-Variant.md). Значения могут быть ограничены определенным типом путем создания массива с заданным типом. Доступ к элементам осуществляется по числовому индексу, начиная с `0`. Отрицательные индексы используются для отсчета с конца (`-1` — последний элемент, `-2` — предпоследний и т. д.).



```gdscript
var array = ["Первый", 2, 3, "Последний"]
print(array[0])  # Выводит "Первый"
print(array[2])  # Выводит 3
print(array[-1]) # Выводит "Последний"

array[1] = "Второй"
print(array[1])  # Выводит "Второй"
print(array[-3]) # Выводит "Второй"

# Этот типизированный массив может содержать только целые числа.
# Попытка добавить любой другой тип приведет к ошибке.
var typed_array: Array[int] = [1, 2, 3]
```




```csharp
Godot.Collections.Array array = ["Первый", 2, 3, "Последний"];
GD.Print(array[0]); // Выводит "Первый"
GD.Print(array[2]); // Выводит 3
GD.Print(array[^1]); // Выводит "Последний"

array[1] = "Второй";
GD.Print(array[1]); // Выводит "Второй"
GD.Print(array[^3]); // Выводит "Второй"

// Этот типизированный массив может содержать только целые числа.
// Попытка добавить любой другой тип приведет к ошибке.
Godot.Collections.Array<int> typedArray = [1, 2, 3];
```



**Примечание:** Массивы всегда передаются по **ссылке**. Чтобы получить копию массива, которую можно изменять независимо от исходного массива, используйте `duplicate`.
**Примечание:** Удаление элементов во время итерации по массивам **не** поддерживается и приведет к непредсказуемому поведению.
**Примечание:** В логическом контексте массив будет оцениваться как `false`, если он пуст (`[]`). В противном случае массив всегда будет оцениваться как `true`.
**Различия между упакованными массивами, типизированными массивами и нетипизированными массивами:** Упакованные массивы, как правило, быстрее итерируются и изменяются по сравнению с типизированным массивом того же типа (например, [PackedInt64Array](type-PackedInt64Array.md) против `Array[int](type-int.md)`). Кроме того, упакованные массивы потребляют меньше памяти. Недостатком же является меньшая гибкость упакованных массивов, поскольку они не предлагают столько удобных методов, таких как `Array.map`. Типизированные массивы, в свою очередь, быстрее в плане итерации и модификации, чем нетипизированные массивы.

## Методы

<a id="entry-367bc6b3ae0f29"></a>

### `all(method: Callable) → bool`

[array.cpp, строка 699](../source/core/40a9e80bd2eb7e.html#f58)

Модификаторы `const`

Вызывает заданный [Callable](type-Callable.md) для каждого элемента массива и возвращает `true`, если [Callable](type-Callable.md) возвращает `true` для *всех* элементов массива. Если [Callable](type-Callable.md) возвращает `false` для одного элемента массива или более, этот метод возвращает `false`.
Метод `method` должен принимать один параметр [Variant](type-Variant.md) (текущий элемент массива) и возвращать [bool](type-bool.md).



```gdscript
func greater_than_5(number):
	return number > 5

func _ready():
	print([6, 10, 6].all(greater_than_5)) # Выводит true (3/3 элементы оцениваются как true).
	print([4, 10, 4].all(greater_than_5)) # Выводит false (1/3 элементы оцениваются как true).
	print([4, 4, 4].all(greater_than_5))  # Выводит false (0/3 элементы оцениваются как true).
	print([].all(greater_than_5))         # Выводит true (0/0 элементы оцениваются как true).

	# То же, что и в первой строке выше, но с использованием лямбда-функции.
	print([6, 10, 6].all(func(element): return element > 5)) # Выводит true
```




```csharp
private static bool GreaterThan5(int number)
{
	return number > 5;
}

public override void _Ready()
{
	// Выводит True (3/3 элементы оцениваются как true).
	GD.Print(new Godot.Collections.Array<int> { 6, 10, 6 }.All(GreaterThan5));
	// Выводит False (1/3 элементы оцениваются как true).
	GD.Print(new Godot.Collections.Array<int> { 4, 10, 4 }.All(GreaterThan5));
	// Выводит False (0/3 элементы оцениваются как true).
	GD.Print(new Godot.Collections.Array<int> { 4, 4, 4 }.All(GreaterThan5));
	// Выводит True (0/0 элементы оцениваются как true).
	GD.Print(new Godot.Collections.Array<int> { }.All(GreaterThan5));

	// То же, что и в первой строке выше, но с использованием лямбда-функции.
	GD.Print(new Godot.Collections.Array<int> { 6, 10, 6 }.All(element => element > 5)); // Выводит True
}
```



См. также `any`, `filter`, `map` и `reduce`.
**Примечание:** В отличие от использования размера массива, возвращаемого `filter`, этот метод вернет управление как можно раньше, чтобы повысить производительность (особенно с большими массивами).
**Примечание:** Для пустого массива этот метод [всегда](https://en.wikipedia.org/wiki/Vacuous_truth) возвращает `true`.

<a id="entry-45a221d4fe5760"></a>

### `any(method: Callable) → bool`

[array.cpp, строка 677](../source/core/40a9e80bd2eb7e.html#f57)

Модификаторы `const`

Вызывает заданный [Callable](type-Callable.md) для каждого элемента в массиве и возвращает `true`, если [Callable](type-Callable.md) возвращает `true` для *одного или более* элементов в массиве. Если [Callable](type-Callable.md) возвращает `false` для всех элементов в массиве, этот метод возвращает `false`.
Метод `method` должен принимать один параметр [Variant](type-Variant.md) (текущий элемент массива) и возвращать [bool](type-bool.md).


```
func greater_than_5(number):
	return number > 5

func _ready():
	print([6, 10, 6].any(greater_than_5)) # Выводит true (3 элементы оцениваются как true).
	print([4, 10, 4].any(greater_than_5)) # Выводит true (1 элементы оцениваются как true).
	print([4, 4, 4].any(greater_than_5))  # Выводит false (0 элементы оцениваются как true).
	print([].any(greater_than_5))         # Выводит false (0 элементы оцениваются как true).

	# То же, что и в первой строке выше, но с использованием лямбда-функции.
	print([6, 10, 6].any(func(number): return number > 5)) # Выводит true
```


См. также `all`, `filter`, `map` и `reduce`.
**Примечание:** В отличие от использования размера массива, возвращаемого `filter`, этот метод вернет управление как можно раньше, чтобы повысить производительность (особенно с большими массивами).
**Примечание:** Для пустого массива этот метод всегда возвращает `false`.

<a id="entry-916c7c676d08a0"></a>

### `append(value: Variant) → void`

[array.h, строка 122](../source/core/4612b889d67149.html#f17)

Добавляет `value` в конец массива (аналог `push_back`).

<a id="entry-f56bf6803ee6b6"></a>

### `append_array(array: Array) → void`

[array.cpp, строка 289](../source/core/40a9e80bd2eb7e.html#f32)

Добавляет еще один `array` в конец этого массива.


```
var numbers = [1, 2, 3]
var extra = [4, 5, 6]
numbers.append_array(extra)
print(numbers) # Prints [1, 2, 3, 4, 5, 6]
```

<a id="entry-c16eb729f2591b"></a>

### `assign(array: Array) → void`

[array.cpp, строка 217](../source/core/40a9e80bd2eb7e.html#f30)

Назначает элементы другого `array` в массив. Изменяет размер массива для соответствия `array`. Выполняет преобразования типов, если массив типизирован.

<a id="entry-d9aa04364339b9"></a>

### `back() → Variant`

[array.cpp, строка 359](../source/core/40a9e80bd2eb7e.html#f39)

Модификаторы `const`

Возвращает последний элемент массива. Если массив пуст, происходит сбой и возвращается `null`. См. также `front`.
**Примечание:** В отличие от оператора `[]` (`array[-1]`), ошибка генерируется без остановки выполнения проекта.

<a id="entry-d538200df0b846"></a>

### `bsearch(value: Variant, before: bool = true) → int`

[array.cpp, строка 756](../source/core/40a9e80bd2eb7e.html#f64)

Модификаторы `const`

Возвращает индекс `value` в отсортированном массиве. Если его не удается найти, возвращает место, где следует вставить `value`, чтобы сохранить массив отсортированным. Используемый алгоритм — [бинарный поиск](https://en.wikipedia.org/wiki/Binary_search_algorithm).
Если `before` равен `true` (как по умолчанию), возвращаемый индекс предшествует всем существующим элементам, равным `value` в массиве.


```
var numbers = [2, 4, 8, 10]
var idx = numbers.bsearch(7)

numbers.insert(idx, 7)
print(numbers) # Prints [2, 4, 7, 8, 10]

var fruits = ["Apple", "Lemon", "Lemon", "Orange"]
print(fruits.bsearch("Lemon", true))  # Печатает 1, указывает на первый "Lemon".
print(fruits.bsearch("Lemon", false)) # Печатает 3, указывают на "Lemon".
```


**Примечание:** Вызов `bsearch` для *unsorted (несортированного)* массива приведет к неожиданному поведению. Используйте `sort` перед вызовом этого метода.

<a id="entry-e71547b044da99"></a>

### `bsearch_custom(value: Variant, func: Callable, before: bool = true) → int`

[array.cpp, строка 762](../source/core/40a9e80bd2eb7e.html#f65)

Модификаторы `const`

Возвращает индекс `value` в отсортированном массиве. Если его не удается найти, возвращает, куда следует вставить `value`, чтобы сохранить массив отсортированным (используя `func` для сравнений). Используемый алгоритм — [бинарный поиск](https://en.wikipedia.org/wiki/Binary_search_algorithm).
Подобно `sort_custom`, `func` вызывается столько раз, сколько необходимо, получая один элемент массива и `value` в качестве аргументов. Функция должна возвращать `true`, если элемент массива должен быть *behind (позади)* `value`, в противном случае она должна возвращать `false`.
Если `before` равен `true` (как по умолчанию), возвращаемый индекс предшествует всем существующим элементам, равным `value` в массиве.


```
func sort_by_amount(a, b):
	if a[1] < b[1]:
		return true
	return false

func _ready():
	var my_items = [["Tomato", 2], ["Kiwi", 5], ["Rice", 9]]

	var apple = ["Apple", 5]
	# "Apple" вставляется перед "Kiwi".
	my_items.insert(my_items.bsearch_custom(apple, sort_by_amount, true), apple)

	var banana = ["Banana", 5]
	# "Banana" вставляется после "Kiwi".
	my_items.insert(my_items.bsearch_custom(banana, sort_by_amount, false), banana)

	# Выводит [["Tomato", 2], ["Apple", 5], ["Kiwi", 5], ["Banana", 5], ["Rice", 9]]
	print(my_items)
```


**Примечание:** Вызов `bsearch_custom` для *несортированного* массива приведет к неожиданному поведению. Используйте `sort_custom` с `func` перед вызовом этого метода.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[array.cpp, строка 124](../source/core/40a9e80bd2eb7e.html#f12)

Удаляет все элементы из массива. Это эквивалентно использованию `resize` с размером `0`.

<a id="entry-b5b71653bcb255"></a>

### `count(value: Variant) → int`

[array.cpp, строка 480](../source/core/40a9e80bd2eb7e.html#f45)

Модификаторы `const`

Возвращает количество раз, когда элемент встречается в массиве.
Чтобы подсчитать, сколько элементов в массиве удовлетворяют условию, см. `reduce`.

<a id="entry-f4a50e78d3e613"></a>

### `duplicate(deep: bool = false) → Array`

[array.cpp, строка 529](../source/core/40a9e80bd2eb7e.html#f50)

Модификаторы `const`

Возвращает новую копию массива.
По умолчанию возвращается **неглубокая** копия: все вложенные элементы [Array](type-Array.md), [Dictionary](type-Dictionary.md) и [Resource](type-Resource.md) используются совместно с исходным массивом. Изменение любого из них в одном массиве также повлияет на них в другом.
Если `deep` равен `true`, возвращается **глубокая** копия: все вложенные массивы и словари также дублируются (рекурсивно). Однако любой [Resource](type-Resource.md) по-прежнему используется совместно с исходным массивом.

<a id="entry-223b679963d3ef"></a>

### `duplicate_deep(deep_subresources_mode: int = 1) → Array`

[array.cpp, строка 533](../source/core/40a9e80bd2eb7e.html#f51)

Модификаторы `const`

Дублирует этот массив, глубоко, как `duplicate` при передаче `true`, с дополнительным контролем над обработкой подресурсов.
`deep_subresources_mode` должен быть одним из значений из `Resource.DeepDuplicateMode`. По умолчанию дублируются только внутренние ресурсы (рекурсивно).

<a id="entry-00a1220e4b15a6"></a>

### `erase(value: Variant) → void`

[array.cpp, строка 347](../source/core/40a9e80bd2eb7e.html#f37)

Находит и удаляет первое вхождение `value` из массива. Если `value` отсутствует в массиве, ничего не происходит. Чтобы удалить элемент по индексу, используйте `remove_at`.
**Примечание:** Этот метод сдвигает индекс каждого элемента после удаленного `value` назад, что может иметь заметные издержки производительности, особенно для больших массивов.
**Примечание:** Удаление элементов при итерации по массивам **не** поддерживается и приведет к непредсказуемому поведению.

<a id="entry-aada4ce68aa95e"></a>

### `fill(value: Variant) → void`

[array.cpp, строка 340](../source/core/40a9e80bd2eb7e.html#f36)

Назначает заданное `value` всем элементам массива. 
Этот метод часто можно комбинировать с `resize` для создания массива с заданным размером и инициализированными элементами:



```gdscript
var array = []
array.resize(5)
array.fill(2)
print(array) # Prints [2, 2, 2, 2, 2]
```




```csharp
Godot.Collections.Array array = [];
array.Resize(5);
array.Fill(2);
GD.Print(array); // Prints [2, 2, 2, 2, 2]
```



**Примечание:** Если `value` является [Variant](type-Variant.md), переданным по ссылке (производным от [Object](type-Object.md), [Array](type-Array.md), [Dictionary](type-Dictionary.md) и т. д.), массив будет заполнен ссылками на одно и то же `value`, которые не являются дубликатами.

<a id="entry-ef5da22ab378af"></a>

### `filter(method: Callable) → Array`

[array.cpp, строка 604](../source/core/40a9e80bd2eb7e.html#f54)

Модификаторы `const`

Вызывает заданный [Callable](type-Callable.md) для каждого элемента в массиве и возвращает новый, отфильтрованный [Array](type-Array.md).
Метод `method` получает один из элементов массива в качестве аргумента и должен возвращать `true` для добавления элемента в отфильтрованный массив или `false` для его исключения.


```
func is_even(number):
	return number % 2 == 0

func _ready():
	print([1, 4, 5, 8].filter(is_even)) # Выводит [4, 8]

	# То же, что и выше, но с использованием лямбда-функции.
	print([1, 4, 5, 8].filter(func(number): return number % 2 == 0))
```


См. также `any`, `all`, `map` и `reduce`.

<a id="entry-713fdc79728a51"></a>

### `find(what: Variant, from: int = 0) → int`

[array.cpp, строка 369](../source/core/40a9e80bd2eb7e.html#f41)

Модификаторы `const`

Возвращает индекс **first (первого)** вхождения `what` в этом массиве или `-1`, если их нет. Начало поиска можно указать с помощью `from`, продолжая до конца массива.
**Примечание:** Если вы просто хотите узнать, содержит ли массив `what`, используйте `has` (`Contains` в C#). В GDScript вы также можете использовать оператор `in`.
**Примечание:** Из соображений производительности на поиск влияет `Variant.Type` `what`. Например, `7` ([int](type-int.md)) и `7.0` ([float](type-float.md)) не считаются равными для этого метода.

<a id="entry-73d8d88526c5b0"></a>

### `find_custom(method: Callable, from: int = 0) → int`

[array.cpp, строка 392](../source/core/40a9e80bd2eb7e.html#f42)

Модификаторы `const`

Возвращает индекс **первого** элемента в массиве, который заставляет `method` возвращать `true`, или `-1`, если таких элементов нет. Начало поиска можно указать с помощью `from`, и поиск продолжается до конца массива.
`method` — это вызываемая функция, которая принимает элемент массива и возвращает [bool](type-bool.md).
**Примечание:** Если вам просто нужно узнать, содержит ли массив *что-либо*, удовлетворяющее `method`, используйте `any`.



```gdscript
func is_even(number):
	return number % 2 == 0

func _ready():
	print([1, 3, 4, 7].find_custom(is_even.bind())) # Выводит 2

# Ещё один пример использования функции `bind()` для передачи дополнительного параметра:
func is_specific_number(number, expected):
	return number == expected

func _ready():
	print([1, 3, 4, 7].find_custom(is_specific_number.bind(4))) # Выводит 2
```

<a id="entry-164d6bad82d97f"></a>

### `front() → Variant`

[array.cpp, строка 354](../source/core/40a9e80bd2eb7e.html#f38)

Модификаторы `const`

Возвращает первый элемент массива. Если массив пуст, происходит сбой и возвращается `null`. См. также `back`.
**Примечание:** В отличие от оператора `[]` (`array[0]`), ошибка генерируется без остановки выполнения проекта.

<a id="entry-89488236e08c0d"></a>

### `get(index: int) → Variant`

[array.cpp, строка 525](../source/core/40a9e80bd2eb7e.html#f49)

Модификаторы `const`

Возвращает элемент по заданному `index` в массиве. Если `index` выходит за пределы массива или имеет отрицательное значение, этот метод завершается с ошибкой и возвращает `null`.
Этот метод похож (но не идентичен) оператору `[]`. Наиболее примечательно то, что при сбое этого метода выполнение проекта не приостанавливается, если он запускается из редактора.

<a id="entry-ba6ed7211ecfd6"></a>

### `get_typed_builtin() → int`

[array.cpp, строка 920](../source/core/40a9e80bd2eb7e.html#f81)

Модификаторы `const`

Возвращает встроенный тип [Variant](type-Variant.md) типизированного массива как константу `Variant.Type`. Если массив не типизирован, возвращает `TYPE_NIL`. См. также `is_typed`.

<a id="entry-3afd2eb8e68804"></a>

### `get_typed_class_name() → StringName`

[array.cpp, строка 924](../source/core/40a9e80bd2eb7e.html#f82)

Модификаторы `const`

Возвращает **встроенное** имя класса типизированного массива, если встроенный [Variant](type-Variant.md) тип `TYPE_OBJECT`. В противном случае возвращает пустой [StringName](type-StringName.md). См. также `is_typed` и `Object.get_class`.

<a id="entry-2b3188ab897194"></a>

### `get_typed_script() → Variant`

[array.cpp, строка 928](../source/core/40a9e80bd2eb7e.html#f83)

Модификаторы `const`

Возвращает экземпляр [Script](type-Script.md), связанный с этим типизированным массивом, или `null`, если он не существует. См. также `is_typed`.

<a id="entry-02b68bdbb3cea6"></a>

### `has(value: Variant) → bool`

[array.cpp, строка 497](../source/core/40a9e80bd2eb7e.html#f46)

Модификаторы `const` · keywords `includes, contains`

Возвращает `true`, если массив содержит указанное `value`.



```gdscript
print(["inside", 7].has("inside"))  # Выводит true
print(["inside", 7].has("outside")) # Выводит false
print(["inside", 7].has(7))         # Выводит true
print(["inside", 7].has("7"))       # Выводит false
```




```csharp
Godot.Collections.Array arr = ["inside", 7];
// По соглашению C# этот метод переименован в `Contains`.
GD.Print(arr.Contains("inside"));  // Выводит True
GD.Print(arr.Contains("outside")); // Выводит False
GD.Print(arr.Contains(7));         // Выводит True
GD.Print(arr.Contains("7"));       // Выводит False
```



В GDScript это эквивалентно оператору `in`:


```
if 4 in [2, 4, 6, 8]:
	print("4 уже здесь!") # Будет напечатано.
```


**Примечание:** Из соображений производительности на поиск влияет `value` `Variant.Type`. Например, `7` ([int](type-int.md)) и `7.0` ([float](type-float.md)) не считаются равными для этого метода.

<a id="entry-f153d0206a7651"></a>

### `hash() → int`

[array.cpp, строка 191](../source/core/40a9e80bd2eb7e.html#f26)

Модификаторы `const`

Возвращает хешированное 32-битное целое число, представляющее массив и его содержимое.
**Примечание:** Массивы с одинаковыми хеш-значениями *не* гарантированно будут одинаковыми из-за коллизий хеширования. Напротив, массивы с разными хеш-значениями гарантированно будут разными.

<a id="entry-9a34eaf22765bb"></a>

### `insert(position: int, value: Variant) → int`

[array.cpp, строка 325](../source/core/40a9e80bd2eb7e.html#f35)

Вставляет новый элемент (`value`) по указанному индексу (`position`) в массиве. `position` должен быть между `0` и `size` массива. Если отрицательно, `position` считается относительно конца массива.
Возвращает `OK` в случае успеха или одну из других констант `Error`, если этот метод не выполняется.
**Примечание:** Индекс каждого элемента после `position` необходимо сместить вперед, что может иметь заметные потери производительности, особенно в больших массивах.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[array.cpp, строка 120](../source/core/40a9e80bd2eb7e.html#f11)

Модификаторы `const`

Возвращает `true`, если массив пуст (`[]`). См. также `size`.

<a id="entry-f95a77a6faf11b"></a>

### `is_read_only() → bool`

[array.cpp, строка 944](../source/core/40a9e80bd2eb7e.html#f86)

Модификаторы `const`

Возвращает `true`, если массив доступен только для чтения. См. `make_read_only`.
В GDScript массивы автоматически доступны только для чтения, если объявлены с ключевым словом `const`.

<a id="entry-da057d00097613"></a>

### `is_same_typed(array: Array) → bool`

[array.cpp, строка 904](../source/core/40a9e80bd2eb7e.html#f78)

Модификаторы `const`

Возвращает `true`, если этот массив типизирован так же, как заданный `array`. См. также `is_typed`.

<a id="entry-1d17342cdf1799"></a>

### `is_typed() → bool`

[array.cpp, строка 900](../source/core/40a9e80bd2eb7e.html#f77)

Модификаторы `const`

Возвращает `true`, если массив типизирован. Типизированные массивы могут содержать только элементы определенного типа, как определено конструктором типизированного массива. Методы типизированного массива по-прежнему должны возвращать обобщенный [Variant](type-Variant.md).
В GDScript можно определить типизированный массив со статической типизацией:


```
var numbers: Array[float] = [0.2, 4.2, -2.0]
print(numbers.is_typed()) # Prints true
```

<a id="entry-13a16f84c494dd"></a>

### `make_read_only() → void`

[array.cpp, строка 938](../source/core/40a9e80bd2eb7e.html#f85)

Делает массив доступным только для чтения. Элементы массива не могут быть переопределены другими значениями, и их порядок не может быть изменен. Не применяется к вложенным элементам, таким как словари.
В GDScript массивы автоматически доступны только для чтения, если объявлены с ключевым словом `const`.

<a id="entry-ad9fa9954508d4"></a>

### `map(method: Callable) → Array`

[array.cpp, строка 633](../source/core/40a9e80bd2eb7e.html#f55)

Модификаторы `const`

Вызывает заданный [Callable](type-Callable.md) для каждого элемента в массиве и возвращает новый массив, заполненный значениями, возвращаемыми `method`. 
`method` должен принимать один параметр [Variant](type-Variant.md) (текущий элемент массива) и может возвращать любой [Variant](type-Variant.md).


```
func double(number):
	return number * 2

func _ready():
	print([1, 2, 3].map(double)) # Prints [2, 4, 6]

	# То же, что и выше, но с использованием лямбда-функции.
	print([1, 2, 3].map(func(element): return element * 2))
```


См. также `filter`, `reduce`, `any` и `all`.

<a id="entry-b7d90fb7ec4874"></a>

### `max() → Variant`

[array.cpp, строка 849](../source/core/40a9e80bd2eb7e.html#f72)

Модификаторы `const`

Возвращает максимальное значение, содержащееся в массиве, если все элементы можно сравнить. В противном случае возвращает `null`. См. также `min`.
Чтобы найти максимальное значение с помощью пользовательского компаратора, можно использовать `reduce`.

<a id="entry-639313a749ba80"></a>

### `min() → Variant`

[array.cpp, строка 828](../source/core/40a9e80bd2eb7e.html#f71)

Модификаторы `const`

Возвращает минимальное значение, содержащееся в массиве, если все элементы можно сравнить. В противном случае возвращает `null`. См. также `max`.

<a id="entry-76a77f6f71725c"></a>

### `pick_random() → Variant`

[array.cpp, строка 364](../source/core/40a9e80bd2eb7e.html#f40)

Модификаторы `const`

Возвращает случайный элемент из массива. Генерирует ошибку и возвращает `null`, если массив пуст.



```gdscript
# Может печатать 1, 2, 3.25 или "Привет".
print([1, 2, 3.25, "Привет"].pick_random())
```




```csharp
Godot.Collections.Array array = [1, 2, 3.25f, "Привет"];
GD.Print(array.PickRandom()); // Может печатать 1, 2, 3.25 или "Привет".
```



**Примечание:** Как и многие подобные функции в движке (например, `@GlobalScope.randi` или `shuffle`), этот метод использует общее глобальное случайное начальное число. Чтобы получить предсказуемый результат от этого метода, см. `@GlobalScope.seed`.

<a id="entry-d58e653092f1fe"></a>

### `pop_at(position: int) → Variant`

[array.cpp, строка 802](../source/core/40a9e80bd2eb7e.html#f70)

Удаляет и возвращает элемент массива с индексом `position`. Если отрицательно, `position` считается относительно конца массива. Возвращает `null`, если массив пуст. Если `position` выходит за пределы, также генерируется сообщение об ошибке.
**Примечание:** Этот метод сдвигает индекс каждого элемента после `position` назад, что может иметь заметные потери производительности, особенно в больших массивах.

<a id="entry-80250b417be6b4"></a>

### `pop_back() → Variant`

[array.cpp, строка 781](../source/core/40a9e80bd2eb7e.html#f68)

Удаляет и возвращает последний элемент массива. Возвращает `null`, если массив пуст, без генерации ошибки. См. также `pop_front`.

<a id="entry-b337a01061b5d3"></a>

### `pop_front() → Variant`

[array.cpp, строка 792](../source/core/40a9e80bd2eb7e.html#f69)

Удаляет и возвращает первый элемент массива. Возвращает `null`, если массив пуст, без генерации ошибки. См. также `pop_back`.
**Примечание:** Этот метод сдвигает индекс каждого другого элемента назад, что может иметь заметные издержки производительности, особенно в больших массивах.

<a id="entry-1a2a502b2ce98e"></a>

### `push_back(value: Variant) → void`

[array.cpp, строка 282](../source/core/40a9e80bd2eb7e.html#f31)

Добавляет элемент в конец массива. См. также `push_front`.

<a id="entry-fd9c2ebdce2915"></a>

### `push_front(value: Variant) → void`

[array.cpp, строка 774](../source/core/40a9e80bd2eb7e.html#f67)

Добавляет элемент в начало массива. См. также `push_back`.
**Примечание:** Этот метод сдвигает индекс каждого другого элемента вперед, что может иметь заметные издержки производительности, особенно в больших массивах.

<a id="entry-06b8b77e98268b"></a>

### `reduce(method: Callable, accum: Variant = null) → Variant`

[array.cpp, строка 652](../source/core/40a9e80bd2eb7e.html#f56)

Модификаторы `const`

Вызывает заданный [Callable](type-Callable.md) для каждого элемента в массиве, накапливает результат в `accum`, затем возвращает его.
Метод `method` принимает два аргумента: текущее значение `accum` и текущий элемент массива. Если `accum` равен `null` (как по умолчанию), итерация начнется со второго элемента, а первый будет использоваться как начальное значение `accum`.


```
func sum(accum, number):
	return accum + number

func _ready():
	print([1, 2, 3].reduce(sum, 0))  # Выводит 6
	print([1, 2, 3].reduce(sum, 10)) # Выводит 16

	# То же, что и выше, но с использованием лямбда-функции.
	print([1, 2, 3].reduce(func(accum, number): return accum + number, 10))
```


Если `max` нежелателен, этот метод также можно использовать для реализации пользовательского компаратора:


```
func _ready():
	var arr = [Vector2i(5, 0), Vector2i(3, 4), Vector2i(1, 2)]

	var longest_vec = arr.reduce(func(max, vec): return vec if is_length_greater(vec, max) else max)
	print(longest_vec) # Выводит (3, 4)

func is_length_greater(a, b):
	return a.length() > b.length()
```


Этот метод также можно использовать для подсчета количества элементов в массиве, удовлетворяющих определенному условию, аналогично `count`:


```
func is_even(number):
	return number % 2 == 0

func _ready():
	var arr = [1, 2, 3, 4, 5]
	# Если текущий элемент четный, увеличиваем count, в противном случае оставляем count прежним.
	var even_count = arr.reduce(func(count, next): return count + 1 if is_even(next) else count, 0)
	print(even_count) # Выводит 2
```


См. также `map`, `filter`, `any` и `all`.

<a id="entry-9a7487eee89869"></a>

### `remove_at(position: int) → void`

[array.cpp, строка 504](../source/core/40a9e80bd2eb7e.html#f47)

Удаляет элемент из массива по заданному индексу (`position`). Если индекс выходит за пределы массива, этот метод завершается ошибкой. Если индекс отрицательный, `position` считается относительным к концу массива.
Если вам нужно вернуть удаленный элемент, используйте `pop_at`. Для удаления элемента по значению используйте `erase` вместо этого.
**Примечание:** Этот метод сдвигает индекс каждого элемента после `position` назад, что может заметно снизить производительность, особенно в больших массивах.

<a id="entry-6770114dfba501"></a>

### `resize(size: int) → int`

[array.cpp, строка 306](../source/core/40a9e80bd2eb7e.html#f33)

Устанавливает количество элементов массива равным `size`. Если `size` меньше текущего размера массива, элементы в конце удаляются. Если `size` больше, добавляются новые элементы по умолчанию (обычно `null`) в зависимости от типа массива.
Возвращает `OK` в случае успеха или одну из следующих констант `Error`, если этот метод не срабатывает: `ERR_LOCKED`, если массив доступен только для чтения, `ERR_INVALID_PARAMETER`, если размер отрицательный, или `ERR_OUT_OF_MEMORY`, если выделение памяти не удается. Используйте `size`, чтобы узнать фактический размер массива после изменения размера.
**Примечание:** Вызов этого метода один раз и назначение новых значений выполняется быстрее, чем вызов `append` для каждого нового элемента.

<a id="entry-e0d7b6901ef649"></a>

### `reverse() → void`

[array.cpp, строка 769](../source/core/40a9e80bd2eb7e.html#f66)

Меняет порядок всех элементов в массиве на обратный.

<a id="entry-c91a273007322c"></a>

### `rfind(what: Variant, from: int = -1) → int`

[array.cpp, строка 420](../source/core/40a9e80bd2eb7e.html#f43)

Модификаторы `const`

Возвращает индекс **последнего** вхождения `what` в этом массиве или `-1`, если их нет. Начало поиска можно указать с помощью `from`, продолжая до начала массива. Этот метод является обратным `find`.

<a id="entry-9afb7fa6002f47"></a>

### `rfind_custom(method: Callable, from: int = -1) → int`

[array.cpp, строка 445](../source/core/40a9e80bd2eb7e.html#f44)

Модификаторы `const`

Возвращает индекс **последнего** элемента массива, который заставляет `method` возвращать `true` или `-1`, если их нет. Начало поиска можно указать с помощью `from`, продолжая до начала массива. Этот метод является обратным `find_custom`.

<a id="entry-fb414aee8c422b"></a>

### `set(index: int, value: Variant) → void`

[array.cpp, строка 517](../source/core/40a9e80bd2eb7e.html#f48)

Устанавливает значение элемента с указанным `index` на указанное `value`. Это не изменит размер массива, а только изменит значение с индексом, уже имеющимся в массиве. Это то же самое, что использовать оператор `[]` (`array[index] = value`).

<a id="entry-88e4d78021de73"></a>

### `shuffle() → void`

[array.cpp, строка 743](../source/core/40a9e80bd2eb7e.html#f63)

Перемешивает все элементы массива в случайном порядке.
**Примечание:** Как и многие подобные функции в движке (например, `@GlobalScope.randi` или `pick_random`), этот метод использует общее глобальное случайное начальное число. Чтобы получить предсказуемый результат от этого метода, см. `@GlobalScope.seed`.

<a id="entry-5f2e8df81dbe9a"></a>

### `size() → int`

[array.cpp, строка 116](../source/core/40a9e80bd2eb7e.html#f10)

Модификаторы `const`

Возвращает количество элементов в массиве. Пустые массивы (`[]`) всегда возвращают `0`. См. также `is_empty`.

<a id="entry-e210592f65ac8e"></a>

### `slice(begin: int, end: int = 2147483647, step: int = 1, deep: bool = false) → Array`

[array.cpp, строка 568](../source/core/40a9e80bd2eb7e.html#f53)

Модификаторы `const`

Возвращает новый [Array](type-Array.md), содержащий элементы этого массива, от индекса `begin` (включительно) до `end` (исключительно), каждые `step` элементов.
Если `begin` или `end` отрицательны, их значение относительно конца массива.
Если `step` отрицателен, этот метод выполняет итерацию по массиву в обратном порядке, возвращая срез, упорядоченный в обратном порядке. Чтобы это работало, `begin` должен быть больше `end`.
Если `deep` равен `true`, все вложенные элементы [Array](type-Array.md) и [Dictionary](type-Dictionary.md) в срезе дублируются из оригинала, рекурсивно. См. также `duplicate`.


```
var letters = ["A", "B", "C", "D", "E", "F"]

print(letters.slice(0, 2))  # Выводит ["A", "B"]
print(letters.slice(2, -2)) # Выводит ["C", "D"]
print(letters.slice(-2, 6)) # Выводит ["E", "F"]

print(letters.slice(0, 6, 2))  # Выводит ["A", "C", "E"]
print(letters.slice(4, 1, -1)) # Выводит ["E", "D", "C"]
```

<a id="entry-2afa618df51000"></a>

### `sort() → void`

[array.cpp, строка 733](../source/core/40a9e80bd2eb7e.html#f61)

Сортирует массив в порядке возрастания. Окончательный порядок зависит от сравнения "меньше" (`<`) между элементами.



```gdscript
var numbers = [10, 5, 2.5, 8]
numbers.sort()
print(numbers) # Prints [2.5, 5, 8, 10]
```




```csharp
Godot.Collections.Array numbers = [10, 5, 2.5, 8];
numbers.Sort();
GD.Print(numbers); // Prints [2.5, 5, 8, 10]
```



**Примечание:** Используемый алгоритм сортировки не является [стабильным](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability). Это означает, что эквивалентные элементы (такие как `2` и `2.0`) могут иметь измененный порядок при вызове `sort`.

<a id="entry-aca85b7ea5c9a1"></a>

### `sort_custom(func: Callable) → void`

[array.cpp, строка 738](../source/core/40a9e80bd2eb7e.html#f62)

Сортирует массив с использованием пользовательского [Callable](type-Callable.md).
`func` вызывается столько раз, сколько необходимо, получая два элемента массива в качестве аргументов. Функция должна возвращать `true`, если первый элемент должен быть перемещен *перед* вторым, в противном случае она должна возвращать `false`.


```
func sort_ascending(a, b):
	if a[1] < b[1]:
		return true
	return false

func _ready():
	var my_items = [["Tomato", 5], ["Apple", 9], ["Rice", 4]]
	my_items.sort_custom(sort_ascending)
	print(my_items) # Prints [["Rice", 4], ["Tomato", 5], ["Apple", 9]]

	#Сортировка по убыванию с использованием лямбда-функции.
	my_items.sort_custom(func(a, b): return a[1] > b[1])
	print(my_items) # Prints [["Apple", 9], ["Tomato", 5], ["Rice", 4]]
```


Также может потребоваться использовать этот метод для сортировки строк в естественном порядке с помощью `String.naturalnocasecmp_to`, как в следующем примере:


```
var files = ["newfile1", "newfile2", "newfile10", "newfile11"]
files.sort_custom(func(a, b): return a.naturalnocasecmp_to(b) < 0)
print(files) # Prints ["newfile1", "newfile2", "newfile10", "newfile11"]
```


**Примечание:** В C# этот метод не поддерживается.
**Примечание:** Используемый алгоритм сортировки не является [стабильным](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability). Это означает, что значения, считающиеся равными, могут иметь измененный порядок при вызове этого метода.
**Примечание:** Не следует рандомизировать возвращаемое значение `func`, так как алгоритм пирамидальной сортировки ожидает согласованного результата. Рандомизация возвращаемого значения приведет к неожиданному поведению.

## Конструкторы

<a id="entry-c6002683c62a81"></a>

### `Array() → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает пустой [Array](type-Array.md).

<a id="entry-07a866e635ab45"></a>

### `Array(base: Array, type: int, class_name: StringName, script: Variant) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает типизированный массив из массива `base`. Типизированный массив может содержать только элементы заданного типа или те, которые наследуются от заданного класса, как описано в параметрах этого конструктора:
- `type` — встроенный тип [Variant](type-Variant.md), как одна из констант `Variant.Type`.
- `class_name` — имя встроенного класса (см. `Object.get_class`).
- `script` — связанный скрипт. Он должен быть экземпляром [Script](type-Script.md) или `null`.
Если `type` не является `TYPE_OBJECT`, `class_name` должен быть пустым [StringName](type-StringName.md), а `script` должен быть `null`.


```
class_name Sword
extends Node

class Stats:
	pass

func _ready():
	var a = Array([], TYPE_INT, "", null)               # Array[int]
	var b = Array([], TYPE_OBJECT, "Node", null)        # Array[Node]
	var c = Array([], TYPE_OBJECT, "Node", Sword)       # Array[Sword]
	var d = Array([], TYPE_OBJECT, "RefCounted", Stats) # Array[Stats]
```


Элементы массива `base` преобразуются при необходимости. Если это невозможно или `base` уже типизирован, этот конструктор завершается ошибкой и возвращает пустой [Array](type-Array.md).
В GDScript этот конструктор обычно не нужен, так как можно создать типизированный массив посредством статической типизации:


```
var numbers: Array[float] = []
var children: Array[Node] = [$Node, $Sprite2D, $RigidBody3D]

var integers: Array[int] = [0.2, 4.5, -2.0]
print(integers) # Выводит [0, 4, -2]
```

<a id="entry-de17ab83330790"></a>

### `Array(from: Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Возвращает тот же массив, что и `from`. Если вам нужна копия массива, используйте `duplicate`.

<a id="entry-6391d9d31edcb2"></a>

### `Array(from: PackedByteArray) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedByteArray](type-PackedByteArray.md).

<a id="entry-22684ad52d372c"></a>

### `Array(from: PackedColorArray) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedColorArray](type-PackedColorArray.md).

<a id="entry-9cd5bd6c42c64a"></a>

### `Array(from: PackedFloat32Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [Packed Float32Array].

<a id="entry-c8d7e8784c3cbc"></a>

### `Array(from: PackedFloat64Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedFloat64Array](type-PackedFloat64Array.md).

<a id="entry-056cfc72a5d3b5"></a>

### `Array(from: PackedInt32Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedInt32Array](type-PackedInt32Array.md).

<a id="entry-79dbe9e7e988d0"></a>

### `Array(from: PackedInt64Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedInt64Array](type-PackedInt64Array.md).

<a id="entry-78d33ed56edd82"></a>

### `Array(from: PackedStringArray) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedStringArray](type-PackedStringArray.md).

<a id="entry-024c4bfd268120"></a>

### `Array(from: PackedVector2Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedVector2Array](type-PackedVector2Array.md).

<a id="entry-224a8f52ccfe56"></a>

### `Array(from: PackedVector3Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedVector3Array](type-PackedVector3Array.md).

<a id="entry-91eedc1ef0d9ef"></a>

### `Array(from: PackedVector4Array) → Array`

[array.cpp, строка 874](../source/core/40a9e80bd2eb7e.html#f74) · [array.cpp, строка 952](../source/core/40a9e80bd2eb7e.html#f88) · [array.cpp, строка 957](../source/core/40a9e80bd2eb7e.html#f89) · [array.cpp, строка 963](../source/core/40a9e80bd2eb7e.html#f90) · [Array.cs, строка 38](../source/modules/7b222db775bbaf.html#f0) · [Array.cs, строка 52](../source/modules/7b222db775bbaf.html#f1) · [Array.cs, строка 68](../source/modules/7b222db775bbaf.html#f2) · [Array.cs, строка 90](../source/modules/7b222db775bbaf.html#f3) · [Array.cs, строка 105](../source/modules/7b222db775bbaf.html#f4) · [Array.cs, строка 114](../source/modules/7b222db775bbaf.html#f5) · [Array.cs, строка 129](../source/modules/7b222db775bbaf.html#f6) · [Array.cs, строка 138](../source/modules/7b222db775bbaf.html#f7) · [Array.cs, строка 153](../source/modules/7b222db775bbaf.html#f8) · [Array.cs, строка 162](../source/modules/7b222db775bbaf.html#f9) · [Array.cs, строка 175](../source/modules/7b222db775bbaf.html#f10) · [Array.cs, строка 1116](../source/modules/7b222db775bbaf.html#f52) · [Array.cs, строка 1136](../source/modules/7b222db775bbaf.html#f53) · [Array.cs, строка 1150](../source/modules/7b222db775bbaf.html#f54) · [Array.cs, строка 1169](../source/modules/7b222db775bbaf.html#f55) · [Array.cs, строка 1188](../source/modules/7b222db775bbaf.html#f56)

Создает массив из [PackedVector4Array](type-PackedVector4Array.md).

## Операторы

<a id="entry-7c2b86fde2d5e3"></a>

### `operator !=(right: Array) → bool`

Возвращает `true`, если размер массива или его элементов отличается от `right`.

<a id="entry-355f25d8723982"></a>

### `operator +(right: Array) → Array`

Добавляет массив `right` к левому операнду, создавая новый [Array](type-Array.md). Это также известно как конкатенация массивов.



```gdscript
var array1 = ["One", 2]
var array2 = [3, "Four"]
print(array1 + array2) # Prints ["One", 2, 3, "Four"]
```




```csharp
// Обратите внимание, что конкатенация невозможна с собственным типом массива C#.
Godot.Collections.Array array1 = ["One", 2];
Godot.Collections.Array array2 = [3, "Four"];
GD.Print(array1 + array2); // Prints ["One", 2, 3, "Four"]
```



**Примечание:** Для существующих массивов `append_array` гораздо эффективнее, чем конкатенация и присваивание с помощью оператора `+=`.

<a id="entry-f1277f9834bf78"></a>

### `operator <(right: Array) → bool`

Сравнивает элементы обоих массивов по порядку, начиная с индекса `0` и заканчивая последним общим индексом для обоих массивов. Для каждой пары элементов возвращает `true`, если элемент этого массива меньше, чем `right`, `false`, если этот элемент больше. В противном случае переходит к следующей паре.
Если все искомые элементы равны, возвращает `true`, если размер этого массива меньше, чем `right`, в противном случае возвращает `false`.

<a id="entry-f41588357503fb"></a>

### `operator <=(right: Array) → bool`

Сравнивает элементы обоих массивов по порядку, начиная с индекса `0` и заканчивая последним общим индексом для обоих массивов. Для каждой пары элементов возвращает `true`, если элемент этого массива меньше, чем `right`, `false`, если этот элемент больше. В противном случае переходит к следующей паре.
Если все искомые элементы равны, возвращает `true`, если размер этого массива меньше или равен `right`, в противном случае возвращает `false`.

<a id="entry-cd118f1b2dba33"></a>

### `operator ==(right: Array) → bool`

Сравнивает левый операнд [Array](type-Array.md) с `right` [Array](type-Array.md). Возвращает `true`, если размеры и содержимое массивов равны, в противном случае `false` .

<a id="entry-008a6b6231540b"></a>

### `operator >(right: Array) → bool`

Сравнивает элементы обоих массивов по порядку, начиная с индекса `0` и заканчивая последним общим индексом для обоих массивов. Для каждой пары элементов возвращает `true`, если элемент этого массива больше, чем `right`, `false`, если этот элемент меньше. В противном случае переходит к следующей паре.
Если все искомые элементы равны, возвращает `true`, если размер этого массива больше, чем `right`, в противном случае возвращает `false`.

<a id="entry-9c2cc585cd6bc8"></a>

### `operator >=(right: Array) → bool`

Сравнивает элементы обоих массивов по порядку, начиная с индекса `0` и заканчивая последним общим индексом для обоих массивов. Для каждой пары элементов возвращает `true`, если элемент этого массива больше, чем `right`, `false`, если этот элемент меньше. В противном случае переходит к следующей паре.
Если все искомые элементы равны, возвращает `true`, если размер этого массива больше или равен `right`, в противном случае возвращает `false`.

<a id="entry-617a8a5591108b"></a>

### `operator [](index: int) → Variant`

Возвращает элемент [Variant](type-Variant.md) по указанному `index`. Массивы начинаются с индекса 0. Если `index` больше или равен `0`, элемент извлекается, начиная с начала массива. Если `index` — отрицательное значение, элемент извлекается, начиная с конца. Доступ к массиву за пределами границ вызовет ошибку времени выполнения, приостанавливая выполнение проекта, если он запущен из редактора.

## Реализация в исходниках

- [core/variant/array.cpp](../source/core/40a9e80bd2eb7e.html)
- [core/variant/array.h](../source/core/4612b889d67149.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `Variant`

Отдельный деструктор · да. Доступ по ключу · нет.

- `Array == Variant → bool`
- `Array != Variant → bool`
- `Array not  → bool`
- `Array in Dictionary → bool`
- `Array == Array → bool`
- `Array != Array → bool`
- `Array < Array → bool`
- `Array <= Array → bool`
- `Array > Array → bool`
- `Array >= Array → bool`
- `Array + Array → Array`
- `Array in Array → bool`
- Конструктор ABI №0 · `Array()`
- Конструктор ABI №1 · `Array(from: Array)`
- Конструктор ABI №2 · `Array(base: Array, type: int, class_name: StringName, script: Variant)`
- Конструктор ABI №3 · `Array(from: PackedByteArray)`
- Конструктор ABI №4 · `Array(from: PackedInt32Array)`
- Конструктор ABI №5 · `Array(from: PackedInt64Array)`
- Конструктор ABI №6 · `Array(from: PackedFloat32Array)`
- Конструктор ABI №7 · `Array(from: PackedFloat64Array)`
- Конструктор ABI №8 · `Array(from: PackedStringArray)`
- Конструктор ABI №9 · `Array(from: PackedVector2Array)`
- Конструктор ABI №10 · `Array(from: PackedVector3Array)`
- Конструктор ABI №11 · `Array(from: PackedColorArray)`
- Конструктор ABI №12 · `Array(from: PackedVector4Array)`
