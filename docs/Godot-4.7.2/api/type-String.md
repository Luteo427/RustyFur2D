# String

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/String.xml)

Встроенный тип для строк.

Это встроенный тип строки Variant (используемый GDScript). Строки могут содержать любое количество символов Unicode и предоставлять методы, полезные для манипулирования и генерации строк. Строки подсчитываются по ссылкам и используют подход копирования при записи (каждая модификация строки возвращает новую [String](type-String.md)), поэтому их передача обходится дешево с точки зрения ресурсов.
Некоторые строковые методы имеют соответствующие вариации. Вариации с суффиксом `n` (`countn`, `findn`, `replacen` и т. д.) **нечувствительны к регистру** (они не различают заглавные и строчные буквы). Вариации методов с префиксом `r` (`rfind`, `rsplit` и т. д.) меняются местами и начинаются с конца строки, а не с начала.
Чтобы преобразовать любой [Variant](type-Variant.md) в строку или из нее, см. `@GlobalScope.str`, `@GlobalScope.str_to_var` и `@GlobalScope.var_to_str`.
**Примечание:** В булевом контексте строка будет оцениваться как `false`, если она пустая (`""`). В противном случае строка всегда будет оцениваться как `true`.

## Руководства

- [GDScript format strings](../manual/tutorials/scripting/gdscript/gdscript_format_string.html)

## Методы

<a id="entry-2f14199108acd3"></a>

### `begins_with(text: String) → bool`

[ustring.cpp, строка 3295](../source/core/3d592173533069.html#f172) · [ustring.cpp, строка 3307](../source/core/3d592173533069.html#f173)

Модификаторы `const` · keywords `starts_with`

Возвращает `true`, если строка начинается с указанного `text`. См. также `ends_with`.

<a id="entry-9a83479e1df069"></a>

### `bigrams() → PackedStringArray`

[ustring.cpp, строка 3476](../source/core/3d592173533069.html#f186)

Модификаторы `const`

Возвращает массив, содержащий биграммы (пары последовательных символов) данной строки.


```
print("Get up!".bigrams()) # Prints ["Ge", "et", "t ", " u", "up", "p!"]
```

<a id="entry-1ecf7d047fdd58"></a>

### `bin_to_int() → int`

[ustring.cpp, строка 2225](../source/core/3d592173533069.html#f124)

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

[ustring.cpp, строка 4474](../source/core/3d592173533069.html#f229)

Модификаторы `const`

Возвращает копию строки со специальными символами, экранированными с использованием стандарта языка C.

<a id="entry-5228ecdc486c29"></a>

### `c_unescape() → String`

[ustring.cpp, строка 4458](../source/core/3d592173533069.html#f228)

Модификаторы `const`

Возвращает копию строки с экранированными символами, замененными их значениями. Поддерживаемые экранированные последовательности: `\'`, `\"`, `\\`, `\a`, `\b`, `\f`, `\n`, `\r`, `\t`, `\v`.
**Примечание:** В отличие от парсера GDScript, этот метод не поддерживает экранированную последовательность `\uXXXX`.

<a id="entry-b17c33b8918001"></a>

### `capitalize() → String`

[ustring.cpp, строка 756](../source/core/3d592173533069.html#f78)

Модификаторы `const`

Изменяет внешний вид строки: заменяет подчеркивания (`_`) и дефисы (`-`) пробелами, добавляет пробелы перед заглавными буквами в середине слова, преобразует все буквы в строчные, затем преобразует первую букву и каждую букву после пробела в заглавные.



```gdscript
"move_local_x".capitalize()   # Возвращает "Move Local X"
"sceneFile_path".capitalize() # Возвращает "Scene File Path"
"2D, FPS, PNG".capitalize()   # Возвращает "2d, Fps, Png"
"example-name".capitalize()   # Возвращает "Example Name"
```




```csharp
"move_local_x".Capitalize();   // Возвращает "Move Local X"
"sceneFile_path".Capitalize(); // Возвращает "Scene File Path"
"2D, FPS, PNG".Capitalize();   // Возвращает "2d, Fps, Png"
"example-name".Capitalize();   // Возвращает "Example Name"
```

<a id="entry-d7c8f2e15e4662"></a>

### `casecmp_to(to: String) → int`

[ustring.cpp, строка 476](../source/core/3d592173533069.html#f68)

Модификаторы `const`

Выполняет сравнение с другой строкой с учетом регистра. Возвращает `-1`, если меньше, `1`, если больше, или `0`, если равно. «Меньше» и «больше» определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку.
Если сравнение символов достигает конца одной строки, но другая строка содержит больше символов, то в качестве решающего фактора будет использована длина: будет возвращено `1`, если эта строка длиннее строки `to`, или `-1`, если короче. Обратите внимание, что длина пустых строк всегда равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `nocasecmp_to`, `filecasecmp_to` и `naturalcasecmp_to`.

<a id="entry-de7fb55f0a96cf"></a>

### `chr(code: int) → String`

[ustring.h, строка 443](../source/core/ecfadcb1f8fb12.html#f72)

Модификаторы `static`

Возвращает один символ Unicode из целого числа `code`. В качестве отправной точки можно использовать [unicodelookup.com](https://unicodelookup.com/) или [unicode.org](https://www.unicode.org/charts/).


```
print(String.chr(65))     # Выводит "A"
print(String.chr(129302)) # Выводит "🤖" (эмодзи с лицом робота)
```


См. также `unicode_at`, `@GDScript.char` и `@GDScript.ord`.

<a id="entry-220bb9a039b510"></a>

### `contains(what: String) → bool`

[ustring.h, строка 606](../source/core/ecfadcb1f8fb12.html#f88) · [ustring.h, строка 607](../source/core/ecfadcb1f8fb12.html#f89)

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

[ustring.h, строка 609](../source/core/ecfadcb1f8fb12.html#f91) · [ustring.h, строка 610](../source/core/ecfadcb1f8fb12.html#f92)

Модификаторы `const`

Возвращает `true`, если строка содержит `what`, **игнорируя регистр**.
Если вам нужно узнать, где находится `what` в строке, используйте `findn`. См. также `contains`.

<a id="entry-f30f9af4b4b0d1"></a>

### `count(what: String, from: int = 0, to: int = 0) → int`

[ustring.cpp, строка 3426](../source/core/3d592173533069.html#f181) · [ustring.cpp, строка 3430](../source/core/3d592173533069.html#f182)

Модификаторы `const`

Возвращает количество вхождений подстроки `what` между позициями `from` и `to`. Если `to` равен 0, поиск продолжается до конца строки.

<a id="entry-0dc253564967a2"></a>

### `countn(what: String, from: int = 0, to: int = 0) → int`

[ustring.cpp, строка 3434](../source/core/3d592173533069.html#f183) · [ustring.cpp, строка 3438](../source/core/3d592173533069.html#f184)

Модификаторы `const`

Возвращает количество вхождений подстроки `what` между позициями `from` и `to`, **без учета регистра**. Если `to` равен 0, поиск продолжается до конца строки.

<a id="entry-4db266e9521dc3"></a>

### `dedent() → String`

[ustring.cpp, строка 4024](../source/core/3d592173533069.html#f210)

Модификаторы `const`

Возвращает копию строки с удаленным отступом (начальные табуляции и пробелы). См. также `indent` для добавления отступа.

<a id="entry-f2f6a913f709b7"></a>

### `ends_with(text: String) → bool`

[ustring.cpp, строка 3258](../source/core/3d592173533069.html#f170) · [ustring.cpp, строка 3270](../source/core/3d592173533069.html#f171)

Модификаторы `const`

Возвращает `true`, если строка заканчивается указанным `text`. См. также `begins_with`.

<a id="entry-42b79a2bc354a9"></a>

### `erase(position: int, chars: int = 1) → String`

[ustring.cpp, строка 2881](../source/core/3d592173533069.html#f152)

Модификаторы `const`

Возвращает строку с стертыми `chars` символами, начиная с `position`. Если `chars` превышает длину строки, заданную `position`, из возвращаемой строки будет стерто меньше символов. Возвращает пустую строку, если `position` или `chars` отрицательны. Возвращает исходную строку без изменений, если `chars` равен `0`.

<a id="entry-0d3aa6cf92f087"></a>

### `filecasecmp_to(to: String) → int`

[ustring.cpp, строка 679](../source/core/3d592173533069.html#f75)

Модификаторы `const`

Как `naturalcasecmp_to`, но отдает приоритет строкам, начинающимся с точек (`.`) и подчеркиваний (`_`) перед любым другим символом. Полезно при сортировке папок или имен файлов.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `filenocasecmp_to`, `naturalcasecmp_to` и `casecmp_to`.

<a id="entry-bc601b269f742c"></a>

### `filenocasecmp_to(to: String) → int`

[ustring.cpp, строка 691](../source/core/3d592173533069.html#f76)

Модификаторы `const`

Как `naturalnocasecmp_to`, но отдает приоритет строкам, начинающимся с точек (`.`) и подчеркиваний (`_`) перед любым другим символом. Полезно при сортировке папок или имен файлов.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `filecasecmp_to`, `naturalnocasecmp_to` и `nocasecmp_to`.

<a id="entry-45c623e2732c1e"></a>

### `find(what: String, from: int = 0) → int`

[ustring.cpp, строка 3033](../source/core/3d592173533069.html#f159) · [ustring.cpp, строка 3052](../source/core/3d592173533069.html#f160)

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

[ustring.cpp, строка 3120](../source/core/3d592173533069.html#f163) · [ustring.cpp, строка 3143](../source/core/3d592173533069.html#f164)

Модификаторы `const`

Возвращает индекс **первого** **регистронезависимого** вхождения `what` в этой строке или `-1`, если их нет. Начальный индекс поиска можно указать с помощью `from`, продолжая до конца строки.

<a id="entry-eb252988ff80df"></a>

### `format(values: Variant, placeholder: String = "{_}") → String`

[ustring.cpp, строка 3550](../source/core/3d592173533069.html#f191)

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

[ustring.cpp, строка 4964](../source/core/3d592173533069.html#f252)

Модификаторы `const`

Если строка является допустимым путем к файлу, возвращает имя базового каталога.


```
var dir_path = "/path/to/file.txt".get_base_dir() # dir_path равен "/path/to"
```

<a id="entry-53ce0ea5e2eb33"></a>

### `get_basename() → String`

[ustring.cpp, строка 5133](../source/core/3d592173533069.html#f259)

Модификаторы `const`

Если строка является допустимым путем к файлу, возвращает полный путь к файлу без расширения.


```
var base = "/path/to/file.txt".get_basename() # base равен "/path/to/file"
```

<a id="entry-02c9a89d12c85e"></a>

### `get_extension() → String`

[ustring.cpp, строка 5034](../source/core/3d592173533069.html#f254)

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

[ustring.cpp, строка 5025](../source/core/3d592173533069.html#f253)

Модификаторы `const`

Если строка является допустимым путем к файлу, возвращает имя файла, включая расширение.


```
var file = "/path/to/icon.png".get_file() # file равен "icon.png"
```

<a id="entry-a33cb792952d0c"></a>

### `get_slice(delimiter: String, slice: int) → String`

[ustring.cpp, строка 861](../source/core/3d592173533069.html#f86) · [ustring.cpp, строка 901](../source/core/3d592173533069.html#f87)

Модификаторы `const`

Разделяет строку с помощью `delimiter` и возвращает подстроку по индексу `slice`. Возвращает исходную строку, если `delimiter` отсутствует в строке. Возвращает пустую строку, если `slice` не существует.
Это быстрее, чем `split`, если вам нужна только одна или две подстроки.


```
print("i/am/example/hi".get_slice("/", 2)) # Выводит "example"
```

<a id="entry-95f7425c41e35d"></a>

### `get_slice_count(delimiter: String) → int`

[ustring.cpp, строка 822](../source/core/3d592173533069.html#f84) · [ustring.cpp, строка 841](../source/core/3d592173533069.html#f85)

Модификаторы `const`

Возвращает общее количество фрагментов, когда строка разделена с помощью заданного `delimiter` (см. `split`).
Используйте `get_slice` для извлечения конкретного фрагмента.


```
print("i/am/example/string".get_slice_count("/")) # Выводит '4'.
print("i am example string".get_slice_count("/")) # Выводит '1'.
```

<a id="entry-84cc42d858baa7"></a>

### `get_slicec(delimiter: int, slice: int) → String`

[ustring.cpp, строка 942](../source/core/3d592173533069.html#f88)

Модификаторы `const`

Разделяет строку с помощью символа Юникода с кодом `delimiter` и возвращает подстроку по индексу `slice`. Возвращает пустую строку, если `slice` не существует.
Это быстрее, чем `split`, если вам нужна только одна или две подстроки.
Это версия метода `get_slice` для Юникода.

<a id="entry-f153d0206a7651"></a>

### `hash() → int`

[ustring.cpp, строка 2684](../source/core/3d592173533069.html#f137) · [ustring.cpp, строка 2697](../source/core/3d592173533069.html#f138) · [ustring.cpp, строка 2707](../source/core/3d592173533069.html#f139) · [ustring.cpp, строка 2719](../source/core/3d592173533069.html#f140) · [ustring.cpp, строка 2734](../source/core/3d592173533069.html#f141) · [ustring.cpp, строка 2743](../source/core/3d592173533069.html#f142) · [ustring.cpp, строка 2755](../source/core/3d592173533069.html#f143)

Модификаторы `const`

Возвращает 32-битное хэш-значение, представляющее содержимое строки.
**Примечание:** Строки с одинаковыми хэш-значениями *не* гарантированно будут одинаковыми из-за коллизий хэшей. Напротив, строки с разными хэш-значениями гарантированно будут разными.

<a id="entry-4a73492b8cda53"></a>

### `hex_decode() → PackedByteArray`

[ustring.cpp, строка 1658](../source/core/3d592173533069.html#f112)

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

[ustring.cpp, строка 2184](../source/core/3d592173533069.html#f123)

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

<a id="entry-90e977b3a4c102"></a>

### `humanize_size(size: int) → String`

[ustring.cpp, строка 4245](../source/core/3d592173533069.html#f218)

Модификаторы `static`

Преобразует `size`, представляющий количество байтов, в удобочитаемую форму.
Результат находится в [формате префикса IEC](https://en.wikipedia.org/wiki/Binary_prefix#IEC_prefixes), который может заканчиваться на `"B"`, `"KiB"`, `"MiB"`, `"GiB"`, `"TiB"`, `"PiB"` или `"EiB"`.

<a id="entry-0ac3b5f07bc5a6"></a>

### `indent(prefix: String) → String`

[ustring.cpp, строка 4003](../source/core/3d592173533069.html#f209)

Модификаторы `const`

Делает отступ каждой строки с заданным `prefix`. Пустые строки не имеют отступа. См. также `dedent` для удаления отступа.
Например, отступ строки можно сделать двумя табуляциями с помощью `"\t\t"` или четырьмя пробелами с помощью `" "`.

<a id="entry-04a1a74679703e"></a>

### `insert(position: int, what: String) → String`

[ustring.cpp, строка 2849](../source/core/3d592173533069.html#f151)

Модификаторы `const`

Вставляет `what` в указанную `position` в строке.

<a id="entry-4e6b9c51fc97e4"></a>

### `is_absolute_path() → bool`

[ustring.cpp, строка 4284](../source/core/3d592173533069.html#f219)

Модификаторы `const`

Возвращает `true`, если строка является путем к файлу или каталогу, и его начальная точка явно определена. Этот метод противоположен `is_relative_path`.
Это включает все пути, начинающиеся с `"res://"`, `"user://"`, `"C:\"`, `"/"` и т. д.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[ustring.h, строка 305](../source/core/ecfadcb1f8fb12.html#f59)

Модификаторы `const`

Возвращает `true`, если длина строки равна `0` (`""`), то есть пуста. См. также `length`.

<a id="entry-5e0fec3ad2972f"></a>

### `is_relative_path() → bool`

[ustring.cpp, строка 4960](../source/core/3d592173533069.html#f251)

Модификаторы `const`

Возвращает `true`, если строка является путем, и ее начальная точка зависит от контекста. Путь может начинаться с текущего каталога или текущего [Node](type-Node.md) (если строка получена из [NodePath](type-NodePath.md)), и иногда может иметь префикс `"./"`. Этот метод противоположен `is_absolute_path`.

<a id="entry-ac8094039a6b74"></a>

### `is_subsequence_of(text: String) → bool`

[ustring.cpp, строка 3335](../source/core/3d592173533069.html#f175)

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

[ustring.cpp, строка 3339](../source/core/3d592173533069.html#f176)

Модификаторы `const`

Возвращает `true`, если все символы этой строки можно найти в `text` в их исходном порядке, **игнорируя регистр**. Это не то же самое, что и `containsn`.

<a id="entry-ad383e639acf5e"></a>

### `is_valid_ascii_identifier() → bool`

[ustring.cpp, строка 4340](../source/core/3d592173533069.html#f222)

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

[ustring.cpp, строка 4926](../source/core/3d592173533069.html#f247)

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым именем файла. Допустимое имя файла не может быть пустым, начинаться или заканчиваться пробелами или содержать недопустимые символы (`:` `/` `\` `?` `*` `"` `|` `%` `<` `>`).

<a id="entry-10ce442cb9a028"></a>

### `is_valid_float() → bool`

[ustring.cpp, строка 4799](../source/core/3d592173533069.html#f243)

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

[ustring.cpp, строка 4762](../source/core/3d592173533069.html#f242)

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

[ustring.cpp, строка 4919](../source/core/3d592173533069.html#f246)

Модификаторы `const`

Возвращает `true`, если эта строка является допустимым цветом в шестнадцатеричной нотации HTML. Строка должна быть шестнадцатеричным значением (см. `is_valid_hex_number`) из 3, 4, 6 или 8 цифр и может иметь префикс в виде знака решетки (`#`). Другие нотации HTML для цветов, такие как имена или `hsl()`, не считаются допустимыми. См. также `Color.html`.

<a id="entry-e65163e07364d9"></a>

### `is_valid_identifier() → bool`

[ustring.h, строка 654](../source/core/ecfadcb1f8fb12.html#f93)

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

[ustring.cpp, строка 4741](../source/core/3d592173533069.html#f241)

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

[ustring.cpp, строка 4952](../source/core/3d592173533069.html#f249)

Модификаторы `const`

Возвращает `true`, если эта строка представляет собой правильно отформатированный адрес IPv4 или IPv6. Этот метод рассматривает [зарезервированные IP-адреса](https://en.wikipedia.org/wiki/Reserved_IP_addresses), такие как `"0.0.0.0"` и `"ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"` как допустимые.

<a id="entry-d5ff4035f6f1bf"></a>

### `is_valid_unicode_identifier() → bool`

[ustring.cpp, строка 4362](../source/core/3d592173533069.html#f223)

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

[ustring.cpp, строка 1319](../source/core/3d592173533069.html#f98)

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

[ustring.cpp, строка 4498](../source/core/3d592173533069.html#f231)

Модификаторы `const`

Возвращает копию строки со специальными символами, экранированными с использованием стандарта JSON. Поскольку он близко соответствует стандарту C, можно использовать `c_unescape` для деэкранирования строки, если это необходимо.

<a id="entry-dc61590ed93068"></a>

### `left(length: int) → String`

[ustring.cpp, строка 3962](../source/core/3d592173533069.html#f206)

Модификаторы `const`

Возвращает первые `length` символы из начала строки. Если `length` отрицательный, удаляет последние `length` символы из конца строки.


```
print("Hello World!".left(3))  # Выводит "Hel"
print("Hello World!".left(-4)) # Выводит "Hello Wo"
```

<a id="entry-b4fadef5271ef6"></a>

### `length() → int`

[ustring.h, строка 304](../source/core/ecfadcb1f8fb12.html#f58)

Модификаторы `const` · keywords `size`

Возвращает количество символов в строке. Пустые строки (`""`) всегда возвращают `0`. См. также `is_empty`.

<a id="entry-64a9a8b7702e9b"></a>

### `lpad(min_length: int, character: String = " ") → String`

[ustring.cpp, строка 5169](../source/core/3d592173533069.html#f265)

Модификаторы `const`

Форматирует строку так, чтобы она была длиной не менее `min_length`, добавляя `character` слева от строки, если необходимо. См. также `rpad`.

<a id="entry-579168e69b3475"></a>

### `lstrip(chars: String) → String`

[ustring.cpp, строка 4111](../source/core/3d592173533069.html#f213)

Модификаторы `const`

Удаляет набор символов, определенных в `chars`, из начала строки. См. также `rstrip`.
**Примечание:** `chars` не является префиксом. Используйте `trim_prefix`, чтобы удалить один префикс, а не набор символов.

<a id="entry-1f653633c4c54f"></a>

### `match(expr: String) → bool`

[ustring.cpp, строка 3535](../source/core/3d592173533069.html#f189)

Модификаторы `const`

Соответствует ли простое выражение (также называемое «глоб» или «глоббинг»), где `*` соответствует нулю или более произвольным символам, а `?` соответствует любому одиночному символу, кроме точки (`.`). Пустая строка или пустое выражение всегда оценивается как `false`.

<a id="entry-73658e22f96bd7"></a>

### `matchn(expr: String) → bool`

[ustring.cpp, строка 3543](../source/core/3d592173533069.html#f190)

Модификаторы `const`

Соответствует ли простое **выражение без учета регистра**, где `*` соответствует нулю или более произвольным символам, а `?` соответствует любому одиночному символу, кроме точки (`.`). Пустая строка или пустое выражение всегда оцениваются как `false`.

<a id="entry-2b5b86712da22f"></a>

### `md5_buffer() → PackedByteArray`

[ustring.cpp, строка 2806](../source/core/3d592173533069.html#f148)

Модификаторы `const`

Возвращает [MD5-хэш](https://en.wikipedia.org/wiki/MD5) строки в виде [PackedByteArray](type-PackedByteArray.md).

<a id="entry-f4c3e5900c36c2"></a>

### `md5_text() → String`

[ustring.cpp, строка 2785](../source/core/3d592173533069.html#f145)

Модификаторы `const`

Возвращает [MD5-хэш](https://en.wikipedia.org/wiki/MD5) строки как другую [String](type-String.md).

<a id="entry-418b987c8c2192"></a>

### `naturalcasecmp_to(to: String) → int`

[ustring.cpp, строка 599](../source/core/3d592173533069.html#f71)

Модификаторы `const`

Выполняет **чувствительное к регистру**, *естественное* сравнение с другой строкой. Возвращает `-1`, если меньше, `1`, если больше, или `0`, если равно. "Меньше" или "больше" определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку.
При использовании для сортировки сравнение в естественном порядке упорядочивает последовательности чисел по объединенному значению каждой цифры, как часто ожидается, а не по значению одной цифры. Отсортированная последовательность пронумерованных строк будет `["1", "2", "3", ...]`, а не `["1", "10", "2", "3", ...]`.
Если сравнение символов достигает конца одной строки, но другая строка содержит больше символов, то оно будет использовать длину в качестве решающего фактора: `1` будет возвращено, если эта строка длиннее, чем строка `to`, или `-1`, если короче. Обратите внимание, что длина пустых строк всегда равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `naturalnocasecmp_to`, `filecasecmp_to` и `nocasecmp_to`.

<a id="entry-47281833f4d59d"></a>

### `naturalnocasecmp_to(to: String) → int`

[ustring.cpp, строка 656](../source/core/3d592173533069.html#f73)

Модификаторы `const`

Выполняет **нечувствительное к регистру**, *естественное* сравнение с другой строкой. Возвращает `-1`, если меньше, `1`, если больше, или `0`, если равно. "Меньше" или "больше" определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку. Внутренне строчные символы преобразуются в прописные для сравнения.
При использовании для сортировки сравнение в естественном порядке упорядочивает последовательности чисел по объединенному значению каждой цифры, как часто ожидается, вместо значения одной цифры. Отсортированная последовательность пронумерованных строк будет `["1", "2", "3", ...]`, а не `["1", "10", "2", "3", ...]`.
Если сравнение символов достигает конца одной строки, но другая строка содержит больше символов, то оно будет использовать длину в качестве решающего фактора: `1` будет возвращено, если эта строка длиннее, чем строка `to`, или `-1`, если короче. Обратите внимание, что длина пустых строк всегда равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте вместо этого оператор `==`. См. также `naturalcasecmp_to`, `filenocasecmp_to` и `casecmp_to`.

<a id="entry-3f001267ecd972"></a>

### `nocasecmp_to(to: String) → int`

[ustring.cpp, строка 444](../source/core/3d592173533069.html#f67)

Модификаторы `const`

Выполняет **нечувствительное к регистру** сравнение с другой строкой. Возвращает `-1`, если меньше, `1`, если больше, или `0`, если равно. «Меньше» или «больше» определяются [кодовыми точками Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters) каждой строки, что примерно соответствует алфавитному порядку. Внутренне строчные символы преобразуются в заглавные для сравнения.
Если сравнение символов достигает конца одной строки, но другая строка содержит больше символов, то в качестве решающего фактора будет использована длина: будет возвращено `1`, если эта строка длиннее строки `to`, или `-1`, если короче. Обратите внимание, что длина пустых строк всегда равна `0`.
Чтобы получить результат [bool](type-bool.md) из сравнения строк, используйте оператор `==`. См. также `casecmp_to`, `filenocasecmp_to` и `naturalnocasecmp_to`.

<a id="entry-8ab4ff5202c3cb"></a>

### `num(number: float, decimals: int = -1) → String`

[ustring.cpp, строка 1406](../source/core/3d592173533069.html#f103)

Модификаторы `static`

Преобразует [float](type-float.md) в строковое представление десятичного числа с количеством десятичных знаков, указанным в `decimals`.
Если `decimals` равен `-1` по умолчанию, строковое представление может иметь только до 14 значащих цифр, причем цифры до десятичной точки имеют приоритет над цифрами после нее.
Завершающие нули не включаются в строку. Последняя цифра округляется, а не усекается.


```
String.num(3.141593)     # Выводит "3.141593"
String.num(3.141593, 3)  # Выводит "3.142"
String.num(3.14159300)   # Выводит "3.141593"

# Здесь последняя цифра будет округлена в большую сторону,
# что уменьшает общее количество цифр, поскольку конечные нули удаляются:
String.num(42.129999, 5) # Выводит "42.13"

# Если `decimals` не указано, максимальное количество значащих цифр равно 14:
String.num(-0.0000012345432123454321)     # Выводит "-0.00000123454321"
String.num(-10000.0000012345432123454321) # Выводит "-10000.0000012345"
```

<a id="entry-bd1dec902c0527"></a>

### `num_int64(number: int, base: int = 10, capitalize_hex: bool = false) → String`

[ustring.cpp, строка 1502](../source/core/3d592173533069.html#f104)

Модификаторы `static`

Преобразует заданный `number` в строковое представление с заданным `base`.
По умолчанию `base` установлен на десятичное (`10`). Другие распространенные основания в программировании включают двоичное (`2`), [восьмеричное](https://en.wikipedia.org/wiki/Octal) (`8`), шестнадцатеричное (`16`).
Если `capitalize_hex` равен `true`, цифры выше 9 представлены в верхнем регистре.

<a id="entry-acc6e3388ca7ff"></a>

### `num_scientific(number: float) → String`

[ustring.cpp, строка 1619](../source/core/3d592173533069.html#f108) · [ustring.cpp, строка 1628](../source/core/3d592173533069.html#f109)

Модификаторы `static`

Преобразует заданный `number` в строковое представление в научной нотации.



```gdscript
var n = -5.2e8
print(n)                        # Выводит -520000000
print(String.num_scientific(n)) # Выводит -5.2e+08
```




```csharp
// Этот метод не реализован в C#.
// Используйте `string.ToString()` с "e" для достижения аналогичных результатов.
var n = -5.2e8f;
GD.Print(n);                // Выводит -520000000
GD.Print(n.ToString("e1")); // Выводит -5.2e+008
```



**Примечание:** В C# этот метод не реализован. Чтобы добиться похожих результатов, см. [Стандартные числовые форматы строк C#](https://learn.microsoft.com/en-us/dotnet/standard/base-types/standard-numeric-format-strings).

<a id="entry-540301a9326f56"></a>

### `num_uint64(number: int, base: int = 10, capitalize_hex: bool = false) → String`

[ustring.cpp, строка 1542](../source/core/3d592173533069.html#f105)

Модификаторы `static`

Преобразует заданное беззнаковое (unsigned) [int](type-int.md) в строковое представление с заданным `base`.
По умолчанию `base` установлено в десятичное (`10`). Другие распространенные основания в программировании включают двоичное (`2`), [восьмеричное](https://en.wikipedia.org/wiki/Octal) (`8`), шестнадцатеричное (`16`).
Если `capitalize_hex` равно `true`, цифры выше 9 представлены в верхнем регистре.

<a id="entry-257f51521918b0"></a>

### `pad_decimals(digits: int) → String`

[ustring.cpp, строка 4657](../source/core/3d592173533069.html#f235)

Модификаторы `const`

Форматирует строку, представляющую число, так, чтобы она содержала точное количество цифр `digits` *после* десятичной точки.

<a id="entry-962865bfd3a568"></a>

### `pad_zeros(digits: int) → String`

[ustring.cpp, строка 4681](../source/core/3d592173533069.html#f236)

Модификаторы `const`

Форматирует строку, представляющую число, так, чтобы она содержала точное количество цифр `digits` *перед* десятичной точкой.

<a id="entry-98b5f33bfe1b05"></a>

### `path_join(path: String) → String`

[ustring.cpp, строка 5043](../source/core/3d592173533069.html#f255)

Модификаторы `const`

Объединяет `path` в конце строки как подпуть, добавляя `/` при необходимости.
**Пример:** `"this/is".path_join("path") == "this/is/path"`.

<a id="entry-8dae8b62584a79"></a>

### `remove_char(what: int) → String`

[ustring.cpp, строка 2898](../source/core/3d592173533069.html#f154)

Модификаторы `const`

Удаляет все вхождения символа Unicode с кодом `what`. Более быстрая версия `replace`, когда ключ состоит только из одного символа, а замена — `""`.

<a id="entry-322da2c8932b1f"></a>

### `remove_chars(chars: String) → String`

[ustring.cpp, строка 3003](../source/core/3d592173533069.html#f156) · [ustring.cpp, строка 3007](../source/core/3d592173533069.html#f157)

Модификаторы `const`

Удаляет все вхождения символов из `chars`. См. также `remove_char`.

<a id="entry-1c708c7be8381a"></a>

### `repeat(count: int) → String`

[ustring.cpp, строка 3918](../source/core/3d592173533069.html#f204)

Модификаторы `const`

Повторяет эту строку несколько раз. `count` должно быть больше, чем `0`. В противном случае возвращает пустую строку.

<a id="entry-27b150ad93f639"></a>

### `replace(what: String, forwhat: String) → String`

[ustring.cpp, строка 3717](../source/core/3d592173533069.html#f194) · [ustring.cpp, строка 3721](../source/core/3d592173533069.html#f195)

Модификаторы `const`

Заменяет все вхождения `what` внутри строки на указанный `forwhat`.

<a id="entry-e8294e774ebbc0"></a>

### `replace_char(key: int, with: int) → String`

[ustring.cpp, строка 3799](../source/core/3d592173533069.html#f198)

Модификаторы `const`

Заменяет все вхождения символа Unicode с кодом `key` на символ Unicode с кодом `with`. Более быстрая версия метода `replace`, когда ключ состоит всего из одного символа. Чтобы получить один символ, используйте `"X".unicode_at(0)` (обратите внимание, что некоторые строки, например, составные буквы и эмодзи, могут состоять из нескольких кодовых точек Unicode и не будут работать с этим методом, используйте `length` для уверенности).

<a id="entry-b8bdd98875628a"></a>

### `replace_chars(keys: String, with: int) → String`

[ustring.cpp, строка 3902](../source/core/3d592173533069.html#f200) · [ustring.cpp, строка 3906](../source/core/3d592173533069.html#f201)

Модификаторы `const`

Заменяет все вхождения символов в `keys` на символ Unicode с кодом `with`. См. также `replace_char`.

<a id="entry-91bcfca77a308e"></a>

### `replacen(what: String, forwhat: String) → String`

[ustring.cpp, строка 3910](../source/core/3d592173533069.html#f202) · [ustring.cpp, строка 3914](../source/core/3d592173533069.html#f203)

Модификаторы `const`

Заменяет все **независимые от регистра** вхождения `what` внутри строки на заданный `forwhat`.

<a id="entry-d4a11a51e00798"></a>

### `reverse() → String`

[ustring.cpp, строка 3945](../source/core/3d592173533069.html#f205)

Модификаторы `const`

Возвращает копию этой строки в обратном порядке. Эта операция работает с кодовыми точками Unicode, а не с последовательностями кодовых точек, и может сломать такие вещи, как составные буквы или эмодзи.

<a id="entry-44fb2be7fa2fd4"></a>

### `rfind(what: String, from: int = -1) → int`

[ustring.cpp, строка 3165](../source/core/3d592173533069.html#f165) · [ustring.cpp, строка 3184](../source/core/3d592173533069.html#f166)

Модификаторы `const`

Возвращает индекс **последнего** вхождения `what` в этой строке или `-1`, если таких вхождений нет. Начало поиска можно указать с помощью `from`, продолжая поиск до начала строки. Этот метод является обратным методу `find`.
**Примечание:** Отрицательное значение `from` преобразуется в начальный индекс путем обратного отсчета от последнего возможного индекса с достаточным пространством для нахождения `what`.
**Примечание:** Значение `from`, превышающее последний возможный индекс с достаточным пространством для нахождения `what`, считается выходящим за пределы допустимого диапазона и возвращает `-1`.

<a id="entry-78591a4c0277c9"></a>

### `rfindn(what: String, from: int = -1) → int`

[ustring.cpp, строка 3213](../source/core/3d592173533069.html#f168) · [ustring.cpp, строка 3236](../source/core/3d592173533069.html#f169)

Модификаторы `const`

Возвращает индекс **последнего** **регистронезависимого** вхождения `what` в этой строке или `-1`, если их нет. Начальный индекс поиска можно указать с помощью `from`, продолжая до начала строки. Этот метод является обратным `findn`.

<a id="entry-11202b82ed2547"></a>

### `right(length: int) → String`

[ustring.cpp, строка 3980](../source/core/3d592173533069.html#f207)

Модификаторы `const`

Возвращает последние `length` символы с конца строки. Если `length` отрицательный, удаляет первые `length` символы с начала строки.


```
print("Hello World!".right(3))  # Выводит "ld!"
print("Hello World!".right(-4)) # Вывдит "o World!"
```

<a id="entry-1a03da0ff8b0d5"></a>

### `rpad(min_length: int, character: String = " ") → String`

[ustring.cpp, строка 5159](../source/core/3d592173533069.html#f264)

Модификаторы `const`

Форматирует строку так, чтобы она была длиной не менее `min_length`, добавляя `character` справа от строки, если необходимо. См. также `lpad`.

<a id="entry-14d90f70bb1ba0"></a>

### `rsplit(delimiter: String = "", allow_empty: bool = true, maxsplit: int = 0) → PackedStringArray`

[ustring.cpp, строка 1110](../source/core/3d592173533069.html#f92) · [ustring.cpp, строка 1152](../source/core/3d592173533069.html#f93)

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

[ustring.cpp, строка 4128](../source/core/3d592173533069.html#f214)

Модификаторы `const`

Удаляет набор символов, определенных в `chars`, из конца строки. См. также `lstrip`.
**Примечание:** `chars` не является суффиксом. Используйте `trim_suffix`, чтобы удалить один суффикс, а не набор символов.

<a id="entry-de479b652204e1"></a>

### `sha1_buffer() → PackedByteArray`

[ustring.cpp, строка 2820](../source/core/3d592173533069.html#f149)

Модификаторы `const`

Возвращает [SHA-1](https://en.wikipedia.org/wiki/SHA-1) хэш строки в виде [PackedByteArray](type-PackedByteArray.md).

<a id="entry-523f90118511a6"></a>

### `sha1_text() → String`

[ustring.cpp, строка 2792](../source/core/3d592173533069.html#f146)

Модификаторы `const`

Возвращает [SHA-1](https://en.wikipedia.org/wiki/SHA-1) хэш строки как еще один [String](type-String.md).

<a id="entry-0474909afcbe39"></a>

### `sha256_buffer() → PackedByteArray`

[ustring.cpp, строка 2835](../source/core/3d592173533069.html#f150)

Модификаторы `const`

Возвращает [SHA-256](https://en.wikipedia.org/wiki/SHA-2) хэш строки в виде [PackedByteArray](type-PackedByteArray.md).

<a id="entry-ef598218cc3185"></a>

### `sha256_text() → String`

[ustring.cpp, строка 2799](../source/core/3d592173533069.html#f147)

Модификаторы `const`

Возвращает [SHA-256](https://en.wikipedia.org/wiki/SHA-2) хэш строки как еще один [String](type-String.md).

<a id="entry-b741832cb8a710"></a>

### `similarity(text: String) → float`

[ustring.cpp, строка 3491](../source/core/3d592173533069.html#f187)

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

[ustring.cpp, строка 4149](../source/core/3d592173533069.html#f216)

Модификаторы `const`

Если строка является допустимым путем к файлу, преобразует строку в канонический путь. Это кратчайший возможный путь, без `"./"` и всех ненужных `".."` и `"/"`.


```
var simple_path = "./path/to///../file".simplify_path()
print(simple_path) # Выводит "path/file"
```

<a id="entry-7d901e0ef9c0c1"></a>

### `split(delimiter: String = "", allow_empty: bool = true, maxsplit: int = 0) → PackedStringArray`

[ustring.cpp, строка 1013](../source/core/3d592173533069.html#f90) · [ustring.cpp, строка 1061](../source/core/3d592173533069.html#f91)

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

[ustring.cpp, строка 1195](../source/core/3d592173533069.html#f94)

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

[ustring.cpp, строка 4067](../source/core/3d592173533069.html#f211)

Модификаторы `const`

Удаляет все непечатаемые символы из начала и конца строки. К ним относятся пробелы, табуляции (`\t`) и переводы строк (`\n` `\r`).
Если `left` равен `false`, игнорирует начало строки. Аналогично, если `right` равен `false`, игнорирует конец строки.

<a id="entry-bc6aac333bb80d"></a>

### `strip_escapes() → String`

[ustring.cpp, строка 4098](../source/core/3d592173533069.html#f212)

Модификаторы `const`

Удаляет все экранированные символы из строки. К ним относятся все непечатаемые управляющие символы первой страницы таблицы ASCII (значения от 0 до 31), такие как символы табуляции (`\t`) и новой строки (`\n`, `\r`), но *не* пробелы.

<a id="entry-9517dcc77932d3"></a>

### `substr(from: int, len: int = -1) → String`

[ustring.cpp, строка 3011](../source/core/3d592173533069.html#f158)

Модификаторы `const`

Возвращает часть строки из позиции `from` с длиной `len`. Если `len` равен `-1` (по умолчанию), возвращает остаток строки, начиная с указанной позиции.

<a id="entry-99f99d2a849fc7"></a>

### `to_ascii_buffer() → PackedByteArray`

[ustring.cpp, строка 5617](../source/core/3d592173533069.html#f269)

Модификаторы `const`

Преобразует строку в [ASCII](https://en.wikipedia.org/wiki/ASCII)/Latin-1 закодированный [PackedByteArray](type-PackedByteArray.md). Этот метод немного быстрее, чем `to_utf8_buffer`, но заменяет все неподдерживаемые символы пробелами. Это обратный метод `PackedByteArray.get_string_from_ascii`.

<a id="entry-924f3045e5934e"></a>

### `to_camel_case() → String`

[ustring.cpp, строка 772](../source/core/3d592173533069.html#f79)

Модификаторы `const`

Возвращает строку, преобразованную в `camelCase`.

<a id="entry-f255ce5e5cb399"></a>

### `to_float() → float`

[ustring.cpp, строка 2584](../source/core/3d592173533069.html#f131) · [ustring.cpp, строка 2588](../source/core/3d592173533069.html#f132) · [ustring.cpp, строка 2592](../source/core/3d592173533069.html#f133) · [ustring.cpp, строка 2677](../source/core/3d592173533069.html#f136)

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

[ustring.cpp, строка 2300](../source/core/3d592173533069.html#f126) · [ustring.cpp, строка 2310](../source/core/3d592173533069.html#f127) · [ustring.cpp, строка 2323](../source/core/3d592173533069.html#f128) · [ustring.cpp, строка 2613](../source/core/3d592173533069.html#f135)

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

[ustring.cpp, строка 806](../source/core/3d592173533069.html#f82)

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

[ustring.cpp, строка 1387](../source/core/3d592173533069.html#f102)

Модификаторы `const`

Возвращает строку, преобразованную в `строчную`.

<a id="entry-9826bebcd3650e"></a>

### `to_multibyte_char_buffer(encoding: String = "") → PackedByteArray`

[ustring.cpp, строка 5688](../source/core/3d592173533069.html#f274)

Модификаторы `const`

Преобразует строку в системную многобайтовую кодовую страницу, закодированную в [PackedByteArray](type-PackedByteArray.md). Если преобразование не удалось, возвращается пустой массив.
Допустимые значения для `encoding` зависят от системы. Если `encoding` — пустая строка, используется системная кодировка по умолчанию.
- Для Windows см. [Идентификаторы кодовых страниц](https://learn.microsoft.com/en-us/windows/win32/Intl/code-page-identifiers) .NET-имена.
- Для macOS и Linux/BSD см. документацию библиотеки `libiconv` и `iconv --list` для списка поддерживаемых кодировок.

<a id="entry-3e6063f441ea51"></a>

### `to_pascal_case() → String`

[ustring.cpp, строка 789](../source/core/3d592173533069.html#f80)

Модификаторы `const`

Возвращает строку, преобразованную в `PascalCase`.

<a id="entry-9bdc95bbc22142"></a>

### `to_snake_case() → String`

[ustring.cpp, строка 802](../source/core/3d592173533069.html#f81)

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

[ustring.cpp, строка 1368](../source/core/3d592173533069.html#f101)

Модификаторы `const`

Возвращает строку, преобразованную в `ВЕРХНИЙ РЕГИСТР`.

<a id="entry-c2d046262f945a"></a>

### `to_utf8_buffer() → PackedByteArray`

[ustring.cpp, строка 5633](../source/core/3d592173533069.html#f270)

Модификаторы `const`

Преобразует строку в [UTF-8](https://en.wikipedia.org/wiki/UTF-8) закодированный [PackedByteArray](type-PackedByteArray.md). Этот метод немного медленнее, чем `to_ascii_buffer`, но поддерживает все символы UTF-8. В большинстве случаев предпочтительнее использовать этот метод. Это обратный метод `PackedByteArray.get_string_from_utf8`.

<a id="entry-4e99180883246d"></a>

### `to_utf16_buffer() → PackedByteArray`

[ustring.cpp, строка 5649](../source/core/3d592173533069.html#f271)

Модификаторы `const`

Преобразует строку в [UTF-16](https://en.wikipedia.org/wiki/UTF-16) закодированный [PackedByteArray](type-PackedByteArray.md). Это обратный метод `PackedByteArray.get_string_from_utf16`.

<a id="entry-493acdddaa5223"></a>

### `to_utf32_buffer() → PackedByteArray`

[ustring.cpp, строка 5665](../source/core/3d592173533069.html#f272)

Модификаторы `const`

Преобразует строку в [UTF-32](https://en.wikipedia.org/wiki/UTF-32) закодированный [PackedByteArray](type-PackedByteArray.md). Это обратный метод `PackedByteArray.get_string_from_utf32`.

<a id="entry-23fe0edac14c86"></a>

### `to_wchar_buffer() → PackedByteArray`

[ustring.cpp, строка 5680](../source/core/3d592173533069.html#f273)

Модификаторы `const`

Преобразует строку в [широкий символ](https://en.wikipedia.org/wiki/Wide_character) (`wchar_t`, UTF-16 в Windows, UTF-32 на других платформах), закодированный [PackedByteArray](type-PackedByteArray.md). Это обратный метод `PackedByteArray.get_string_from_wchar`.

<a id="entry-fc43c833c5f997"></a>

### `trim_prefix(prefix: String) → String`

[ustring.cpp, строка 4708](../source/core/3d592173533069.html#f237) · [ustring.cpp, строка 4716](../source/core/3d592173533069.html#f238)

Модификаторы `const`

Удаляет указанный `prefix` из начала строки или возвращает строку без изменений.

<a id="entry-1e1e67f85b27cd"></a>

### `trim_suffix(suffix: String) → String`

[ustring.cpp, строка 4725](../source/core/3d592173533069.html#f239) · [ustring.cpp, строка 4733](../source/core/3d592173533069.html#f240)

Модификаторы `const`

Удаляет указанный `suffix` из конца строки или возвращает строку без изменений.

<a id="entry-7ebea0d5a224d7"></a>

### `unicode_at(at: int) → int`

[ustring.cpp, строка 3998](../source/core/3d592173533069.html#f208)

Модификаторы `const`

Возвращает код символа в позиции `at`.
См. также `chr`, `@GDScript.char` и `@GDScript.ord`.

<a id="entry-307839b804f9a9"></a>

### `uri_decode() → String`

[ustring.cpp, строка 4410](../source/core/3d592173533069.html#f226)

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

[ustring.cpp, строка 4392](../source/core/3d592173533069.html#f225)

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

[ustring.cpp, строка 4435](../source/core/3d592173533069.html#f227)

Модификаторы `const`

Декодирует путь к файлу из его URL-кодированного формата. В отличие от `uri_decode` этот метод оставляет `+` как есть.

<a id="entry-5dcaa8afb9debd"></a>

### `validate_filename() → String`

[ustring.cpp, строка 4944](../source/core/3d592173533069.html#f248)

Модификаторы `const`

Возвращает копию строки, в которой все символы, недопустимые в `is_valid_filename`, заменены на подчеркивания.

<a id="entry-25eaf97f8ef0e3"></a>

### `validate_node_name() → String`

[ustring.cpp, строка 5089](../source/core/3d592173533069.html#f258)

Модификаторы `const`

Возвращает копию строки, в которой все символы, недопустимые в `Node.name` (`.` `:` `@` `/` `"` `%`), заменены на подчеркивания.

<a id="entry-63978ee8f97c99"></a>

### `xml_escape(escape_quotes: bool = false) → String`

[ustring.cpp, строка 4512](../source/core/3d592173533069.html#f232)

Модификаторы `const`

Возвращает копию строки со специальными символами, экранированными с использованием стандарта XML. Если `escape_quotes` равен `true`, символы одинарной кавычки (`'`) и двойной кавычки (`"`) также экранируются.

<a id="entry-07fe32339b108c"></a>

### `xml_unescape() → String`

[ustring.cpp, строка 4643](../source/core/3d592173533069.html#f234)

Модификаторы `const`

Возвращает копию строки, в которой экранированные символы заменены их значениями в соответствии со стандартом XML.

## Конструкторы

<a id="entry-d53b179091044c"></a>

### `String() → String`

[ustring.h, строка 660](../source/core/ecfadcb1f8fb12.html#f94) · [ustring.h, строка 677](../source/core/ecfadcb1f8fb12.html#f103) · [ustring.h, строка 680](../source/core/ecfadcb1f8fb12.html#f104) · [ustring.h, строка 683](../source/core/ecfadcb1f8fb12.html#f105)

Создает пустой [String](type-String.md) (`""`).

<a id="entry-6a083f96225ae6"></a>

### `String(from: String) → String`

[ustring.h, строка 660](../source/core/ecfadcb1f8fb12.html#f94) · [ustring.h, строка 677](../source/core/ecfadcb1f8fb12.html#f103) · [ustring.h, строка 680](../source/core/ecfadcb1f8fb12.html#f104) · [ustring.h, строка 683](../source/core/ecfadcb1f8fb12.html#f105)

Создает [String](type-String.md) как копию заданной [String](type-String.md).

<a id="entry-ca071a87adcbea"></a>

### `String(from: NodePath) → String`

[ustring.h, строка 660](../source/core/ecfadcb1f8fb12.html#f94) · [ustring.h, строка 677](../source/core/ecfadcb1f8fb12.html#f103) · [ustring.h, строка 680](../source/core/ecfadcb1f8fb12.html#f104) · [ustring.h, строка 683](../source/core/ecfadcb1f8fb12.html#f105)

Создает новый [String](type-String.md) из заданного [NodePath](type-NodePath.md).

<a id="entry-934d2081406275"></a>

### `String(from: StringName) → String`

[ustring.h, строка 660](../source/core/ecfadcb1f8fb12.html#f94) · [ustring.h, строка 677](../source/core/ecfadcb1f8fb12.html#f103) · [ustring.h, строка 680](../source/core/ecfadcb1f8fb12.html#f104) · [ustring.h, строка 683](../source/core/ecfadcb1f8fb12.html#f105)

Создает новый [String](type-String.md) из заданной [StringName](type-StringName.md).

## Операторы

<a id="entry-84d7e9342194a2"></a>

### `operator !=(right: String) → bool`

Возвращает `true`, если обе строки не содержат одинаковую последовательность символов.

<a id="entry-438f1c2f02757a"></a>

### `operator !=(right: StringName) → bool`

Возвращает `true`, если эта [String](type-String.md) не эквивалентна заданной [StringName](type-StringName.md).

<a id="entry-ef67f82688b550"></a>

### `operator %(right: Variant) → String`

Форматирует [String](type-String.md), заменяя заполнители одним или несколькими параметрами. Чтобы передать несколько параметров, `right` должен быть [Array](type-Array.md).


```
print("I caught %d fishes!" % 2) # Выводит "I caught 2 fishes!"

var my_message = "Travelling to %s, at %2.2f km/h."
var location = "Deep Valley"
var speed = 40.3485
print(my_message % [location, speed]) # Выводит "Travelling to Deep Valley, at 40.35 km/h."
```


Для получения дополнительной информации см. [Строки формата GDScript](../manual/tutorials/scripting/gdscript/gdscript_format_string.html) учебник.
**Примечание:** В C# этот оператор недоступен. Вместо этого см. [как интерполировать строки с помощью "$"](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/tokens/interpolated).

<a id="entry-5d32860c76945b"></a>

### `operator +(right: String) → String`

Добавляет `right` в конец этой [String](type-String.md), что также называется конкатенацией строк.

<a id="entry-d73b9c66e21652"></a>

### `operator +(right: StringName) → String`

Добавляет `right` в конец этой [String](type-String.md), возвращая [String](type-String.md). Это также известно как конкатенация строк.

<a id="entry-3d70a4af2684eb"></a>

### `operator <(right: String) → bool`

Возвращает `true`, если левая [String](type-String.md) предшествует `right` в [порядке Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters), что примерно соответствует алфавитному порядку. Полезно для сортировки.

<a id="entry-cf2be7d651fb80"></a>

### `operator <=(right: String) → bool`

Возвращает `true`, если левая [String](type-String.md) предшествует `right` в [порядке Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters), что примерно соответствует алфавитному порядку, или если оба они равны.

<a id="entry-65c5c8cfbfb57c"></a>

### `operator ==(right: String) → bool`

Возвращает `true`, если обе строки содержат одинаковую последовательность символов.

<a id="entry-d6be3033cfe579"></a>

### `operator ==(right: StringName) → bool`

Возвращает `true`, если эта [String](type-String.md) эквивалентна заданной [StringName](type-StringName.md).

<a id="entry-5b1b92fa034346"></a>

### `operator >(right: String) → bool`

Возвращает `true`, если левая [String](type-String.md) следует после `right` в [порядке Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters), что примерно соответствует алфавитному порядку. Полезно для сортировки.

<a id="entry-c11fb988be6db6"></a>

### `operator >=(right: String) → bool`

Возвращает `true`, если левая [String](type-String.md) следует после `right` в [порядке Unicode](https://en.wikipedia.org/wiki/List_of_Unicode_characters), что примерно соответствует алфавитному порядку, или если оба они равны.

<a id="entry-7dca92f34d46bf"></a>

### `operator [](index: int) → String`

Возвращает новую [String](type-String.md), содержащую только символ в `index`. Индексы начинаются с `0`. Если `index` больше или равен `0`, символ извлекается, начиная с начала строки. Если `index` — отрицательное значение, он извлекается, начиная с конца. Доступ к строке за пределами границ вызовет ошибку времени выполнения, приостанавливая выполнение проекта, если он запущен из редактора.

## Реализация в исходниках

- [core/string/ustring.cpp](../source/core/3d592173533069.html)
- [core/string/ustring.h](../source/core/ecfadcb1f8fb12.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `String`

Отдельный деструктор · да. Доступ по ключу · нет.

- `String == Variant → bool`
- `String != Variant → bool`
- `String % Variant → String`
- `String not  → bool`
- `String % bool → String`
- `String % int → String`
- `String % float → String`
- `String == String → bool`
- `String != String → bool`
- `String < String → bool`
- `String <= String → bool`
- `String > String → bool`
- `String >= String → bool`
- `String + String → String`
- `String % String → String`
- `String in String → bool`
- `String % Vector2 → String`
- `String % Vector2i → String`
- `String % Rect2 → String`
- `String % Rect2i → String`
- `String % Vector3 → String`
- `String % Vector3i → String`
- `String % Transform2D → String`
- `String % Vector4 → String`
- `String % Vector4i → String`
- `String % Plane → String`
- `String % Quaternion → String`
- `String % AABB → String`
- `String % Basis → String`
- `String % Transform3D → String`
- `String % Projection → String`
- `String % Color → String`
- `String == StringName → bool`
- `String != StringName → bool`
- `String + StringName → String`
- `String % StringName → String`
- `String in StringName → bool`
- `String % NodePath → String`
- `String % RID → String`
- `String % Object → String`
- `String in Object → bool`
- `String % Callable → String`
- `String % Signal → String`
- `String % Dictionary → String`
- `String in Dictionary → bool`
- `String % Array → String`
- `String in Array → bool`
- `String % PackedByteArray → String`
- `String % PackedInt32Array → String`
- `String % PackedInt64Array → String`
- `String % PackedFloat32Array → String`
- `String % PackedFloat64Array → String`
- `String % PackedStringArray → String`
- `String in PackedStringArray → bool`
- `String % PackedVector2Array → String`
- `String % PackedVector3Array → String`
- `String % PackedColorArray → String`
- `String % PackedVector4Array → String`
- Конструктор ABI №0 · `String()`
- Конструктор ABI №1 · `String(from: String)`
- Конструктор ABI №2 · `String(from: StringName)`
- Конструктор ABI №3 · `String(from: NodePath)`
