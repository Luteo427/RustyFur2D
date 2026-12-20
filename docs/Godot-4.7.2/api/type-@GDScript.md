# @GDScript

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/doc_classes/@GDScript.xml)

Встроенные в GDScript константы, функции и аннотации.

Список служебных функций и аннотаций, доступных из любого скрипта, написанного на GDScript.
Список глобальных функций и констант, к которым можно обращаться в любом скриптовом языке, см. в [@GlobalScope](type-@GlobalScope.md).

## Руководства

- [GDScript exports](../manual/tutorials/scripting/gdscript/gdscript_exports.html)

## Методы

<a id="entry-4e610d14ea3819"></a>

### `Color8(r8: int, g8: int, b8: int, a8: int = 255) → Color`

Возвращает [Color](type-Color.md), построенный из красного (`r8`), зеленого (`g8`), синего (`b8`) и, по желанию, альфа (`a8`) целочисленных каналов, каждый делится на `255.0` для получения конечного значения. Использование `Color8` вместо стандартного конструктора [Color](type-Color.md) полезно когда нужно точно соответствовать значения цвета в [Image](type-Image.md).


```
.
var red = Color8(255, 0, 0)                            # То же самое, что Color(1, 0, 0).
var dark_blue = Color8(0, 0, 51)                # То же, что Color(0, 0, 0.2).
var my_color = Color8(306, 255, 0, 102) # То же, что Color(1.2, 1, 0, 0.4).
```

.
**Примечание:** Из-за меньшей точности `Color8` по сравнению со стандартным конструктором [Color](type-Color.md), цвет созданный с `Color8` обычно не будет равен тому же цвету созданному с помощью стандартного конструктора [Color](type-Color.md). Используйте `Color.is_equal_approx` для сравнений чтобы избежать проблем с ошибкой точности плавающей точки.

**deprecated** Вместо этого используйте `Color.from_rgba8`.

<a id="entry-c9f646016ca012"></a>

### `assert(condition: bool, message: String = "") → void`

Проверяет, что `condition` `true`. Если `condition` равен `false`, генерируется ошибка, и текущий метод возвращает значение по умолчанию. При запуске из редактора неудачные проверки также приводят к остановке отладчика. Это можно использовать как более надежную форму `@GlobalScope.push_error` для сообщения об ошибках разработчикам проекта или пользователям плагинов.
В дополнение к общему сообщению «Проверка не удалась» можно отобразить необязательное `message`. Вы можете использовать его для предоставления дополнительных сведений о причинах сбоя проверки.
**Предупреждение:** В целях повышения производительности код внутри `assert` выполняется только в отладочных сборках или при запуске проекта из редактора. Не включайте код с побочными эффектами в вызов `assert`. В противном случае проект будет вести себя иначе при экспорте в режиме выпуска.


```
# Представьте, что мы всегда хотим, чтобы скорость находилась в диапазоне от 0 до 20.
var speed = -10
assert(speed < 20) # Истина, программа будет продолжена.
assert(speed >= 0) # Ложь, программа будет остановлена.
assert(speed >= 0 and speed < 20) # Также можно объединить два условных оператора в одну проверку.
assert(speed < 20, "Ограничение скорости — 20") # Показать сообщение.
```


**Примечание:** `assert` — это ключевое слово, а не функция. Поэтому вы не можете получить к нему доступ как к [Callable](type-Callable.md) или использовать его внутри выражений.

<a id="entry-ae6a729180d200"></a>

### `char(code: int) → String`

Возвращает один символ (в виде [String](type-String.md) длиной 1) заданной кодовой точки Unicode `code`.


```
print(char(65))     # Выводит "A"
print(char(129302)) # Выводит "🤖" (эмодзи с лицом робота)
```


Это метод, обратный методу `ord`. См. также `String.chr` и `String.unicode_at`.

<a id="entry-0d0d1f3d600473"></a>

### `convert(what: Variant, type: int) → Variant`

Аргумент `type` · Перечисление `Variant.Type`

Преобразует `what` в `type` наилучшим образом. Тип `type` использует значения `Variant.Type`.


```
.
var a = [4, 2.5, 1.2]
print(a is Array) # Выводит true

var b = convert(a, TYPE_PACKED_BYTE_ARRAY)
print(b)                 # Выводит [4, 2, 1]
print(b is Array) # Выводит false
```

**deprecated** Вместо этого используйте `@GlobalScope.type_convert`.

<a id="entry-6992c555ca3c20"></a>

### `dict_to_inst(dictionary: Dictionary) → Object`

Преобразует словарь `dictionary` (ранее созданный с помощью `inst_to_dict`) обратно в экземпляр объекта. Полезно для десериализации.

**deprecated** Вместо этого используйте `JSON.to_native` или `Object.get_property_list`.

<a id="entry-81698333142595"></a>

### `get_stack() → Array`

Возвращает массив словарей, представляющих текущий стек вызовов.


```
func _ready():
	foo()

func foo():
	bar()

func bar():
	print(get_stack())
```


Начиная с `_ready()`, `bar()` выведет:


```
[{function:bar, line:12, source:res://script.gd}, {function:foo, line:9, source:res://script.gd}, {function:_ready, line:6, source:res://script.gd}]
```


См. также `print_debug`, `print_stack` и `Engine.capture_script_backtraces`.
**Примечание:** По умолчанию обратные трассировки доступны только в редакторских и отладочных сборках. Чтобы включить их и в релизных сборках, необходимо включить `ProjectSettings.debug/settings/gdscript/always_track_call_stacks`.

<a id="entry-ebda73d79b5fa5"></a>

### `inst_to_dict(instance: Object) → Dictionary`

Возвращает переданный `instance`, преобразованный в словарь. Может быть полезен для сериализации.


```
.
var foo = «bar»
func _ready():
	var d = inst_to_dict(self)
	print(d.keys())
	print(d.values())
```

.
Выводит:


```
[@subpath, @path, foo]
[, res://test.gd, bar]
```


**Примечание:** Эта функция может быть использована только для сериализации объектов с вложенным [GDScript](type-GDScript.md), хранящимся в отдельном файле. Объекты без пользовательского скрипта, со скриптом на другом языке, или со встроенным скриптом не поддерживаются.
**Примечание:** Эта функция не является рекурсивной, что означает, что вложенные объекты не будут представлены в виде словарей. Кроме того, свойства, передаваемые по ссылке ([Object](type-Object.md), [Dictionary](type-Dictionary.md), [Array](type-Array.md) и упакованные массивы) копируются по ссылке, а не дублируются.

**deprecated** Вместо этого используйте `JSON.from_native` или `Object.get_property_list`.

<a id="entry-c7ecb4e9176aff"></a>

### `is_instance_of(value: Variant, type: Variant) → bool`

Возвращает `true`, если `value` является экземпляром `type`. Значение `type` должно быть одним из следующих:
- Константа из перечисления `Variant.Type`, например `TYPE_INT`.
- Класс, производный от [Object](type-Object.md), существующий в [ClassDB](type-ClassDB.md), например [Node](type-Node.md).
- [Script](type-Script.md) (можно использовать любой класс, включая внутренний).
В отличие от правого операнда оператора `is`, `type` может быть неконстантным значением. Оператор `is` поддерживает больше возможностей (таких как типизированные массивы и словари). Используйте оператор вместо этого метода, если вам не нужно динамически проверять тип.
**Примеры:**


```
print(is_instance_of(a, TYPE_INT))
print(is_instance_of(a, Node))
print(is_instance_of(a, MyClass))
print(is_instance_of(a, MyClass.InnerClass))
```


**Примечание:** Если `value` и/или `type` являются освобожденными объектами (см. `@GlobalScope.is_instance_valid`), или `type` не является одним из вышеперечисленных вариантов, этот метод вызовет ошибку во время выполнения.
См. также `@GlobalScope.typeof`, `Object.is_class`, `Object.get_script`, `Array.is_same_typed` (и другие методы [Array](type-Array.md)), `Dictionary.is_same_typed` (и другие методы [Dictionary](type-Dictionary.md)).

<a id="entry-d0a0539172c431"></a>

### `len(var: Variant) → int`

Возвращает длину указанного Variant `var`. Длина может быть количеством символов [String](type-String.md) или [StringName](type-StringName.md), количеством элементов любого типа массива или размером [Dictionary](type-Dictionary.md). Для любого другого типа Variant генерируется ошибка времени выполнения и выполнение останавливается.


```
a = [1, 2, 3, 4]
len(a) # Вернёт 4

b = "Hello!"
len(b) # Вернёт 6
```

<a id="entry-088b3a5a44320e"></a>

### `load(path: String) → Resource`

Возвращает данные вида [Resource](type-Resource.md) из файловой системы, расположенный по абсолютному адресу `path`. Если на ресурс уже присутствуют ссылки в другом месте (например, в другом скрипте или сцене), он загружается с диска при вызове функции, что может вызвать небольшую задержку, особенно при загрузке больших сцен. Чтобы избежать ненужных задержек при многократной загрузке, храните ресурс в переменной, либо используйте `preload`. Этот способ является эквивалентом `ResourceLoader.load` с параметром `ResourceLoader.CACHE_MODE_REUSE`.
**Примечание:** Пути к ресурсам можно получить, щелкнув правой кнопкой мыши на нужном ресурсе в окне файлов проекта и выбрав опцию "Скопировать путь", или перетащив файл из окна файлов проекта в текущий сценарий.


```
# Загрузите сцену с наименованием "main", расположенную в корне каталога проекта, и кэшируйте ее в переменную.
var main = load("res://main.tscn") # main будет содержать ресурс типа "Сжатая сцена".
```


**Важно:** Относительные пути * не * относятся к скрипту, вызывающему этот метод, вместо этого он имеет префикс `"res://"`. Загрузка из относительных путей может работать не так, как ожидалось.
Данная функция является упрощенной версией `ResourceLoader.load`, которую можно использовать для более сложных сценариев.
**Примечание:** Для загрузки файлов с помощью этой функции, их необходимо предварительно импортировать в движок. Если требуется загрузить [Image](type-Image.md) во время выполнения, можно использовать `Image.load`. Если вам необходимо импортировать аудиофайлы, вы можете воспользоваться фрагментом, описанным в `AudioStreamMP3.data`.
**Примечание:** Если параметр `ProjectSettings.editor/export/convert_text_resources_to_binary` имеет значение `true`, то `@GDScript.load` не сможет прочитать преобразованные файлы в экспортируемом проекте. Если вы полагаетесь на подгрузку по ходу работы проекта файлов, присутствующих в пакете "PCK", во время выполнения проекта, установите параметр `ProjectSettings.editor/export/convert_text_resources_to_binary` как `false`.

<a id="entry-11af5f8d7ebe4b"></a>

### `ord(char: String) → int`

Возвращает целое число, представляющее кодовую точку Unicode заданного символа `char`, которая должна быть строкой длиной 1.


```
print(ord("A")) # Выводит 65
print(ord("🤖")) # Выводит 129302
```


Это метод, обратный методу `char`. См. также `String.chr` и `String.unicode_at`.

<a id="entry-9a7c5ddac41925"></a>

### `preload(path: String) → Resource`

Возвращает ресурс [Resource](type-Resource.md) из файловой системы, расположенной по адресу `path`. Во время выполнения скрипта ресурс загружается при разборе скрипта. Эта функция фактически выступает в качестве ссылки на этот ресурс. Обратите внимание, что данная функция требует, чтобы `path` был константой [String](type-String.md). Если необходимо загрузить ресурс из динамического/переменного пути, используйте `load`.
**Примечание:** Пути к ресурсам можно получить, щелкнув правой кнопкой мыши на ресурсе в панели активов и выбрав "Copy Path", или перетащив файл из дока FileSystem в текущий скрипт.


```
# Создаем экземпляр сцены.
var diamond = preload("res://diamond.tscn").instantiate()
```


**Примечание:** `preload` - это ключевое слово, а не функция. Поэтому вы не можете получить к нему доступ как к [Callable](type-Callable.md).

<a id="entry-85764ee2c7af80"></a>

### `print_debug() → void`

Модификаторы `vararg`

Аналогично `@GlobalScope.print`, но при запуске с включённым отладчиком включает текущий кадр стека.
Вывод в консоли может выглядеть следующим образом:


```
Test print
At: res://test.gd:15:_process()
```


См. также `print_stack`, `get_stack` и `Engine.capture_script_backtraces`.
**Примечание:** По умолчанию обратные трассировки доступны только в редакторских и отладочных сборках. Чтобы включить их и в релизных сборках, необходимо включить `ProjectSettings.debug/settings/gdscript/always_track_call_stacks`.

<a id="entry-e4b6a87937ea19"></a>

### `print_stack() → void`

Выводит трассировку стека в текущем месте кода.
Вывод в консоли может выглядеть следующим образом:


```
Frame 0 - res://test.gd:16 in function '_process'
```


См. также `print_debug`, `get_stack` и `Engine.capture_script_backtraces`.
**Примечание:** По умолчанию обратные трассировки доступны только в редакторских и отладочных сборках. Чтобы включить их и в релизных сборках, необходимо включить `ProjectSettings.debug/settings/gdscript/always_track_call_stacks`.

<a id="entry-cb19e04ce99622"></a>

### `range() → Array`

Модификаторы `vararg` · keywords `seq`

Возвращает массив с указанным диапазоном. `range` можно вызвать тремя способами:
`range(n: int)`: Начинается с 0, увеличивается с шагом 1 и останавливается *перед* `n`. Аргумент `n` является **исключающим**.
`range(b: int, n: int)`: начинается с `b`, увеличивается с шагом 1 и останавливается *перед* `n`. Аргументы `b` и `n` являются **включающими** и **исключающими** соответственно.
`range(b: int, n: int, s: int)`: Начинается с `b`, увеличивается/уменьшается с шагом `s` и останавливается *перед* `n`. Аргументы `b` и `n` являются **включающими** и **исключающими** соответственно. Аргумент `s` **может** быть отрицательным, но не `0`. Если `s` равен `0`, выводится сообщение об ошибке.
`range` преобразует все аргументы в [int](type-int.md) перед обработкой.
**Примечание:** Возвращает пустой массив, если ни одно значение не соответствует ограничению значения (например, `range(2, 5, -1)` или `range(5, 5, 1)`).
**Примеры:**


```
print(range(4))        # Выводит [0, 1, 2, 3]
print(range(2, 5))     # Выводит [2, 3, 4]
print(range(0, 6, 2))  # Выводит [0, 2, 4]
print(range(4, 1, -1)) # Выводит [4, 3, 2]
```


Чтобы выполнить итерацию по [Array](type-Array.md) в обратном направлении, используйте:


```
var array = [3, 6, 9]
for i in range(array.size() - 1, -1, -1):
	print(array[i])
```


Получаем на выходе:


```
9
6
3
```


Чтобы выполнить итерацию по [float](type-float.md), преобразуйте их в цикле.


```
for i in range (3, 0, -1):
	print(i / 10.0)
```


Получаем на выходе:


```
0.3
0.2
0.1
```

<a id="entry-b30e95dc2d233a"></a>

### `type_exists(type: StringName) → bool`

Возвращает `true`, если данный [Object](type-Object.md)-производный класс существует в [ClassDB](type-ClassDB.md). Учитывайте, что [Variant](type-Variant.md) типы данных не зарегестрированны в [ClassDB](type-ClassDB.md).


```
type_exists("Sprite2D") # Возвращает true
type_exists("NonExistentClass") # Возвращает false
```

**deprecated** Вместо этого используйте `ClassDB.class_exists`.

## Аннотации

<a id="entry-a66ca8cfdca78b"></a>

### `@abstract() → void`

Помечает класс или метод как абстрактный.
Абстрактный класс — это класс, экземпляр которого невозможно создать напрямую. Вместо этого он предназначен для наследования другими классами. Попытка создать экземпляр абстрактного класса приведёт к ошибке.
Абстрактный метод — это метод, не имеющий реализации. Поэтому после заголовка функции ожидается символ новой строки или точка с запятой. Это определяет соглашение, которому должны соответствовать наследующие классы, поскольку сигнатура метода должна быть совместима при переопределении.
Наследующие классы должны либо предоставлять реализации для всех абстрактных методов, либо наследующий класс должен быть помечен как абстрактный. Если у класса есть хотя бы один абстрактный метод (собственный или нереализованный унаследованный), то он также должен быть помечен как абстрактный. Однако обратное неверно: абстрактный класс может не иметь абстрактных методов.


```
@abstract class Shape:
	@abstract func draw()

class Circle extends Shape:
	func draw():
		print("Рисование круга.")

class Square extends Shape:
	func draw():
		print("Рисование квадрата.")
```

<a id="entry-0661e861707ac5"></a>

### `@export() → void`

Отметьте следующее свойство как экспортированное (его можно редактировать в панели инспектора и сохранить на диске). Для управления типом экспортируемого свойства используйте нотацию подсказки типа.


```
extends Node

enum Direction {LEFT, RIGHT, UP, DOWN}

# встроенные типы.
@export var string = ""
@export var int_number = 5
@export var float_number: float = 5

# Перечисления
@export var type: Variant.Type
@export var format: Image.Format
@export var direction: Direction

# Ресурсы.
@export var image: Image
@export var custom_resource: CustomResource

# Узлы.
@export var node: Node
@export var custom_node: CustomNode

# Типизированные массивы.
@export var int_array: Array[int]
@export var direction_array: Array[Direction]
@export var image_array: Array[Image]
@export var node_array: Array[Node]
```


**Примечание.** Пользовательские ресурсы и узлы должны быть зарегистрированы как глобальные классы с использованием `class_name`.
**Примечание:** Экспорт узлов поддерживается только в классах, производных от [Node](type-Node.md), и имеет ряд других ограничений.

<a id="entry-09fbe50974c2bf"></a>

### `@export_category(name: String) → void`

Определяет новую категорию для следующих экспортируемых свойств. Помогает организовать свойства в Инспекторском доке.
Также просмотрите `PROPERTY_USAGE_CATEGORY`.


```
@export_category("Statistics")
@export var hp = 30
@export var speed = 1.25
```


**Примечание:** Категории в листе Инспекторского дока обычно разделяют свойства с других классов (Node, Node2D, Sprite, и др.). Для лучшего понимания, вместо этого рекомендуется использовать `@export_group` и `@export_subgroup`.

<a id="entry-0a0c1b48c0bcbb"></a>

### `@export_color_no_alpha() → void`

Экспорт свойства [Color](type-Color.md) без разрешения редактирования его прозрачности (`Color.a`)
См. также `PROPERTY_HINT_COLOR_NO_ALPHA`.


```
@export_color_no_alpha var dye_color: Color
@export_color_no_alpha var dye_colors: Array[Color]
```

<a id="entry-b1a0b054b3e4cf"></a>

### `@export_custom(hint: int, hint_string: String, usage: int = 6) → void`

Аргумент `hint` · Перечисление `PropertyHint`

Аргумент `usage` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Позволяет устанавливать пользовательскую подсказку, строку подсказки и флаги использования для экспортируемого свойства. Обратите внимание, что в GDScript нет проверки, он просто передает параметры в редактор.


```
@export_custom(PROPERTY_HINT_NODE, "suffix:m") var suffix: Vector3
```


**Примечание:** Независимо от значения `usage` флаг `PROPERTY_USAGE_SCRIPT_VARIABLE` всегда добавляется, как и в случае с любой, явно объявленной переменной скрипта.

<a id="entry-75d5ade5ac4800"></a>

### `@export_dir() → void`

Экспортируйте свойство [String](type-String.md), [Array](type-Array.md)[[String](type-String.md)] или [PackedStringArray](type-PackedStringArray.md) как путь к каталогу. Путь будет ограничен папкой проекта и ее подпапками. См. `@export_global_dir`, чтобы разрешить выбор из всей файловой системы.
См. также `PROPERTY_HINT_DIR`


```
@export_dir var sprite_folder_path: String
@export_dir var sprite_folder_paths: Array[String]
```

<a id="entry-c10a5d194e71ae"></a>

### `@export_enum(names: String) → void`

Модификаторы `vararg`

Экспортируйте свойство [int](type-int.md), [String](type-String.md), [Array](type-Array.md)[[int](type-int.md)], [Array](type-Array.md)[[String](type-String.md)], [PackedByteArray](type-PackedByteArray.md), [PackedInt32Array](type-PackedInt32Array.md), [PackedInt64Array](type-PackedInt64Array.md) или [PackedStringArray](type-PackedStringArray.md) как перечисленный список параметров (или массив параметров). Если свойство имеет тип [int](type-int.md), то индекс значения сохраняется в том же порядке, в котором указаны значения. Вы можете добавлять явные значения с помощью двоеточия. Если свойство имеет тип [String](type-String.md), то значение сохраняется.
См. также `PROPERTY_HINT_ENUM`.


```
@export_enum("Warrior", "Magician", "Thief") var character_class: int
@export_enum("Slow:30", "Average:60", "Very Fast:200") var character_speed: int
@export_enum("Rebecca", "Mary", "Leah") var character_name: String

@export_enum("Sword", "Spear", "Mace") var character_items: Array[int]
@export_enum("double_jump", "climb", "dash") var character_skills: Array[String]
```


Если вы хотите задать начальное значение, вы должны указать его явно:


```
@export_enum("Rebecca", "Mary", "Leah") var character_name: String = "Rebecca"
```


Если вы хотите использовать именованные перечисления GDScript, то вместо этого используйте `@export`:


```
enum CharacterName {REBECCA, MARY, LEAH}
@export var character_name: CharacterName

enum CharacterItem {SWORD, SPEAR, MACE}
@export var character_items: Array[CharacterItem]
```

<a id="entry-8e26e7ff629e40"></a>

### `@export_exp_easing(hints: String = "") → void`

Модификаторы `vararg`

Экспортирует свойство с плавающей точкой с помощью виджета редактора плавности. Дополнительные подсказки могут быть предоставлены, чтобы подкорректировать действия виджета. `"attenuation"` ("затухание") переворачивает ломаную, что делает её более интуитивной для редактирования свойств затухания. `"positive_only"` ("только_положительные") ограничивает диапазон значений до 0, тем самым оставляя только 0 и числа больше 0.
Также просмотрите `PROPERTY_HINT_EXP_EASING`.


```
@export_exp_easing var transition_speed
@export_exp_easing("attenuation") var fading_attenuation
@export_exp_easing("positive_only") var effect_power
@export_exp_easing var speeds: Array[float]
```

<a id="entry-b5f71585bbd67d"></a>

### `@export_file(filter: String = "") → void`

Модификаторы `vararg`

Экспортируйте свойство [String](type-String.md), [Array](type-Array.md)[[String](type-String.md)] или [PackedStringArray](type-PackedStringArray.md) как путь к файлу. Путь будет ограничен папкой проекта и её подпапками. См. `@export_global_file`, чтобы разрешить выбор из всей файловой системы.
Если указан `filter`, для выбора будут доступны только соответствующие файлы.
См. также `PROPERTY_HINT_FILE`.


```
@export_file var sound_effect_path: String
@export_file("*.txt") var notes_path: String
@export_file var level_paths: Array[String]
```


**Примечание:** Файл будет сохранён и будет указан как UID, если он доступен. Это гарантирует корректность ссылки даже при перемещении файла. Вы можете преобразовать её в путь, используя методы [ResourceUID](type-ResourceUID.md).

<a id="entry-76c4694bb2d71a"></a>

### `@export_file_path(filter: String = "") → void`

Модификаторы `vararg`

То же, что и `@export_file`, но файл будет сохранён как необработанный путь. Это означает, что он может стать недействительным при перемещении файла. Если вы экспортируете путь [Resource](type-Resource.md), рассмотрите возможность использования `@export_file`.

<a id="entry-3389f410f66aac"></a>

### `@export_flags(names: String) → void`

Модификаторы `vararg`

Экспортировать целочисленное свойство как поле битового флага. Это позволяет хранить несколько значений "checked" или `true` с одним свойством и удобно выбирать их из панели инспектора.
См. также `PROPERTY_HINT_FLAGS`.


```
@export_flags("Fire", "Water", "Earth", "Wind") var spell_elements = 0
```


Вы можете добавлять явные значения, используя двоеточие:


```
@export_flags("Self:4", "Allies:8", "Foes:16") var spell_targets = 0
```


Вы также можете объединить несколько флагов:


```
@export_flags("Self:4", "Allies:8", "Self and Allies:12", "Foes:16")
var spell_targets = 0
```


**Примечание:** Значение флага должно быть не менее `1` и не более `2 ** 32 - 1`.
**Примечание:** В отличие от `@export_enum`, предыдущее явное значение не учитывается. В следующем примере A равно 16, B равно 2, C равно 4.


```
@export_flags("A:16", "B", "C") var x
```


Вы также можете использовать аннотацию на [Array](type-Array.md)[[int](type-int.md)], [PackedByteArray](type-PackedByteArray.md), [PackedInt32Array](type-PackedInt32Array.md), и [PackedInt64Array](type-PackedInt64Array.md)


```
@export_flags("Fire", "Water", "Earth", "Wind") var phase_elements: Array[int]
```

<a id="entry-843da9bc59ce89"></a>

### `@export_flags_2d_navigation() → void`

Экспортирует свойство целого числа как поле битового флага для 2D слоев навигации. Виджет в вкладке инспектора будет использовать имена слоев, определённых в `ProjectSettings.layer_names/2d_navigation/layer_1`.
Также просмотрите `PROPERTY_HINT_LAYERS_2D_NAVIGATION`.


```
@export_flags_2d_navigation var navigation_layers: int
@export_flags_2d_navigation var navigation_layers_array: Array[int]
```

<a id="entry-f3023d0cbabbd2"></a>

### `@export_flags_2d_physics() → void`

Экспортирует свойство целого числа как поле битового флага для 2D физики слоев. Виджет в окне Инспектора будет использовать имена слоев, определённых в `ProjectSettings.layer_names/2d_physics/layer_1`.
Также просмотрите `PROPERTY_HINT_LAYERS_2D_PHYSICS`.


```
@export_flags_2d_physics var physics_layers: int
@export_flags_2d_physics var physics_layers_array: Array[int]
```

<a id="entry-790c1f452320fd"></a>

### `@export_flags_2d_render() → void`

Экспортирует свойство целого числа как поле битового флага для рендеринга 2D слоев. Виджет в окне Инспектора будет использовать имена слоев, указанных в `ProjectSettings.layer_names/2d_render/layer_1`.
Также просмотрите `PROPERTY_HINT_LAYERS_2D_RENDER`.


```
@export_flags_2d_render var render_layers: int
@export_flags_2d_render var render_layers_array: Array[int]
```

<a id="entry-e9d7fc5b19772d"></a>

### `@export_flags_3d_navigation() → void`

Экспортирует свойство целого числа как поле битового флага для 3D слоёв навигации. Виджет в Инспекторском доке будет использовать имена слоёв, указанных в `ProjectSettings.layer_names/3d_navigation/layer_1`.
Также просмотрите `PROPERTY_HINT_LAYERS_3D_NAVIGATION`.


```
@export_flags_3d_navigation var navigation_layers: int
@export_flags_3d_navigation var navigation_layers_array: Array[int]
```

<a id="entry-96326516adec96"></a>

### `@export_flags_3d_physics() → void`

Экспортирует свойство целого числа как поле битового флага для 3D физических слоев. Виджет в Инспекторском доке будет использовать имена слоёв, указанных в `ProjectSettings.layer_names/3d_physics/layer_1`.
Также посмотрите `PROPERTY_HINT_LAYERS_3D_PHYSICS`.


```
@export_flags_3d_physics var physics_layers: int
@export_flags_3d_physics var physics_layers_array: Array[int]
```

<a id="entry-d8aab00e3be271"></a>

### `@export_flags_3d_render() → void`

Экспортирует свойство целого числа как поле битового флага для рендеринга 3D слоев. Виджет в Инспекторском доке будет использовать имена слоёв, указанных в `ProjectSettings.layer_names/3d_render/layer_1`.
Также посмотрите `PROPERTY_HINT_LAYERS_3D_RENDER`.


```
@export_flags_3d_render var render_layers: int
@export_flags_3d_render var render_layers_array: Array[int]
```

<a id="entry-460553b3080fc7"></a>

### `@export_flags_avoidance() → void`

Экспортирует целочисленное свойство как поле битового флага для слоев избегания навигации. Виджет в Инспекторском доке будет использовать имена слоёв, объявленных в `ProjectSettings.layer_names/avoidance/layer_1`.
Также посмотрите `PROPERTY_HINT_LAYERS_AVOIDANCE`.


```
@export_flags_avoidance var avoidance_layers: int
@export_flags_avoidance var avoidance_layers_array: Array[int]
```

<a id="entry-628f96d763f28c"></a>

### `@export_global_dir() → void`

Экспортирует свойство [String](type-String.md), [Array](type-Array.md)[[String](type-String.md)] или [PackedStringArray](type-PackedStringArray.md) как абсолютный путь к каталогу. Путь может быть взят из всей файловой системы. Чтобы ограничиться папкой проекта и ее вложенными папками, смотрите `@export_dir`.
Также просмотрите `PROPERTY_HINT_GLOBAL_DIR`.


```
@export_global_dir var sprite_folder_path: String
@export_global_dir var sprite_folder_paths: Array[String]
```

<a id="entry-d1674c90165fb7"></a>

### `@export_global_file(filter: String = "") → void`

Модификаторы `vararg`

Экспортируйте свойство [String](type-String.md), [Array](type-Array.md)[[String](type-String.md)] или [PackedStringArray](type-PackedStringArray.md) как абсолютный путь к файлу. Путь может быть взят из всей файловой системы. Используйте `@export_file`, чтобы ограничить его до папок проекта или его подпапок.
Если указан `filter`, то для выборки будут доступны только совпадающие файлы.
Также просмотрите `PROPERTY_HINT_GLOBAL_FILE`.


```
@export_global_file var sound_effect_path: String
@export_global_file("*.txt") var notes_path: String
@export_global_file var multiple_paths: Array[String]
```

<a id="entry-252421f8e2ae34"></a>

### `@export_group(name: String, prefix: String = "") → void`

Определите новую группу для следующих экспортированных свойств. Это поможет упорядочить свойства в доке Инспектора. Группы могут быть добавлены с необязательным префиксом `prefix`, который заставит группу учитывать только те свойства, которые имеют этот префикс. Группировка прервется на первом свойстве, не имеющем префикса. Префикс также будет удален из имени свойства в доке Инспектора.
Если префикс `prefix` не указан, то каждое следующее свойство будет добавлено в группу. Группа заканчивается, когда определяется следующая группа или категория. Вы также можете принудительно завершить группу, используя эту аннотацию с пустыми строками в качестве параметров, `@export_group("", "")`.
Группы не могут быть вложенными, используйте `@export_subgroup` для добавления подгрупп внутри групп.
См. также `PROPERTY_USAGE_GROUP`.


```
@export_group("Racer Properties")
@export var nickname = "Nick"
@export var age = 26

@export_group("Car Properties", "car_")
@export var car_label = "Speedy"
@export var car_number = 3

@export_group("", "")
@export var ungrouped_number = 3
```

<a id="entry-246d0a3a41d6b4"></a>

### `@export_multiline(hint: String = "") → void`

Модификаторы `vararg`

Экспортируйте свойство типа [String](type-String.md), [Array](type-Array.md)[[String](type-String.md)], [PackedStringArray](type-PackedStringArray.md), [Dictionary](type-Dictionary.md) или [Array](type-Array.md)[[Dictionary](type-Dictionary.md)] с помощью большого виджета [TextEdit](type-TextEdit.md) вместо [LineEdit](type-LineEdit.md). Это добавляет поддержку многострочного содержимого и упрощает редактирование больших объемов текста, хранящихся в свойстве.
См. также `PROPERTY_HINT_MULTILINE_TEXT`.


```
@export_multiline var character_biography
@export_multiline var npc_dialogs: Array[String]
@export_multiline("monospace", "no_wrap") var favorite_ascii_art: String
```

<a id="entry-60c3304d6a07c4"></a>

### `@export_node_path(type: String = "") → void`

Модификаторы `vararg`

Экспортирует свойство [NodePath](type-NodePath.md) или [Array](type-Array.md)[[NodePath](type-NodePath.md)] с фильтром для разрешенных типов узлов.
См. также `PROPERTY_HINT_NODE_PATH_VALID_TYPES`.


```
@export_node_path("Button", "TouchScreenButton") var some_button
@export_node_path("Button", "TouchScreenButton") var many_buttons: Array[NodePath]
```


**Примечание:** Тип должен быть собственным классом или глобально зарегистрированным скриптом (с помощью ключевого слова `class_name`), который наследует [Node](type-Node.md).

<a id="entry-2521e16a7238fd"></a>

### `@export_placeholder(placeholder: String) → void`

Экспортируйте свойство [String](type-String.md), [Array](type-Array.md)[[String](type-String.md)] или [PackedStringArray](type-PackedStringArray.md) с текстом-заполнителем, отображаемым в виджете редактора, если значение отсутствует.
См. также `PROPERTY_HINT_PLACEHOLDER_TEXT`.


```
@export_placeholder("Name in lowercase") var character_id: String
@export_placeholder("Name in lowercase") var friend_ids: Array[String]
```

<a id="entry-5b0ecca9b89590"></a>

### `@export_range(min: float, max: float, step: float = 1.0, extra_hints: String = "") → void`

Модификаторы `vararg`

Экспортируйте свойство типа [int](type-int.md), [float](type-float.md), [Array](type-Array.md)[[int](type-int.md)], [Array](type-Array.md)[[float](type-float.md)], [PackedByteArray](type-PackedByteArray.md), [PackedInt32Array](type-PackedInt32Array.md), [PackedInt64Array](type-PackedInt64Array.md), [PackedFloat32Array](type-PackedFloat32Array.md) или [PackedFloat64Array](type-PackedFloat64Array.md) в качестве значения диапазона. Диапазон должен быть определен параметрами `min` и `max`, а также необязательным параметром `step` и различными дополнительными подсказками. Параметр `step` по умолчанию равен `1` для целочисленных свойств. Для чисел с плавающей запятой это значение зависит от вашей настройки `EditorSettings.interface/inspector/default_float_step`.
Если указаны подсказки `"or_greater"` и `"or_less"`, виджет редактора не будет ограничивать значение границами диапазона. Подсказка `"exp"` заставит редактируемые значения в диапазоне изменяться экспоненциально. Подсказка `"prefer_slider"` заставит целочисленные значения использовать ползунок вместо стрелок для редактирования, а `"hide_control"` скроет элемент, управляющий значением виджета редактора.
Подсказки также позволяют указывать единицы измерения редактируемого значения. Используя `"radians_as_degrees"`, вы можете указать, что фактическое значение указано в радианах, но должно отображаться в градусах в панели инспектора (значения диапазона также указаны в градусах). `"degrees"` позволяет добавить знак градуса в качестве суффикса единиц измерения (значение остается неизменным). Наконец, можно указать пользовательский суффикс с помощью `"suffix:unit"`, где "unit" может быть любой строкой.
См. также `PROPERTY_HINT_RANGE`.


```
@export_range(0, 20) var number
@export_range(-10, 20) var number
@export_range(-10, 20, 0.2) var number: float
@export_range(0, 20) var numbers: Array[float]

@export_range(0, 100, 1, "or_greater") var power_percent
@export_range(0, 100, 1, "or_greater", "or_less") var health_delta

@export_range(-180, 180, 0.001, "radians_as_degrees") var angle_radians
@export_range(0, 360, 1, "degrees") var angle_degrees
@export_range(-8, 8, 2, "suffix:px") var target_offset
```

<a id="entry-068495f61da6ea"></a>

### `@export_storage() → void`

Экспорт свойства с `PROPERTY_USAGE_STORAGE` флажком. Свойство не отображается в редакторе, но оно сериализуется и сохраняется в сцене или файле ресурсов. Это может быть полезно для `@tool` скриптов. Так же значение свойства копируется, когда `Resource.duplicate` или `Node.duplicate` вызывается, в отличии от не экспортируемых переменных


```
var a # Не хранится в файле, не отображается в редакторе .
@export_storage var b # Хранится в файле, не отображается в редакторе.
@export var c: int # Хранится в файле, отображается в редакторе.
```

<a id="entry-3f441fc401d642"></a>

### `@export_subgroup(name: String, prefix: String = "") → void`

Определите новую подгруппу для следующих экспортируемых свойств. Это помогает организовать свойства в доке инспектора. Подгруппы работают точно так же, как группы, за исключением того, что для них нужна родительская группа. См. `@export_group`.
См. также `PROPERTY_USAGE_SUBGROUP`.


```
@export_group("Racer Properties")
@export var nickname = "Nick"
@export var age = 26

@export_subgroup("Car Properties", "car_")
@export var car_label = "Speedy"
@export var car_number = 3
```


**Примечание:** Подгруппы не могут быть вложенными, но вы можете использовать разделитель слеш (`/`) для достижения желаемого эффекта:


```
@export_group("Car Properties")
@export_subgroup("Wheels", "wheel_")
@export_subgroup("Wheels/Front", "front_wheel_")
@export var front_wheel_strength = 10
@export var front_wheel_mobility = 5
@export_subgroup("Wheels/Rear", "rear_wheel_")
@export var rear_wheel_strength = 8
@export var rear_wheel_mobility = 3
@export_subgroup("Wheels", "wheel_")
@export var wheel_material: PhysicsMaterial
```

<a id="entry-4d92715b1dd178"></a>

### `@export_tool_button(text: String, icon: String = "") → void`

Экспортируйте свойство [Callable](type-Callable.md) как нажимаемую кнопку с меткой `text`. При нажатии кнопки вызывается вызываемое свойство.
Если указан `icon`, он используется для получения значка для кнопки через `Control.get_theme_icon` из типа темы `"EditorIcons"`. Если `icon` опущен, вместо него используется значок по умолчанию `"Callable"`.
Рассмотрите возможность использования [EditorUndoRedoManager](type-EditorUndoRedoManager.md), чтобы обеспечить безопасную отмену действия.
Смотрите также `PROPERTY_HINT_TOOL_BUTTON`.


```
@tool
extends Sprite2D

@export_tool_button("Hello") var hello_action = hello
@export_tool_button("Randomize the color!", "ColorRect")
var randomize_color_action = randomize_color

func hello():
	print("Hello world!")

func randomize_color():
	var undo_redo = EditorInterface.get_editor_undo_redo()
	undo_redo.create_action("Randomized Sprite2D Color")
	undo_redo.add_do_property(self, &"self_modulate", Color(randf(), randf(), randf()))
	undo_redo.add_undo_property(self, &"self_modulate", self_modulate)
	undo_redo.commit_action()
```


**Примечание:** Свойство экспортируется без флага `PROPERTY_USAGE_STORAGE`, поскольку [Callable](type-Callable.md) не может быть правильно сериализован и сохранен в файле.
**Примечание:** В экспортированном проекте нет ни [EditorInterface](type-EditorInterface.md), ни [EditorUndoRedoManager](type-EditorUndoRedoManager.md), что может привести к поломке некоторых скриптов. Чтобы предотвратить это, можно использовать `Engine.get_singleton` и опустить статический тип из объявления переменной:


```
var undo_redo = Engine.get_singleton(&"EditorInterface").get_editor_undo_redo()
```


**Примечание:** Избегайте хранения вызываемых лямбда-функций в переменных-членах классов на основе [RefCounted](type-RefCounted.md) (например, ресурсов), так как это может привести к утечкам памяти. Используйте только вызываемые методы и, по желанию, `Callable.bind` или `Callable.unbind`.

<a id="entry-6d085d7773adbe"></a>

### `@icon(icon_path: String) → void`

Добавить пользовательский значок в текущий скрипт. Значок, указанный в `icon_path`, отображается в доке сцены для каждого узла этого класса, а также в различных диалоговых окнах редактора.


```
@icon("res://path/to/class/icon.svg")
```


**Примечание:** Только скрипт может иметь свой значок. Внутренние классы не поддерживаются.
**Примечание:** Поскольку аннотации описывают свой предмет, аннотация `@icon` должна быть размещена перед определением класса и наследованием.
**Примечание:** В отличие от большинства других аннотаций, аргумент аннотации `@icon` должен быть строковым литералом (константные выражения не поддерживаются).

<a id="entry-42da327708e758"></a>

### `@onready() → void`

Отметьте следующее свойство как назначенное, когда [Node](type-Node.md) готов. Значения для этих свойств не назначаются немедленно при инициализации узла (`Object._init`), а вместо этого вычисляются и сохраняются непосредственно перед `Node._ready`.


```
@onready var character_name: Label = $Label
```

<a id="entry-ae932b476509a0"></a>

### `@rpc(mode: String = "authority", sync: String = "call_remote", transfer_mode: String = "reliable", transfer_channel: int = 0) → void`

Отметьте следующий метод для удаленных процедурных вызовов. См. [Высокоуровневый многопользовательский режим](../manual/tutorials/networking/high_level_multiplayer.html).
Если `mode` установлено как `"any_peer"`, это разрешает любому узлу вызывать эту функцию RPC. В противном случае, вызывать ее может только уполномоченный узел, и `mode` следует оставить как `"authority"`. При настройке функций как RPC с помощью `Node.rpc_config` каждый из этих режимов соответствует режимам RPC `MultiplayerAPI.RPC_MODE_AUTHORITY` и `MultiplayerAPI.RPC_MODE_ANY_PEER`. См. `MultiplayerAPI.RPCMode`. Если узел, не являющийся уполномоченным узлом, попытается вызвать функцию, разрешенную только уполномоченному узлу, функция не будет выполнена. Если ошибка обнаруживается локально (когда конфигурация RPC согласована между локальным и удаленным узлом), сообщение об ошибке будет отображено на узле-отправителе. В противном случае, удаленный узел обнаружит ошибку и выведет сообщение об ошибке на свой узел.
Если `sync` установлено как `"call_remote"`, функция будет выполняться только на удаленном узле, но не локально. Чтобы запустить эту функцию локально, установите `sync` в `"call_local"`. При настройке функций как RPC с помощью `Node.rpc_config` это эквивалентно установке `call_local` в `true`.
Принимаемые значения `transfer_mode`: `"unreliable"`, `"unreliable_ordered"` или `"reliable"`. Этот параметр задает режим передачи данных для базового объекта [MultiplayerPeer](type-MultiplayerPeer.md). См. `MultiplayerPeer.transfer_mode`.
Параметр `transfer_channel` определяет канал базового объекта [MultiplayerPeer](type-MultiplayerPeer.md). См. `MultiplayerPeer.transfer_channel`.
Порядок параметров `mode`, `sync` и `transfer_mode` не имеет значения, но значения, относящиеся к одному и тому же аргументу, не должны использоваться более одного раза. Параметр `transfer_channel` всегда должен быть 4-м аргументом (необходимо указать 3 предшествующих аргумента).


```
@rpc
func fn(): pass

@rpc("any_peer", "unreliable_ordered")
func fn_update_pos(): pass

@rpc("authority", "call_remote", "reliable", 0) # Эквивалентно @rpc
func fn_default(): pass
```


**Примечание:** Методы, аннотированные `@rpc`, не могут принимать объекты, которые определяют обязательные параметры в `Object._init`. Дополнительные сведения см. в `Object._init`.

<a id="entry-98039c4f34d30e"></a>

### `@static_unload() → void`

Делает так, чтобы скрипт со статическими переменными не сохранялся после потери всех ссылок. При повторной загрузке скрипта статическим переменным будут установлены значения по умолчанию.
**Примечание: ** Поскольку аннотации описывают собственный предмет, аннотация `@static_unload` должна быть помещена перед объявлением класса и наследованием.
**Предупреждение:** В настоящее время, из-за ошибки скрипты никогда не освобождаются, даже если используется аннотация `@static_unload`.

<a id="entry-3a776e20780fde"></a>

### `@tool() → void`

Отметьте текущий скрипт как скрипт-инструмент, позволяя редактору загружать и выполнять его. См. [Запуск кода в редакторе](../manual/tutorials/plugins/running_code_in_the_editor.html)


```
@tool
extends Node
```


**Примечание:** Поскольку аннотации описывают свой предмет, аннотация `@tool` должна быть помещена перед определением и наследованием класса.

<a id="entry-3c8df98663c02a"></a>

### `@warning_ignore(warning: String) → void`

Модификаторы `vararg`

Отметьте следующее утверждение, чтобы игнорировать указанное `warning`. См. [Система предупреждений GDScript](../manual/tutorials/scripting/gdscript/warning_system.html).


```
func test():
	print("hello")
	return
	@warning_ignore("unreachable_code")
	print("unreachable")
```


См. также `@warning_ignore_start` и `@warning_ignore_restore`.

<a id="entry-a57de4f9b708a5"></a>

### `@warning_ignore_restore(warning: String) → void`

Модификаторы `vararg`

Прекращает игнорировать перечисленные типы предупреждений после `@warning_ignore_start`. Игнорирование указанных типов предупреждений будет сброшено до настроек проекта. Эту аннотацию можно опустить, чтобы игнорировать типы предупреждений до конца файла.
**Примечание:** В отличие от большинства других аннотаций, аргументы аннотации `@warning_ignore_restore` должны быть строковыми литералами (константные выражения не поддерживаются).

<a id="entry-bfbe6d7f033573"></a>

### `@warning_ignore_start(warning: String) → void`

Модификаторы `vararg`

Начинает игнорировать перечисленные типы предупреждений до конца файла или аннотации `@warning_ignore_restore` с указанным типом предупреждения.


```
func test():
	var a = 1 # Warning (if enabled in the Project Settings).
	@warning_ignore_start("unused_variable")
	var b = 2 # No warning.
	var c = 3 # No warning.
	@warning_ignore_restore("unused_variable")
	var d = 4 # Warning (if enabled in the Project Settings).
```


**Примечание:** Чтобы подавить одно предупреждение, используйте вместо этого `@warning_ignore`.
**Примечание:** В отличие от большинства других аннотаций, аргументы аннотации `@warning_ignore_start` должны быть строковыми литералами (константные выражения не поддерживаются).

## Константы и перечисления

<a id="entry-00781a75d18452"></a>

### `PI`

Значение `3.14159265358979`

Константа, которая показывает, сколько раз диаметр окружности укладывается вокруг её периметра. Это эквивалентно `TAU / 2`, или повороту на 180 градусов.

<a id="entry-0d73916ec64454"></a>

### `TAU`

Значение `6.28318530717959`

Константа окружности, длина окружности круга в радианах. Это эквивалентно числу `PI * 2`, или повороту в 360 градусов.

<a id="entry-1a104678ae0ffb"></a>

### `INF`

Значение `inf`

Положительная бесконечность с плавающей точкой. Это результат деления с плавающей точкой, когда делитель равен `0.0`. Для отрицательной бесконечности, используйте `-INF`. Деление на `-0.0` приведет к отрицательной бесконечности, если числитель положительный, поэтому деление на `0.0` не то же самое, что деление на `-0.0` (несмотря на то, что `0.0 == -0.0` возвращает `true`).
**Внимание:** Числовая бесконечность является понятием только для чисел с плавающей точкой и не имеет эквивалента для целых чисел. Деление целого числа на `0` не приведет к `INF` и вместо этого приведет к ошибке времени выполнения.

<a id="entry-95bd2d0588fc58"></a>

### `NAN`

Значение `nan`

"Не число" (или NaN), недопустимое значение с плавающей точкой. Его возвращают некоторые некорректные операции, такие как деление числа с плавающей точкой `0.0` на `0.0`.
`NAN` обладает особыми свойствами, включая то, что `!=` всегда возвращает `true`, пока другие операторы сравнения всегда возвращают `false`. Это справедливо даже при сравнении самой константы с собой (`NAN == NAN` возвращает `false` и `NAN != NAN` возвращает `true`). Из-за этой особенности необходимо использовать `@GlobalScope.is_nan`, чтобы проверить, что число равно `NAN`.
**Внимание:** "Не число" (или NaN) является понятием только для чисел с плавающей точкой и не имеет эквивалента для целых чисел. Деление целого числа `0` на `0` не приведет к `NAN` и вместо этого приведет к ошибке времени выполнения.
