# StringName

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StringName.xml)

Встроенный тип для уникальных строк.

[StringName](type-StringName.md) — это неизменяемые строки, предназначенные для универсального представления уникальных имен (также называемого «интернированием строк»). Два [StringName](type-StringName.md) с одинаковым значением являются одним и тем же объектом. Их сравнение выполняется чрезвычайно быстро по сравнению с обычными [String](type-String.md).
Обычно вы передаете [String](type-String.md) методам, ожидающим [StringName](type-StringName.md), и он будет автоматически преобразован (часто во время компиляции), но в редких случаях вы можете заранее создать [StringName](type-StringName.md) с помощью конструктора [StringName](type-StringName.md) или, в GDScript, литерального синтаксиса `&"example"`. Ручное создание [StringName](type-StringName.md) позволяет вам контролировать, когда происходит преобразование из [String](type-String.md), или использовать литерал и полностью предотвратить преобразования.
См. также [NodePath](type-NodePath.md), который является похожей концепцией, специально разработанной для хранения предварительно проанализированных путей дерева сцены.
Все методы [String](type-String.md) также доступны в этом классе. Они преобразуют [StringName](type-StringName.md) в строку, а также возвращают строку. Это крайне неэффективно и должно использоваться только в том случае, если строка желательна.
**Примечание:** В C# для использования методов, перечисленных на этой странице, требуется явное преобразование в `System.String`. Используйте метод `ToString()`, чтобы преобразовать [StringName](type-StringName.md) в строку, а затем используйте эквивалентные методы в `System.String` или `StringExtensions`.
**Примечание:** В логическом контексте [StringName](type-StringName.md) будет оцениваться как `false`, если он пуст (`StringName("")`). В противном случае [StringName](type-StringName.md) всегда будет оцениваться как `true`.

## Методы

<a id="entry-2f14199108acd3"></a>

### `begins_with(text: String) → bool`

Модификаторы `const`

Возвращает `true`, если строка начинается с указанного `text`. См. также `ends_with`.

<a id="entry-9a83479e1df069"></a>

### `bigrams() → PackedStringArray`

Модификаторы `const`

Возвращает массив, содержащий биграммы (пары последовательных символов) данной строки.


```
print("Get up!".bigrams()) # Prints ["Ge", "et", "t ", " u", "up", "p!"]
```

<a id="entry-1ecf7d047fdd58"></a>

### `bin_to_int() → int`

Модификаторы `const`

Преобразует строку, представляющую двоичное число, в [int](type-int.md). Строка может иметь необязательный префикс `"0b"` и дополнительный префикс `-` для отрицательных чисел.



```gdscript
print("101".bin_to_int())   # Выводит 5
print("0b101".bin_to_int()) # Выводит 5
print("-0b10".bin_to_int()) # Выводит -2
```




```csharp
GD.Print("101".BinToInt());   // Выводит 5
GD.Print("0b101".BinToInt()); // Выводит 5
GD.Print("-0b10".BinToInt()); // Выводит -2
```

<a id="entry-a31a1bce7d329b"></a>

### `c_escape() → String`

Модификаторы `const`

Возвращает копию строки со специальными символами, экранированными с использованием стандарта языка C.

<a id="entry-5228ecdc486c29"></a>

### `c_unescape() → String`

Модификаторы `const`

Возвращает копию строки с экранированными символами, замененными их значениями. Поддерживаемые экранированные последовательности: `\'`, `\"`, `\\`, `\a`, `\b`, `\f`, `\n`, `\r`, `\t`, `\v`.
**Примечание:** В отличие от парсера GDScript, этот метод не поддерживает экранированную последовательность `\uXXXX`.

<a id="entry-b17c33b8918001"></a>

### `capitalize() → String`

Модификаторы `const`

Изменяет внешний вид строки: заменяет подчеркивания (`_`) пробелами, добавляет пробелы перед заглавными буквами в середине слова, преобразует все буквы в строчные, затем преобразует первую букву и каждую букву после пробела в заглавные.



```gdscript
"move_local_x".capitalize()   # Возвращает "Move Local X"
"sceneFile_path".capitalize() # Возвращает "Scene File Path"
"2D, FPS, PNG".capitalize()   # Возвращает "2d, Fps, Png"
```




```csharp
"move_local_x".Capitalize();   // Возвращает "Move Local X"
"sceneFile_path".Capitalize(); // Возвращает "Scene File Path"
"2D, FPS, PNG".Capitalize();   // Возвращает "2d, Fps, Png"
```

<a id="entry-d7c8f2e15e4662"></a>

### `casecmp_to(to: String) → int`

Модификаторы `const`

Выполняет сравнение с другой строкой с учетом регистра. Возвращает `-1` если меньше, `1` если больше, или `0` если равно. «Меньше» и «больше» определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку.
При разной длине строк возвращает `1` если эта строка длиннее строки `to`, или `-1` если короче. Обратите внимание, что длина пустых строк *всегда * ровна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `nocasecmp_to`, `filecasecmp_to` и `naturalcasecmp_to`.

<a id="entry-220bb9a039b510"></a>

### `contains(what: String) → bool`

Модификаторы `const`

Возвращает `true`, если строка содержит `what`. В GDScript это соответствует оператору `in`.



```gdscript
print("Node".contains("de")) # Выводит true
print("team".contains("I"))  # Выводит false
print("I" in "team")         # Выводит false
```




```csharp
GD.Print("Node".Contains("de")); // Выводит True
GD.Print("team".Contains("I"));  // Выводит False
```



Если вам нужно узнать, где в строке находится `what`, используйте `find`. См. также `containsn`.

<a id="entry-48d5638f44d9dc"></a>

### `containsn(what: String) → bool`

Модификаторы `const`

Возвращает `true`, если строка содержит `what`, **игнорируя регистр**.
Если вам нужно узнать, где находится `what` в строке, используйте `findn`. См. также `contains`.

<a id="entry-f30f9af4b4b0d1"></a>

### `count(what: String, from: int = 0, to: int = 0) → int`

Модификаторы `const`

Возвращает количество вхождений подстроки `what` между позициями `from` и `to`. Если `to` равен 0, поиск продолжается до конца строки.

<a id="entry-0dc253564967a2"></a>

### `countn(what: String, from: int = 0, to: int = 0) → int`

Модификаторы `const`

Возвращает количество вхождений подстроки `what` между позициями `from` и `to`, **без учета регистра**. Если `to` равен 0, поиск продолжается до конца строки.

<a id="entry-4db266e9521dc3"></a>

### `dedent() → String`

Модификаторы `const`

Возвращает копию строки с удаленным отступом (начальные табуляции и пробелы). См. также `indent` для добавления отступа.

<a id="entry-f2f6a913f709b7"></a>

### `ends_with(text: String) → bool`

Модификаторы `const`

Возвращает `true`, если строка заканчивается указанным `text`. См. также `begins_with`.

<a id="entry-42b79a2bc354a9"></a>

### `erase(position: int, chars: int = 1) → String`

Модификаторы `const`

Возвращает строку с стертыми `chars` символами, начиная с `position`. Если `chars` превышает длину строки, заданную `position`, из возвращаемой строки будет стерто меньше символов. Возвращает пустую строку, если `position` или `chars` отрицательны. Возвращает исходную строку без изменений, если `chars` равен `0`.

<a id="entry-0d3aa6cf92f087"></a>

### `filecasecmp_to(to: String) → int`

Модификаторы `const`

Как `naturalcasecmp_to`, но отдает приоритет строкам, начинающимся с точек (`.`) и подчеркиваний (`_`) перед любым другим символом. Полезно при сортировке папок или имен файлов.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `filenocasecmp_to`, `naturalcasecmp_to` и `casecmp_to`.

<a id="entry-bc601b269f742c"></a>

### `filenocasecmp_to(to: String) → int`

Модификаторы `const`

Как `naturalnocasecmp_to`, но отдает приоритет строкам, начинающимся с точек (`.`) и подчеркиваний (`_`) перед любым другим символом. Полезно при сортировке папок или имен файлов.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `filecasecmp_to`, `naturalnocasecmp_to` и `nocasecmp_to`.

<a id="entry-45c623e2732c1e"></a>

### `find(what: String, from: int = 0) → int`

Модификаторы `const`

Возвращает индекс **первого** вхождения `what` в этой строке или `-1`, если таких вхождений нет. Начало поиска можно указать с помощью `from`, поиск продолжается до конца строки.



```gdscript
print("Team".find("I")) # Выводит -1

print("Potato".find("t"))    # Выводит 2
print("Potato".find("t", 3)) # Выводит 4
print("Potato".find("t", 5)) # Выводит -1
```




```csharp
GD.Print("Team".Find("I")); // Выводит -1

GD.Print("Potato".Find("t"));    // Выводит 2
GD.Print("Potato".Find("t", 3)); // Выводит 4
GD.Print("Potato".Find("t", 5)); // Выводит -1
```



**Примечание:** Если вам нужно просто узнать, содержит ли строка `what`, используйте `contains`. В GDScript вы также можете использовать оператор `in`.
**Примечание:** Отрицательное значение `from` преобразуется в начальный индекс путем отсчета назад от последнего возможного индекса с достаточным пространством для нахождения `what`.

<a id="entry-8cf6d10165764b"></a>

### `findn(what: String, from: int = 0) → int`

Модификаторы `const`

Возвращает индекс **первого** **регистронезависимого** вхождения `what` в этой строке или `-1`, если их нет. Начальный индекс поиска можно указать с помощью `from`, продолжая до конца строки.

<a id="entry-eb252988ff80df"></a>

### `format(values: Variant, placeholder: String = "{_}") → String`

Модификаторы `const`

Форматирует строку, заменяя все вхождения `placeholder` элементами `values`.
`values` может быть [Dictionary](type-Dictionary.md), [Array](type-Array.md) или [Object](type-Object.md). Любые подчеркивания в `placeholder` будут заранее заменены соответствующими ключами. Элементы массива используют свои индексы в качестве ключей.


```
# Выводит "Waiting for Godot is a play by Samuel Beckett, and Godot Engine is named after it."
var use_array_values = "Waiting for {0} is a play by {1}, and {0} Engine is named after it."
print(use_array_values.format(["Godot", "Samuel Beckett"]))

# Выводит "User 42 is Godot."
print("User {id} is {name}.".format({"id": 42, "name": "Godot"}))
```


Некоторая дополнительная обработка выполняется, когда `values` является [Array](type-Array.md). Если `placeholder` не содержит подчеркивания, элементы массива `values` будут использоваться для замены одного вхождения placeholder по порядку; Если элемент `values` является другим массивом из 2 элементов, он будет интерпретироваться как пара ключ-значение.


```
# Выводит "User 42 is Godot."
print("User {} is {}.".format([42, "Godot"], "{}"))
print("User {id} is {name}.".format([["id", 42], ["name", "Godot"]]))
```


При передаче [Object](type-Object.md) в качестве ключей используются имена свойств из `Object.get_property_list`.


```
# Выводит "Visible true, position (0, 0)"
var node = Node2D.new()
print("Visible {visible}, position {position}".format(node))
```


См. также [Строка формата GDScript](../manual/tutorials/scripting/gdscript/gdscript_format_string.html) учебник.
**Примечание:** Каждая замена выполняется последовательно для каждого элемента `values`, **не** всех сразу. Это означает, что если какой-либо элемент вставлен и содержит другой placeholder, он может быть изменен следующей заменой. Хотя это может быть очень полезно, часто это приводит к неожиданным результатам. Если это не обязательно, убедитесь, что элементы `values` не содержат placeholder.


```
print("{0} {1}".format(["{1}", "x"]))           # Выводит "x x"
print("{0} {1}".format(["x", "{0}"]))           # Выводит "x {0}"
print("{a} {b}".format({"a": "{b}", "b": "c"})) # Выводит "c c"
print("{a} {b}".format({"b": "c", "a": "{b}"})) # Выводит "{b} c"
```


**Примечание:** В C# рекомендуется вместо этого [интерполировать строки с помощью «$»](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/tokens/interpolated).

<a id="entry-a05bd695ba522b"></a>

### `get_base_dir() → String`

Модификаторы `const`

Если строка является допустимым путем к файлу, возвращает имя базового каталога.


```
var dir_path = "/path/to/file.txt".get_base_dir() # dir_path равен "/path/to"
```

<a id="entry-53ce0ea5e2eb33"></a>

### `get_basename() → String`

Модификаторы `const`

Если строка является допустимым путем к файлу, возвращает полный путь к файлу без расширения.


```
var base = "/path/to/file.txt".get_basename() # base равен "/path/to/file"
```

<a id="entry-02c9a89d12c85e"></a>

### `get_extension() → String`

Модификаторы `const`

Если строка является допустимым именем файла или путем, возвращает расширение файла без начальной точки (`.`). В противном случае возвращает пустую строку.


```
var a = "/path/to/file.txt".get_extension() # a равен "txt"
var b = "cool.txt".get_extension()          # b равен "txt"
var c = "cool.font.tres".get_extension()    # c равен "tres"
var d = ".pack1".get_extension()            # d равен "pack1"

var e = "file.txt.".get_extension()  # e равен ""
var f = "file.txt..".get_extension() # f равен ""
var g = "txt".get_extension()        # g равен ""
var h = "".get_extension()           # h равен ""
```

<a id="entry-a8701fca728578"></a>

### `get_file() → String`

Модификаторы `const`

Если строка является допустимым путем к файлу, возвращает имя файла, включая расширение.


```
var file = "/path/to/icon.png".get_file() # file равен "icon.png"
```

<a id="entry-a33cb792952d0c"></a>

### `get_slice(delimiter: String, slice: int) → String`

Модификаторы `const`

Разделяет строку с помощью `delimiter` и возвращает подстроку с индексом `slice`. Возвращает исходную строку, если `delimiter` не встречается в строке. Возвращает пустую строку, если `slice` не существует.
Это быстрее, чем `split`, если вам нужна только одна подстрока.


```
print("i/am/example/hi".get_slice("/", 2)) # Выводит "example"
```

<a id="entry-95f7425c41e35d"></a>

### `get_slice_count(delimiter: String) → int`

Модификаторы `const`

Возвращает общее количество фрагментов при разделении строки с заданным `delimiter` (см. `split`).

<a id="entry-84cc42d858baa7"></a>

### `get_slicec(delimiter: int, slice: int) → String`

Модификаторы `const`

Разделяет строку, используя символ Unicode с кодом `delimiter` и возвращает подстроку с индексом `slice`. Возвращает пустую строку, если `slice` не существует.
Это быстрее, чем `split`, если вам нужна только одна подстрока.

<a id="entry-f153d0206a7651"></a>

### `hash() → int`

[string_name.h, строка 117](../source/core/5764a27747186d.html#f19)

Модификаторы `const`

Возвращает 32-битное хэш-значение, представляющее содержимое строки.
**Примечание:** Строки с одинаковыми хэш-значениями *не* гарантированно будут одинаковыми из-за коллизий хэшей. Напротив, строки с разными хэш-значениями гарантированно будут разными.

<a id="entry-4a73492b8cda53"></a>

### `hex_decode() → PackedByteArray`

Модификаторы `const`

Декодирует шестнадцатеричную строку как [PackedByteArray](type-PackedByteArray.md).



```gdscript
var text = "hello world"
var encoded = text.to_utf8_buffer().hex_encode() # выводит "68656c6c6f20776f726c64"
print(encoded.hex_decode().get_string_from_utf8())
```




```csharp
var text = "hello world";
var encoded = text.ToUtf8Buffer().HexEncode(); // выводит "68656c6c6f20776f726c64"
GD.Print(encoded.HexDecode().GetStringFromUtf8());
```

<a id="entry-3275e62e4d829a"></a>

### `hex_to_int() → int`

Модификаторы `const`

Преобразует строку, представляющую шестнадцатеричное число, в [int](type-int.md). Строка может иметь необязательный префикс `"0x"` и дополнительный префикс `-` для отрицательных чисел.



```gdscript
print("0xff".hex_to_int()) # Выводит 255
print("ab".hex_to_int())   # Выводит 171
```




```csharp
GD.Print("0xff".HexToInt()); // Выводит 255
GD.Print("ab".HexToInt());   // Выводит 171
```

<a id="entry-0ac3b5f07bc5a6"></a>

### `indent(prefix: String) → String`

Модификаторы `const`

Делает отступ каждой строки с заданным `prefix`. Пустые строки не имеют отступа. См. также `dedent` для удаления отступа.
Например, отступ строки можно сделать двумя табуляциями с помощью `"\t\t"` или четырьмя пробелами с помощью `" "`.

<a id="entry-04a1a74679703e"></a>

### `insert(position: int, what: String) → String`

Модификаторы `const`

Вставляет `what` в указанную `position` в строке.

<a id="entry-4e6b9c51fc97e4"></a>

### `is_absolute_path() → bool`

Модификаторы `const`

Возвращает `true`, если строка является путем к файлу или каталогу, и его начальная точка явно определена. Этот метод противоположен `is_relative_path`.
Это включает все пути, начинающиеся с `"res://"`, `"user://"`, `"C:\"`, `"/"` и т. д.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[string_name.h, строка 89](../source/core/5764a27747186d.html#f5)

Модификаторы `const`

Возвращает `true`, если длина строки равна `0` (`""`), то есть пуста. См. также `length`.

<a id="entry-5e0fec3ad2972f"></a>

### `is_relative_path() → bool`

Модификаторы `const`

Возвращает `true`, если строка является путем, и ее начальная точка зависит от контекста. Путь может начинаться с текущего каталога или текущего [Node](type-Node.md) (если строка получена из [NodePath](type-NodePath.md)), и иногда может иметь префикс `"./"`. Этот метод противоположен `is_absolute_path`.

<a id="entry-ac8094039a6b74"></a>

### `is_subsequence_of(text: String) → bool`

Модификаторы `const`

Возвращает `true`, если все символы этой строки можно найти в `text` в их исходном порядке. Это не то же самое, что `contains`.


```
var text = "Wow, incredible!"

print("inedible".is_subsequence_of(text)) # Выводит true
print("Word!".is_subsequence_of(text))    # Выводит  true
print("Window".is_subsequence_of(text))   # Выводит false
print("".is_subsequence_of(text))         # Выводит true
```

<a id="entry-eede8dae735d2f"></a>

### `is_subsequence_ofn(text: String) → bool`

Модификаторы `const`

Возвращает `true`, если все символы этой строки можно найти в `text` в их исходном порядке, **игнорируя регистр**. Это не то же самое, что и `containsn`.

<a id="entry-ad383e639acf5e"></a>

### `is_valid_ascii_identifier() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым идентификатором ASCII. Допустимый идентификатор ASCII может содержать только буквы, цифры и подчеркивания (`_`), а первый символ не может быть цифрой.


```
print("node_2d".is_valid_ascii_identifier())    # Выводит true
print("TYPE_FLOAT".is_valid_ascii_identifier()) # Выводит true
print("1st_method".is_valid_ascii_identifier()) # Выводит false
print("MyMethod#2".is_valid_ascii_identifier()) # Выводит false
```


См. также `is_valid_unicode_identifier`.

<a id="entry-954f1b68296d4c"></a>

### `is_valid_filename() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым именем файла. Допустимое имя файла не может быть пустым, начинаться или заканчиваться пробелами или содержать недопустимые символы (`:` `/` `\` `?` `*` `"` `|` `%` `<` `>`).

<a id="entry-10ce442cb9a028"></a>

### `is_valid_float() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка представляет допустимое число с плавающей точкой. Допустимое число с плавающей точкой может содержать только цифры, одну десятичную точку (`.`) и букву экспоненты (`e`). Оно также может иметь префикс в виде положительного (`+`) или отрицательного (`-`) знака. Любое допустимое целое число также является допустимым числом с плавающей точкой (см. `is_valid_int`). См. также `to_float`.


```
print("1.7".is_valid_float())   # Выводит true
print("24".is_valid_float())    # Выводит true
print("7e3".is_valid_float())   # Выводит true
print("Hello".is_valid_float()) # Выводит false
```

<a id="entry-09e255b5edcaed"></a>

### `is_valid_hex_number(with_prefix: bool = false) → bool`

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым шестнадцатеричным числом. Допустимое шестнадцатеричное число содержит только цифры или буквы от `A` до `F` (как заглавные, так и строчные) и может иметь префикс в виде положительного (`+`) или отрицательного (`-`) знака.
Если `with_prefix` равен `true`, шестнадцатеричное число должно иметь префикс `"0x"`, чтобы считаться допустимым.


```
print("A08E".is_valid_hex_number())    # Выводит true
print("-AbCdEf".is_valid_hex_number()) # Выводит true
print("2.5".is_valid_hex_number())     # Выводит false

print("0xDEADC0DE".is_valid_hex_number(true)) # Выводит true
```

<a id="entry-af28f20077417d"></a>

### `is_valid_html_color() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым цветом в шестнадцатеричной нотации HTML. Строка должна быть шестнадцатеричным значением (см. `is_valid_hex_number`) из 3, 4, 6 или 8 цифр и может иметь префикс в виде знака решетки (`#`). Другие нотации HTML для цветов, такие как имена или `hsl()`, не считаются допустимыми. См. также `Color.html`.

<a id="entry-e65163e07364d9"></a>

### `is_valid_identifier() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым идентификатором. Допустимый идентификатор может содержать только буквы, цифры и подчеркивания (`_`), а первый символ не может быть цифрой.


```
print("node_2d".is_valid_identifier())    # Выводит true
print("TYPE_FLOAT".is_valid_identifier()) # Выводит true
print("1st_method".is_valid_identifier()) # Выводит  false
print("MyMethod#2".is_valid_identifier()) # Выводит false
```

**deprecated** Вместо этого используйте `is_valid_ascii_identifier`.

<a id="entry-5ffaabbb8cb668"></a>

### `is_valid_int() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка представляет допустимое целое число. Допустимое целое число содержит только цифры и может иметь префикс в виде положительного (`+`) или отрицательного (`-`) знака. См. также `to_int`.


```
print("7".is_valid_int())    # Выводит true
print("1.65".is_valid_int()) # Выводит false
print("Hi".is_valid_int())   # Выводит false
print("+3".is_valid_int())   # Выводит true
print("-12".is_valid_int())  # Выводит true
```

<a id="entry-ebc0dc9714ccc8"></a>

### `is_valid_ip_address() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка представляет собой правильно отформатированный адрес IPv4 или IPv6. Этот метод рассматривает [зарезервированные IP-адреса](https://en.wikipedia.org/wiki/Reserved_IP_addresses), такие как `"0.0.0.0"` и `"ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"` как допустимые.

<a id="entry-d5ff4035f6f1bf"></a>

### `is_valid_unicode_identifier() → bool`

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым идентификатором Unicode.
Допустимый идентификатор Unicode должен начинаться с символа Unicode класса `XID_Start` или `"_"` и может содержать символы Unicode класса `XID_Continue` в других позициях.


```
print("node_2d".is_valid_unicode_identifier())      # Выводит true
print("1st_method".is_valid_unicode_identifier())   # Выводит false
print("MyMethod#2".is_valid_unicode_identifier())   # Выводит false
print("állóképesség".is_valid_unicode_identifier()) # Выводит true
print("выносливость".is_valid_unicode_identifier()) # Выводит true
print("体力".is_valid_unicode_identifier())         # Выводит true
```


См. также `is_valid_ascii_identifier`.
**Примечание:** Этот метод проверяет идентификаторы так же, как GDScript. См. `TextServer.is_valid_identifier` для более сложных проверок.

<a id="entry-ac99cdb6453ea7"></a>

### `join(parts: PackedStringArray) → String`

Модификаторы `const`

Возвращает цепочку элементов `parts`', где каждый элемент разделен строкой, вызывающей этот метод. Этот метод противоположен `split`.



```gdscript
var fruits = ["Apple", "Orange", "Pear", "Kiwi"]

print(", ".join(fruits))  # Выводит "Apple, Orange, Pear, Kiwi"
print("---".join(fruits)) # Выводит "Apple---Orange---Pear---Kiwi"
```




```csharp
string[] fruits = ["Apple", "Orange", "Pear", "Kiwi"];

// В C# этот метод является статическим.
GD.Print(string.Join(", ", fruits));  // Выводит "Apple, Orange, Pear, Kiwi"
GD.Print(string.Join("---", fruits)); // Выводит "Apple---Orange---Pear---Kiwi"
```

<a id="entry-dfc26b4bac95ad"></a>

### `json_escape() → String`

Модификаторы `const`

Возвращает копию строки со специальными символами, экранированными с использованием стандарта JSON. Поскольку он близко соответствует стандарту C, можно использовать `c_unescape` для деэкранирования строки, если это необходимо.

<a id="entry-dc61590ed93068"></a>

### `left(length: int) → String`

Модификаторы `const`

Возвращает первые `length` символы из начала строки. Если `length` отрицательный, удаляет последние `length` символы из конца строки.


```
print("Hello World!".left(3))  # Выводит "Hel"
print("Hello World!".left(-4)) # Выводит "Hello Wo"
```

<a id="entry-b4fadef5271ef6"></a>

### `length() → int`

[string_name.cpp, строка 174](../source/core/192236e52df290.html#f14)

Модификаторы `const` · keywords `size`

Возвращает количество символов в строке. Пустые строки (`""`) всегда возвращают `0`. См. также `is_empty`.

<a id="entry-64a9a8b7702e9b"></a>

### `lpad(min_length: int, character: String = " ") → String`

Модификаторы `const`

Форматирует строку так, чтобы она была длиной не менее `min_length`, добавляя `character` слева от строки, если необходимо. См. также `rpad`.

<a id="entry-579168e69b3475"></a>

### `lstrip(chars: String) → String`

Модификаторы `const`

Удаляет набор символов, определенных в `chars`, из начала строки. См. также `rstrip`.
**Примечание:** `chars` не является префиксом. Используйте `trim_prefix`, чтобы удалить один префикс, а не набор символов.

<a id="entry-1f653633c4c54f"></a>

### `match(expr: String) → bool`

Модификаторы `const`

Соответствует ли простое выражение (также называемое «глоб» или «глоббинг»), где `*` соответствует нулю или более произвольным символам, а `?` соответствует любому одиночному символу, кроме точки (`.`). Пустая строка или пустое выражение всегда оценивается как `false`.

<a id="entry-73658e22f96bd7"></a>

### `matchn(expr: String) → bool`

Модификаторы `const`

Соответствует ли простое **выражение без учета регистра**, где `*` соответствует нулю или более произвольным символам, а `?` соответствует любому одиночному символу, кроме точки (`.`). Пустая строка или пустое выражение всегда оцениваются как `false`.

<a id="entry-2b5b86712da22f"></a>

### `md5_buffer() → PackedByteArray`

Модификаторы `const`

Возвращает [MD5-хэш](https://en.wikipedia.org/wiki/MD5) строки в виде [PackedByteArray](type-PackedByteArray.md).

<a id="entry-f4c3e5900c36c2"></a>

### `md5_text() → String`

Модификаторы `const`

Возвращает [MD5-хэш](https://en.wikipedia.org/wiki/MD5) строки как другую [String](type-String.md).

<a id="entry-418b987c8c2192"></a>

### `naturalcasecmp_to(to: String) → int`

Модификаторы `const`

Выполняет **чувствительное к регистру**, *естественное* сравнение с другой строкой. Возвращает `-1` если меньше, `1` если больше, или `0` если равно. "Меньше" или "больше" определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку.
При использовании для сортировки сравнение в естественном порядке упорядочивает последовательности чисел по объединенному значению каждой цифры, как часто ожидается, а не по значению одной цифры. Отсортированная последовательность пронумерованных строк будет `["1", "2", "3", ...]`, а не `["1", "10", "2", "3", ...]`.
При разной длине строки возвращает `1`, если эта строка длиннее строки `to`, или `-1` если короче. Обратите внимание, что длина пустых строк *всегда* равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `naturalnocasecmp_to`, `filecasecmp_to` и `nocasecmp_to`.

<a id="entry-47281833f4d59d"></a>

### `naturalnocasecmp_to(to: String) → int`

Модификаторы `const`

Выполняет **нечувствительное к регистру**, *естественное* сравнение с другой строкой. Возвращает `-1` если меньше, `1` если больше, или `0` если равно. "Меньше" или "больше" определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку. Внутренне строчные символы преобразуются в прописные для сравнения.
При использовании для сортировки сравнение в естественном порядке упорядочивает последовательности чисел по объединенному значению каждой цифры, как часто ожидается, вместо значения одной цифры. Отсортированная последовательность пронумерованных строк будет `["1", "2", "3", ...]`, а не `["1", "10", "2", "3", ...]`.
При разной длине строки возвращает `1`, если эта строка длиннее строки `to`, или `-1` если короче. Обратите внимание, что длина пустых строк *]всегда* равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `naturalcasecmp_to`, `filenocasecmp_to` и `casecmp_to`.

<a id="entry-3f001267ecd972"></a>

### `nocasecmp_to(to: String) → int`

Модификаторы `const`

Выполняет **нечувствительное к регистру** сравнение с другой строкой. Возвращает `-1` если меньше, `1` если больше, или `0` если равно. «Меньше» или «больше» определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку. Внутренне строчные символы преобразуются в заглавные для сравнения.
При разной длине строк возвращает `1`, если эта строка длиннее строки `to`, или `-1` если короче. Обратите внимание, что длина пустых строк *всегда* равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте оператор `==`. См. также `casecmp_to`, `filenocasecmp_to` и `naturalnocasecmp_to`.

<a id="entry-257f51521918b0"></a>

### `pad_decimals(digits: int) → String`

Модификаторы `const`

Форматирует строку, представляющую число, так, чтобы она содержала точное количество цифр `digits` *после* десятичной точки.

<a id="entry-962865bfd3a568"></a>

### `pad_zeros(digits: int) → String`

Модификаторы `const`

Форматирует строку, представляющую число, так, чтобы она содержала точное количество цифр `digits` *перед* десятичной точкой.

<a id="entry-98b5f33bfe1b05"></a>

### `path_join(path: String) → String`

Модификаторы `const`

Объединяет `path` в конце строки как подпуть, добавляя `/` при необходимости.
**Пример:** `"this/is".path_join("path") == "this/is/path"`.

<a id="entry-8dae8b62584a79"></a>

### `remove_char(what: int) → String`

Модификаторы `const`

Удаляет все вхождения символа Unicode с кодом `what`. Более быстрая версия `replace`, когда ключ состоит только из одного символа, а замена — `""`.

<a id="entry-322da2c8932b1f"></a>

### `remove_chars(chars: String) → String`

Модификаторы `const`

Удаляет все вхождения символов из `chars`. См. также `remove_char`.

<a id="entry-1c708c7be8381a"></a>

### `repeat(count: int) → String`

Модификаторы `const`

Повторяет эту строку несколько раз. `count` должно быть больше, чем `0`. В противном случае возвращает пустую строку.

<a id="entry-27b150ad93f639"></a>

### `replace(what: String, forwhat: String) → String`

Модификаторы `const`

Заменяет все вхождения `what` внутри строки на указанный `forwhat`.

<a id="entry-e8294e774ebbc0"></a>

### `replace_char(key: int, with: int) → String`

Модификаторы `const`

Заменяет все вхождения символа Unicode с кодом `key` на символ Unicode с кодом `with`. Более быстрая версия метода `replace`, когда ключ состоит всего из одного символа. Чтобы получить один символ, используйте `"X".unicode_at(0)` (обратите внимание, что некоторые строки, например, составные буквы и эмодзи, могут состоять из нескольких кодовых точек Unicode и не будут работать с этим методом, используйте `length` для уверенности).

<a id="entry-b8bdd98875628a"></a>

### `replace_chars(keys: String, with: int) → String`

Модификаторы `const`

Заменяет все вхождения символов в `keys` на символ Unicode с кодом `with`. См. также `replace_char`.

<a id="entry-91bcfca77a308e"></a>

### `replacen(what: String, forwhat: String) → String`

Модификаторы `const`

Заменяет все **независимые от регистра** вхождения `what` внутри строки на заданный `forwhat`.

<a id="entry-d4a11a51e00798"></a>

### `reverse() → String`

Модификаторы `const`

Возвращает копию этой строки в обратном порядке. Эта операция работает с кодовыми точками Unicode, а не с последовательностями кодовых точек, и может сломать такие вещи, как составные буквы или эмодзи.

<a id="entry-44fb2be7fa2fd4"></a>

### `rfind(what: String, from: int = -1) → int`

Модификаторы `const`

Возвращает индекс **последнего** вхождения `what` в этой строке или `-1`, если таких вхождений нет. Начало поиска можно указать с помощью `from`, продолжая поиск до начала строки. Этот метод является обратным методу `find`.
**Примечание:** Отрицательное значение `from` преобразуется в начальный индекс путем обратного отсчета от последнего возможного индекса с достаточным пространством для нахождения `what`.
**Примечание:** Значение `from`, превышающее последний возможный индекс с достаточным пространством для нахождения `what`, считается выходящим за пределы допустимого диапазона и возвращает `-1`.

<a id="entry-78591a4c0277c9"></a>

### `rfindn(what: String, from: int = -1) → int`

Модификаторы `const`

Возвращает индекс **последнего** **регистронезависимого** вхождения `what` в этой строке или `-1`, если их нет. Начальный индекс поиска можно указать с помощью `from`, продолжая до начала строки. Этот метод является обратным `findn`.

<a id="entry-11202b82ed2547"></a>

### `right(length: int) → String`

Модификаторы `const`

Возвращает последние `length` символы с конца строки. Если `length` отрицательный, удаляет первые `length` символы с начала строки.


```
print("Hello World!".right(3))  # Выводит "ld!"
print("Hello World!".right(-4)) # Вывдит "o World!"
```

<a id="entry-1a03da0ff8b0d5"></a>

### `rpad(min_length: int, character: String = " ") → String`

Модификаторы `const`

Форматирует строку так, чтобы она была длиной не менее `min_length`, добавляя `character` справа от строки, если необходимо. См. также `lpad`.

<a id="entry-14d90f70bb1ba0"></a>

### `rsplit(delimiter: String = "", allow_empty: bool = true, maxsplit: int = 0) → PackedStringArray`

Модификаторы `const`

Разделяет строку с помощью `delimiter` и возвращает массив подстрок, начиная с конца строки. Разделения в возвращаемом массиве отображаются в том же порядке, что и исходная строка. Если `delimiter` — пустая строка, каждая подстрока будет представлять собой один символ.
Если `allow_empty` — `false`, пустые строки между соседними разделителями исключаются из массива.
Если `maxsplit` больше `0`, количество разделений не может превышать `maxsplit`. По умолчанию разделяется вся строка, что в основном идентично `split`.



```gdscript
var some_string = "One,Two,Three,Four"
var some_array = some_string.rsplit(",", true, 1)

print(some_array.size()) # Выводит 2
print(some_array[0])     # Выводит "One,Two,Three"
print(some_array[1])     # Выводит "Four"
```




```csharp
// В C# нет метода String.RSplit().
```

<a id="entry-aa009b2fbe3303"></a>

### `rstrip(chars: String) → String`

Модификаторы `const`

Удаляет набор символов, определенных в `chars`, из конца строки. См. также `lstrip`.
**Примечание:** `chars` не является суффиксом. Используйте `trim_suffix`, чтобы удалить один суффикс, а не набор символов.

<a id="entry-de479b652204e1"></a>

### `sha1_buffer() → PackedByteArray`

Модификаторы `const`

Возвращает [SHA-1](https://en.wikipedia.org/wiki/SHA-1) хэш строки в виде [PackedByteArray](type-PackedByteArray.md).

<a id="entry-523f90118511a6"></a>

### `sha1_text() → String`

Модификаторы `const`

Возвращает [SHA-1](https://en.wikipedia.org/wiki/SHA-1) хэш строки как еще один [String](type-String.md).

<a id="entry-0474909afcbe39"></a>

### `sha256_buffer() → PackedByteArray`

Модификаторы `const`

Возвращает [SHA-256](https://en.wikipedia.org/wiki/SHA-2) хэш строки в виде [PackedByteArray](type-PackedByteArray.md).

<a id="entry-ef598218cc3185"></a>

### `sha256_text() → String`

Модификаторы `const`

Возвращает [SHA-256](https://en.wikipedia.org/wiki/SHA-2) хэш строки как еще один [String](type-String.md).

<a id="entry-b741832cb8a710"></a>

### `similarity(text: String) → float`

Модификаторы `const`

Возвращает индекс схожести ([коэффициент Сёренсена-Дайса](https://en.wikipedia.org/wiki/S%C3%B8rensen%E2%80%93Dice_coefficient)) этой строки по сравнению с другой. Результат `1.0` означает полное сходство, а `0.0` означает полное несходство.


```
print("ABC123".similarity("ABC123")) # Выводит 1.0
print("ABC123".similarity("XYZ456")) # Выводит 0.0
print("ABC123".similarity("123ABC")) # Выводит 0.8
print("ABC123".similarity("abc123")) # Выводит 0.4
```

<a id="entry-f15d8cde4a8da6"></a>

### `simplify_path() → String`

Модификаторы `const`

Если строка является допустимым путем к файлу, преобразует строку в канонический путь. Это кратчайший возможный путь, без `"./"` и всех ненужных `".."` и `"/"`.


```
var simple_path = "./path/to///../file".simplify_path()
print(simple_path) # Выводит "path/file"
```

<a id="entry-7d901e0ef9c0c1"></a>

### `split(delimiter: String = "", allow_empty: bool = true, maxsplit: int = 0) → PackedStringArray`

Модификаторы `const`

Разделяет строку с помощью `delimiter` и возвращает массив подстрок. Если `delimiter` — пустая строка, каждая подстрока будет одним символом. Этот метод противоположен `join`.
Если `allow_empty` — `false`, пустые строки между соседними разделителями исключаются из массива.
Если `maxsplit` больше `0`, количество разделений не может превышать `maxsplit`. По умолчанию разделяется вся строка.



```gdscript
var some_array = "One,Two,Three,Four".split(",", true, 2)

print(some_array.size()) # Выводит 3
print(some_array[0])     # Выводит "One"
print(some_array[1])     # Выводит "Two"
print(some_array[2])     # Выводит "Three,Four"
```




```csharp
// `Split()` в C# не поддерживает параметр `maxsplit`.
var someArray = "One,Two,Three".Split(",");

GD.Print(someArray[0]); // Выводит "One"
GD.Print(someArray[1]); // Выводит "Two"
GD.Print(someArray[2]); // Выводит "Three"
```



**Примечание:** Если вам нужна только одна подстрока из массива, рассмотрите возможность использования `get_slice`, который быстрее. Если вам нужно разделить строки с более сложными правилами, используйте вместо этого класс [RegEx](type-RegEx.md).

<a id="entry-9bf1cc3d6ed53e"></a>

### `split_floats(delimiter: String, allow_empty: bool = true) → PackedFloat64Array`

Модификаторы `const`

Разделяет строку на числа с плавающей точкой с помощью `delimiter` и возвращает [PackedFloat64Array](type-PackedFloat64Array.md).
Если `allow_empty` равен `false`, пустые или недействительные преобразования [float](type-float.md) между соседними разделителями исключаются.


```
var a = "1,2,4.5".split_floats(",")         # a равен [1.0, 2.0, 4.5]
var c = "1| ||4.5".split_floats("|")        # c равен [1.0, 0.0, 0.0, 4.5]
var b = "1| ||4.5".split_floats("|", false) # b равен [1.0, 4.5]
```

<a id="entry-b4f313bb6909f0"></a>

### `strip_edges(left: bool = true, right: bool = true) → String`

Модификаторы `const`

Удаляет все непечатаемые символы из начала и конца строки. К ним относятся пробелы, табуляции (`\t`) и переводы строк (`\n` `\r`).
Если `left` равен `false`, игнорирует начало строки. Аналогично, если `right` равен `false`, игнорирует конец строки.

<a id="entry-bc6aac333bb80d"></a>

### `strip_escapes() → String`

Модификаторы `const`

Удаляет все экранированные символы из строки. К ним относятся все непечатаемые управляющие символы первой страницы таблицы ASCII (значения от 0 до 31), такие как символы табуляции (`\t`) и новой строки (`\n`, `\r`), но *не* пробелы.

<a id="entry-9517dcc77932d3"></a>

### `substr(from: int, len: int = -1) → String`

Модификаторы `const`

Возвращает часть строки из позиции `from` с длиной `len`. Если `len` равен `-1` (по умолчанию), возвращает остаток строки, начиная с указанной позиции.

<a id="entry-99f99d2a849fc7"></a>

### `to_ascii_buffer() → PackedByteArray`

Модификаторы `const`

Преобразует строку в [ASCII](https://en.wikipedia.org/wiki/ASCII)/Latin-1 закодированный [PackedByteArray](type-PackedByteArray.md). Этот метод немного быстрее, чем `to_utf8_buffer`, но заменяет все неподдерживаемые символы пробелами. Это обратный метод `PackedByteArray.get_string_from_ascii`.

<a id="entry-924f3045e5934e"></a>

### `to_camel_case() → String`

Модификаторы `const`

Возвращает строку, преобразованную в `camelCase`.

<a id="entry-f255ce5e5cb399"></a>

### `to_float() → float`

Модификаторы `const`

Преобразует строку, представляющую десятичное число, в [float](type-float.md). Этот метод останавливается на первом нечисловом символе, за исключением первой десятичной точки (`.`) и буквы экспоненты (`e`). См. также `is_valid_float`.


```
var a = "12.35".to_float()  # a равен 12.35
var b = "1.2.3".to_float()  # b равен 1.2
var c = "12xy3".to_float()  # c равен 12.0
var d = "1e3".to_float()    # d равен  1000.0
var e = "Hello!".to_float() # e равен 0.0
```

<a id="entry-bca238758a40b4"></a>

### `to_int() → int`

Модификаторы `const`

Преобразует строку, представляющую целое число, в [int](type-int.md). Этот метод удаляет все нечисловые символы и останавливается на первой десятичной точке (`.`). См. также `is_valid_int`.


```
var a = "123".to_int()    # a равен 123
var b = "x1y2z3".to_int() # b равен 123
var c = "-1.2.3".to_int() # c равен -1
var d = "Hello!".to_int() # d равен 0
```

<a id="entry-4029e652eb7c42"></a>

### `to_kebab_case() → String`

Модификаторы `const`

Возвращает строку, преобразованную в `kebab-case`.
**Примечание:** Цифры, за которыми следует *одна* буква, не разделяются при преобразовании, чтобы сохранить некоторые слова (например, «2D») вместе.



```gdscript
"Node2D".to_kebab_case()               # Возвращает "node-2d"
"2nd place".to_kebab_case()            # Возвращает "2-nd-place"
"Texture3DAssetFolder".to_kebab_case() # Возвращает "texture-3d-asset-folder"
```




```csharp
"Node2D".ToKebabCase();               // Возвращает "node-2d"
"2nd place".ToKebabCase();            // Возвращает "2-nd-place"
"Texture3DAssetFolder".ToKebabCase(); // Возвращает "texture-3d-asset-folder"
```

<a id="entry-a5a76baa0e3ca0"></a>

### `to_lower() → String`

Модификаторы `const`

Возвращает строку, преобразованную в `строчную`.

<a id="entry-9826bebcd3650e"></a>

### `to_multibyte_char_buffer(encoding: String = "") → PackedByteArray`

Модификаторы `const`

Преобразует строку в системную многобайтовую кодовую страницу, закодированную в [PackedByteArray](type-PackedByteArray.md). Если преобразование не удалось, возвращается пустой массив.
Допустимые значения для `encoding` зависят от системы. Если `encoding` — пустая строка, используется системная кодировка по умолчанию.
- Для Windows см. [Идентификаторы кодовых страниц](https://learn.microsoft.com/en-us/windows/win32/Intl/code-page-identifiers) .NET-имена.
- Для macOS и Linux/BSD см. документацию библиотеки `libiconv` и `iconv --list` для списка поддерживаемых кодировок.

<a id="entry-3e6063f441ea51"></a>

### `to_pascal_case() → String`

Модификаторы `const`

Возвращает строку, преобразованную в `PascalCase`.

<a id="entry-9bdc95bbc22142"></a>

### `to_snake_case() → String`

Модификаторы `const`

Возвращает строку, преобразованную в `snake_case`.
**Примечание:** Цифры, за которыми следует *одна* буква, не разделяются при преобразовании, чтобы сохранить некоторые слова (например, «2D») вместе.



```gdscript
"Node2D".to_snake_case()               # Выводит "node_2d"
"2nd place".to_snake_case()            # Выводит "2_nd_place"
"Texture3DAssetFolder".to_snake_case() # Выводит "texture_3d_asset_folder"
```




```csharp
"Node2D".ToSnakeCase();               // Выводит  "node_2d"
"2nd place".ToSnakeCase();            // Выводит  "2_nd_place"
"Texture3DAssetFolder".ToSnakeCase(); // Выводит "texture_3d_asset_folder"
```

<a id="entry-8164c18f04c830"></a>

### `to_upper() → String`

Модификаторы `const`

Возвращает строку, преобразованную в `ВЕРХНИЙ РЕГИСТР`.

<a id="entry-c2d046262f945a"></a>

### `to_utf8_buffer() → PackedByteArray`

Модификаторы `const`

Преобразует строку в [UTF-8](https://en.wikipedia.org/wiki/UTF-8) закодированный [PackedByteArray](type-PackedByteArray.md). Этот метод немного медленнее, чем `to_ascii_buffer`, но поддерживает все символы UTF-8. В большинстве случаев предпочтительнее использовать этот метод. Это обратный метод `PackedByteArray.get_string_from_utf8`.

<a id="entry-4e99180883246d"></a>

### `to_utf16_buffer() → PackedByteArray`

Модификаторы `const`

Преобразует строку в [UTF-16](https://en.wikipedia.org/wiki/UTF-16) закодированный [PackedByteArray](type-PackedByteArray.md). Это обратный метод `PackedByteArray.get_string_from_utf16`.

<a id="entry-493acdddaa5223"></a>

### `to_utf32_buffer() → PackedByteArray`

Модификаторы `const`

Преобразует строку в [UTF-32](https://en.wikipedia.org/wiki/UTF-32) закодированный [PackedByteArray](type-PackedByteArray.md). Это обратный метод `PackedByteArray.get_string_from_utf32`.

<a id="entry-23fe0edac14c86"></a>

### `to_wchar_buffer() → PackedByteArray`

Модификаторы `const`

Преобразует строку в [широкий символ](https://en.wikipedia.org/wiki/Wide_character) (`wchar_t`, UTF-16 в Windows, UTF-32 на других платформах), закодированный [PackedByteArray](type-PackedByteArray.md). Это обратный метод `PackedByteArray.get_string_from_wchar`.

<a id="entry-fc43c833c5f997"></a>

### `trim_prefix(prefix: String) → String`

Модификаторы `const`

Удаляет указанный `prefix` из начала строки или возвращает строку без изменений.

<a id="entry-1e1e67f85b27cd"></a>

### `trim_suffix(suffix: String) → String`

Модификаторы `const`

Удаляет указанный `suffix` из конца строки или возвращает строку без изменений.

<a id="entry-7ebea0d5a224d7"></a>

### `unicode_at(at: int) → int`

Модификаторы `const`

Возвращает код символа в позиции `at`.
См. также `String.chr`, `@GDScript.char` и `@GDScript.ord`.

<a id="entry-307839b804f9a9"></a>

### `uri_decode() → String`

Модификаторы `const`

Декодирует строку из ее URL-кодированного формата. Этот метод предназначен для правильного декодирования параметров в URL при получении HTTP-запроса. См. также `uri_encode`.



```gdscript
var url = "$DOCS_URL/?highlight=Godot%20Engine%3%docs"
print(url.uri_decode()) # Выводит "$DOCS_URL/?highlight=Godot Engine:docs"
```




```csharp
var url = "$DOCS_URL/?highlight=Godot%20Engine%3%docs"
GD.Print(url.URIDecode()) // Выводит "$DOCS_URL/?highlight=Godot Engine:docs"
```



**Примечание:** Этот метод декодирует `+` как пробел.

<a id="entry-3d09ae4c9a5221"></a>

### `uri_encode() → String`

Модификаторы `const`

Кодирует строку в формат, удобный для URL. Этот метод предназначен для правильного кодирования параметров в URL при отправке HTTP-запроса. См. также `uri_decode`.



```gdscript
var prefix = "$DOCS_URL/?highlight="
var url = prefix + "Godot Engine:docs".uri_encode()

print(url) # Выводит "$DOCS_URL/?highlight=Godot%20Engine%3%docs"
```




```csharp
var prefix = "$DOCS_URL/?highlight=";
var url = prefix + "Godot Engine:docs".URIEncode();

GD.Print(url); // Выводит "$DOCS_URL/?highlight=Godot%20Engine%3%docs"
```

<a id="entry-a1a39fbd558c24"></a>

### `uri_file_decode() → String`

Модификаторы `const`

Декодирует путь к файлу из его URL-кодированного формата. В отличие от `uri_decode` этот метод оставляет `+` как есть.

<a id="entry-5dcaa8afb9debd"></a>

### `validate_filename() → String`

Модификаторы `const`

Возвращает копию строки, в которой все символы, недопустимые в `is_valid_filename`, заменены на подчеркивания.

<a id="entry-25eaf97f8ef0e3"></a>

### `validate_node_name() → String`

Модификаторы `const`

Возвращает копию строки, в которой все символы, недопустимые в `Node.name` (`.` `:` `@` `/` `"` `%`), заменены на подчеркивания.

<a id="entry-63978ee8f97c99"></a>

### `xml_escape(escape_quotes: bool = false) → String`

Модификаторы `const`

Возвращает копию строки со специальными символами, экранированными с использованием стандарта XML. Если `escape_quotes` равен `true`, символы одинарной кавычки (`'`) и двойной кавычки (`"`) также экранируются.

<a id="entry-07fe32339b108c"></a>

### `xml_unescape() → String`

Модификаторы `const`

Возвращает копию строки, в которой экранированные символы заменены их значениями в соответствии со стандартом XML.

## Конструкторы

<a id="entry-d5c07d427f05fd"></a>

### `StringName() → StringName`

[string_name.cpp, строка 196](../source/core/192236e52df290.html#f16) · [string_name.cpp, строка 206](../source/core/192236e52df290.html#f17) · [string_name.cpp, строка 263](../source/core/192236e52df290.html#f18) · [string_name.h, строка 76](../source/core/5764a27747186d.html#f2) · [string_name.h, строка 168](../source/core/5764a27747186d.html#f30) · [string_name.h, строка 173](../source/core/5764a27747186d.html#f31) · [StringName.cs, строка 47](../source/modules/0efd8d65f4974a.html#f3) · [StringName.cs, строка 60](../source/modules/0efd8d65f4974a.html#f4) · [StringName.cs, строка 68](../source/modules/0efd8d65f4974a.html#f5)

Создает пустой [StringName](type-StringName.md).

<a id="entry-a3f2e2d955855a"></a>

### `StringName(from: StringName) → StringName`

[string_name.cpp, строка 196](../source/core/192236e52df290.html#f16) · [string_name.cpp, строка 206](../source/core/192236e52df290.html#f17) · [string_name.cpp, строка 263](../source/core/192236e52df290.html#f18) · [string_name.h, строка 76](../source/core/5764a27747186d.html#f2) · [string_name.h, строка 168](../source/core/5764a27747186d.html#f30) · [string_name.h, строка 173](../source/core/5764a27747186d.html#f31) · [StringName.cs, строка 47](../source/modules/0efd8d65f4974a.html#f3) · [StringName.cs, строка 60](../source/modules/0efd8d65f4974a.html#f4) · [StringName.cs, строка 68](../source/modules/0efd8d65f4974a.html#f5)

Создает [StringName](type-StringName.md) как копию заданного [StringName](type-StringName.md).

<a id="entry-c11629dc8f7c21"></a>

### `StringName(from: String) → StringName`

[string_name.cpp, строка 196](../source/core/192236e52df290.html#f16) · [string_name.cpp, строка 206](../source/core/192236e52df290.html#f17) · [string_name.cpp, строка 263](../source/core/192236e52df290.html#f18) · [string_name.h, строка 76](../source/core/5764a27747186d.html#f2) · [string_name.h, строка 168](../source/core/5764a27747186d.html#f30) · [string_name.h, строка 173](../source/core/5764a27747186d.html#f31) · [StringName.cs, строка 47](../source/modules/0efd8d65f4974a.html#f3) · [StringName.cs, строка 60](../source/modules/0efd8d65f4974a.html#f4) · [StringName.cs, строка 68](../source/modules/0efd8d65f4974a.html#f5)

Создает новый [StringName](type-StringName.md) из заданного [String](type-String.md). В GDScript `StringName("example")` эквивалентно `&"example"`.

## Операторы

<a id="entry-84d7e9342194a2"></a>

### `operator !=(right: String) → bool`

Возвращает `true`, если [StringName](type-StringName.md) не эквивалентно заданной [String](type-String.md).

<a id="entry-438f1c2f02757a"></a>

### `operator !=(right: StringName) → bool`

Возвращает `true`, если [StringName](type-StringName.md) и `right` не ссылаются на одно и то же имя. Сравнения между [StringName](type-StringName.md) намного быстрее обычных сравнений [String](type-String.md).

<a id="entry-ef67f82688b550"></a>

### `operator %(right: Variant) → String`

Форматирует [StringName](type-StringName.md), заменяя заполнители (placeholders) одним или несколькими параметрами, возвращая [String](type-String.md). Для передачи нескольких параметров `right` должен быть [Array](type-Array.md).
Дополнительную информацию см. в руководстве [Строки формата GDScript](../manual/tutorials/scripting/gdscript/gdscript_format_string.html).
**Примечание:** В C# этот оператор недоступен. Вместо этого см. [как интерполировать строки с помощью "$"](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/tokens/interpolated).

<a id="entry-5d32860c76945b"></a>

### `operator +(right: String) → String`

Добавляет `right` в конец этого [StringName](type-StringName.md), возвращая [String](type-String.md). Это также известно как конкатенация строк.

<a id="entry-d73b9c66e21652"></a>

### `operator +(right: StringName) → String`

Добавляет `right` в конец этого [StringName](type-StringName.md), возвращая [String](type-String.md). Это также известно как конкатенация строк.

<a id="entry-89ca82d6d38162"></a>

### `operator <(right: StringName) → bool`

Возвращает `true`, если указатель left [StringName](type-StringName.md) находится перед `right`. Обратите внимание, что это не будет соответствовать их [порядку Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters).

<a id="entry-afbf8ef6938461"></a>

### `operator <=(right: StringName) → bool`

Возвращает `true`, если указатель left [StringName](type-StringName.md) предшествует `right` или если они одинаковы. Обратите внимание, что это не будет соответствовать их [порядку Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters).

<a id="entry-65c5c8cfbfb57c"></a>

### `operator ==(right: String) → bool`

Возвращает `true`, если [StringName](type-StringName.md) эквивалентно заданной [String](type-String.md).

<a id="entry-d6be3033cfe579"></a>

### `operator ==(right: StringName) → bool`

Возвращает `true`, если [StringName](type-StringName.md) и `right` ссылаются на одно и то же имя. Сравнения между [StringName](type-StringName.md) намного быстрее обычных сравнений [String](type-String.md).

<a id="entry-5871961e7456a2"></a>

### `operator >(right: StringName) → bool`

Возвращает `true`, если указатель left [StringName](type-StringName.md) находится после `right`. Обратите внимание, что это не будет соответствовать их [порядку Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters).

<a id="entry-8294096a7a481d"></a>

### `operator >=(right: StringName) → bool`

Возвращает `true`, если указатель left [StringName](type-StringName.md) следует за `right` или они одинаковы. Обратите внимание, что это не будет соответствовать их [порядку Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters).

## Реализация в исходниках

- [core/string/string_name.cpp](../source/core/192236e52df290.html)
- [core/string/string_name.h](../source/core/5764a27747186d.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · да. Доступ по ключу · нет.

- `StringName == Variant → bool`
- `StringName != Variant → bool`
- `StringName % Variant → String`
- `StringName not  → bool`
- `StringName % bool → String`
- `StringName % int → String`
- `StringName % float → String`
- `StringName == String → bool`
- `StringName != String → bool`
- `StringName + String → String`
- `StringName % String → String`
- `StringName in String → bool`
- `StringName % Vector2 → String`
- `StringName % Vector2i → String`
- `StringName % Rect2 → String`
- `StringName % Rect2i → String`
- `StringName % Vector3 → String`
- `StringName % Vector3i → String`
- `StringName % Transform2D → String`
- `StringName % Vector4 → String`
- `StringName % Vector4i → String`
- `StringName % Plane → String`
- `StringName % Quaternion → String`
- `StringName % AABB → String`
- `StringName % Basis → String`
- `StringName % Transform3D → String`
- `StringName % Projection → String`
- `StringName % Color → String`
- `StringName == StringName → bool`
- `StringName != StringName → bool`
- `StringName < StringName → bool`
- `StringName <= StringName → bool`
- `StringName > StringName → bool`
- `StringName >= StringName → bool`
- `StringName + StringName → String`
- `StringName % StringName → String`
- `StringName in StringName → bool`
- `StringName % NodePath → String`
- `StringName % RID → String`
- `StringName % Object → String`
- `StringName in Object → bool`
- `StringName % Callable → String`
- `StringName % Signal → String`
- `StringName % Dictionary → String`
- `StringName in Dictionary → bool`
- `StringName % Array → String`
- `StringName in Array → bool`
- `StringName % PackedByteArray → String`
- `StringName % PackedInt32Array → String`
- `StringName % PackedInt64Array → String`
- `StringName % PackedFloat32Array → String`
- `StringName % PackedFloat64Array → String`
- `StringName % PackedStringArray → String`
- `StringName in PackedStringArray → bool`
- `StringName % PackedVector2Array → String`
- `StringName % PackedVector3Array → String`
- `StringName % PackedColorArray → String`
- `StringName % PackedVector4Array → String`
- Конструктор ABI №0 · `StringName()`
- Конструктор ABI №1 · `StringName(from: StringName)`
- Конструктор ABI №2 · `StringName(from: String)`
