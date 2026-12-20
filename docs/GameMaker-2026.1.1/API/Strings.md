# Strings

[Алфавитный указатель](../Функции.md)

## ansi_char

`ansi_char(val)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, содержащую символ с неочищенным значением BYTE. Эта функция не будет и не должна быть отображаться, но она будет сохранена правильно для использования на диске для кодирования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Цена сырого байта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string containing the character with raw BYTE value set. This will not, and should not, be displayed, but it will save correctly to disk for use in encoding.

`val` — The raw byte value.

</details>

[Карточка темы](../Темы/Strings.md#p-0af352f8dbf5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/ansi_char.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/ansi_char.htm)

## chr

`chr(val)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, содержащую символ, который относится к входящему коду Unicode для показа. Этот символ зависит от текущей страницы набора кода шрифта нарисования, и если шрифт не установлен, то он будет использовать страницу кода по умолчанию для машины.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Значение кода Unicode для получения строки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string containing the character which relates to the input Unicode code for displaying. This character depends on the current drawing font's character set code page and if no font is set, it will use the default code page for the machine.

`val` — The Unicode code value to get the string from

</details>

**Особенности применения**

- Это установило бы мистификация на "50" (струна, а не целое), как chr(53) равно "5", а chr(48) - "0".

[Карточка темы](../Темы/Strings.md#p-4d56bc1bb7e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/chr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/chr.htm)

## clipboard_get_text

`clipboard_get_text()` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку текста, содержащегося в буфере обмена. Если текст не хранится, она возвращает пустую строку ".

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a string of the text contained on the clipboard. If no text is stored it will return an empty string "".

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция поддерживается на Windows, Ubuntu, acOS, Android, iOS, HTML5 и Opera GX. На HTML.5 буфер обмена не поддерживается на Firefox без дополнительного расширения и не поддерживается вообще на Internet Explorer.

[Карточка темы](../Темы/Strings.md#p-857e394ed337) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/clipboard_get_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/clipboard_get_text.htm)

## clipboard_has_text

`clipboard_has_text()` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если буфер обмена содержит текст или false, если нет.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the clipboard contains text or false if it does not.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция поддерживается на Windows, Ubuntu, acOS, Android, iOS, HTML5 и Opera GX. На HTML.5 буфер обмена не поддерживается на Firefox без дополнительного расширения и не поддерживается вообще на Internet Explorer.

[Карточка темы](../Темы/Strings.md#p-54896dab3ad7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/clipboard_has_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/clipboard_has_text.htm)

## clipboard_set_text

`clipboard_set_text(string)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция установит буфер обмена для поддержания определенной строки. Вы можете установить его в пустую строку ", чтобы эффективно очистить буфер обмена текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Текст (как строки) для установки буфера обмена. |

Подсказка имён компилятора — `clipboard_set_text(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the clipboard to hold the defined string. You can set it to an empty string "" to effectively clear the clipboard of text.

`string` — The text (as a string) to set the clipboard to hold.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция поддерживается на Windows, Ubuntu, acOS, Android, iOS, HTML5 и Opera GX. На HTML.5 буфер обмена не поддерживается на Firefox без дополнительного расширения и не поддерживается вообще на Internet Explorer.

[Карточка темы](../Темы/Strings.md#p-60d0d3c5172b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/clipboard_set_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/clipboard_set_text.htm)

## ord

`ord(string)` → `Real`

**Статус** — Pure=`true`.

Эта функция берет одну введённую строку символа и возвращает значение Unicode (UTF-8) для этого символа. При использовании функции keyboard_check* входная строчка может быть только одним символом в длину и может быть только числом от 0 до 9 или капитализированным римским символом от A до Z.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, с которой можно найти код Юникод. |

Подсказка имён компилятора — `ord(char)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes a single character input string and returns the Unicode (UTF-8) value for that character. When used with the keyboard_check* functions, the input string can only be one character in length and can only be a number from 0 to 9 or a capitalised Roman character from A to Z.

`string` — The string with which to find the Unicode code.

</details>

**Особенности применения**

- Это переместит вызов объекта четыре пикселя вверх, если ключ W удерживается.

[Карточка темы](../Темы/Strings.md#p-7ec64a0b1495) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/ord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/ord.htm)

## show_debug_message_ext

`show_debug_message_ext(str_format, ...)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция создаст сообщение об отладке, которое будет показано в окне компилятора в режиме работы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str_format` | `String` | Обязательный | Показ сообщения об отладке. |
| `...` | `Array` | Повторяемый | На строки формата будет заменен ряд значений (нестрочные элементы будут преобразованы в строки). |

Подсказка имён компилятора — `show_debug_message_ext(format,array_value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a custom debug message that is shown in the compiler window at runtime.

`str_format` — The custom debug message to show.

`...` — An array of values to be replaced on the format string (non-string elements will be converted to string).

</details>

**Особенности применения**

- Синтаксис этой функции идентичен синтаксису функции string_ext; кроме одного аргумента, она может также взять Формат Стринг со владельцами и массивом с дополнительными аргументами для замены владельцев.
- Это печатает краткое сообщение в журнал вывода с двумя значениями, вставленными в качестве местоположений.

[Карточка темы](../Темы/Strings.md#p-5a1c735fad57) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/show_debug_message_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/show_debug_message_ext.htm)

## string

`string(val_or_format, [...])` → `String`

**Статус** — Pure=`true`.

С помощью функции можно превратить любое значение в строку. Если число плавающей точки является целым, то оно будет сохранено без десятичных знаков, в противном случае оно будет сохранено с двумя десятичными знаками. Если вы требуете больше десятичных знаков, используйте функцию string_format(). Следует также отметить, что использование этой функции на переменной, хранящей массив, структура данных или а struct преобразует содержимое этих переменных в строку, которая затем может быть выведена в консоль или сохранена в файл для отладки. Вы также можете использовать строку форматов с " {x}" владельцами (т.е. {0}, {1}, ...), где 'X' - номер аргумента после строки формата (начинается с 0).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val_or_format` | `Any` | Обязательный | Значение, которое должно быть преобразовано в строки или строки формата. |
| `...` | `ArgumentIdentity` | Повторяемый | Ценности, которые заменят местоположения. |

Подсказка имён компилятора — `string(val_or_template,val0,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can turn any value into a string. If the real number is an integer, it will be saved with no decimal places, otherwise, it will be saved with two decimal places. If you require more decimal places, then use the function string_format(). Also note that using this function on a variable storing an array, a data structure, or a struct will convert the contents of these variables into a string which can then be output to the console or saved to a file for debugging. You are also able to use a format string with "{x}" placeholders (i.e. {0},{1},...) where 'X' is the argument number after the format string (starting at 0).

`val_or_format` — The value to be turned into a string or a format string.

`...` — Values to replace the placeholders with.

</details>

**Особенности применения**

- Вы также можете использовать шаблон Стрингс для вставки переменных и выражений в строки.
- Когда в функции включается только один аргумент, этот аргумент считается значением, которое будет преобразовано в строчку из его первоначального типа данных.
- Когда вы переходите на функцию строки несколько аргументов, первый аргумент будет рассматриваться как строка формата.
- Эти арендаторы будут заменены аргументами в позиции, о которых они говорят, т.е. " {0}" будет заменена вторым аргументом, " {1}" будет заменен третьим аргументом, " {2}" будет заменен четвертым аргументом и т.д.

[Карточка темы](../Темы/Strings.md#p-9eb7f331f3cd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string.htm)

## string_byte_at

`string_byte_at(str, index)` → `Real`

**Статус** — Pure=`true`.

Возвращает значение неочищенного байта в качестве реального значения в данном положении в данной строке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Надо проверить нитку. |
| `index` | `Real` | Обязательный | Место, где можно получить байт. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the raw byte value as a real value at a given position in the given string.

`str` — The string to check.

`index` — The position to get the byte from.

</details>

**Особенности применения**

- Это даст ньюбайту небывалую байт-точку шестой буквы "Hello World".

[Карточка темы](../Темы/Strings.md#p-499b6e2930cd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_byte_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_byte_at.htm)

## string_byte_length

`string_byte_length(string)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает число байтов в строчке, но вы должны отметить, что из-за их удержания как UTF-8, это не будет равно их длине струн.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка для измерения числа байтов. |

Подсказка имён компилятора — `string_byte_length(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the number of bytes in a string, but you should note that due to their being held as UTF-8, this will not be equal to their string length.

`string` — The string to measure the number of bytes of.

</details>

**Особенности применения**

- Это будет означать количество байт в "Hello World".

[Карточка темы](../Темы/Strings.md#p-9d1cebc6133f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_byte_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_byte_length.htm)

## string_char_at

`string_char_at(str, index)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для возврата конкретного символа в определенном положении в строке, с индексом, начинающимся с 1 первого символа. Если не найден символ или строка короче указанного индекса, то возвращается пустая строка "", однако если указанный индекс равен 0 или меньше 0, то возвращается первый символ строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Надо проверить нитку. |
| `index` | `Real` | Обязательный | Место, где можно получить персонажа. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to return a specific character at a specific position within a string, with the index starting at 1 for the first character. If no character is found or the string is shorter than the given index value, an empty string "" is returned, however if the given index is equal to or smaller than 0, then the first character of the string is returned.

`str` — The string to check.

`index` — The position to get the character from.

</details>

**Особенности применения**

- Это будет устанавливать строк строк Стр2 на седьмой символ ("Н" в качестве первого) в строке строки стр1, в данном случае "W".

[Карточка темы](../Темы/Strings.md#p-bb72869aab91) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_char_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_char_at.htm)

## string_concat

`string_concat(...)` → `String`

**Статус** — Pure=`true`.

Эта функция сочетает набор аргументов, нестрочные значения будут преобразованы в строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `...` | `ArgumentIdentity` | Повторяемый | Ценности должны быть сведены воедино. |

Подсказка имён компилятора — `string_concat(arg0,arg1,arg2,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function concatenates a set of arguments, non-string values will be converted to string.

`...` — The values be concatenated.

</details>

**Особенности применения**

- Аргументы, которые не являются струнами, будут иметь функцию string() на них косвенно.
- Если вы хотите объединить строки с определенными символами между ними, используйте string_join().

[Карточка темы](../Темы/Strings.md#p-55032cf28ac6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_concat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_concat.htm)

## string_concat_ext

`string_concat_ext(values_array, [offset], [length])` → `String`

**Статус** — Pure=`true`.

Эта функция конкретизирует ряд элементов в массиве, нестрочные значения будут преобразованы в строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `values_array` | `Array` | Обязательный | Необходимо сводить воедино целый ряд ценностей. |
| `offset` | `Real` | Необязательный | Смещение диапазона (отрицательное значение, от конца строки). |
| `length` | `Real` | Необязательный | Количество элементов, которые можно унизить (отрицательные значения, обратный переворот). |

Подсказка имён компилятора — `string_concat_ext(val_array,[offset],[length])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function concatenates a range of elements in an array, non-string values will be converted to string.

`values_array` — An array of values be concatenated.

`offset` — The offset of the range (allows negative values, from end of string).

`length` — The number of elements to concatenate (allows negative values, reverse traversing).

</details>

**Особенности применения**

- Значения, которые не являются струнами, будут иметь функцию string() на них имплицитно.

[Карточка темы](../Темы/Strings.md#p-2d46ebc25490) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_concat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_concat_ext.htm)

## string_copy

`string_copy(str, index, count)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно легко выбрать несколько символов внутри строки для копирования в другой. Первый символ в строке всегда индексируется как 1, а не 0, как вы можете ожидать, так что для копирования (например) первых пяти символов строки у вас будет string_copy(str, 1, 5).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Сверка, которую надо скопировать. |
| `index` | `Real` | Обязательный | Место первого символа в строке, которое должно быть скопировано из (номер от 1) |
| `count` | `Real` | Обязательный | Число знаков, начиная с позиции первого и заканчивая копированием |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can easily select a number of characters from within a string to be copied to another one. The first character in a string is always indexed as 1 and not 0 as you may expect, so to copy (for example) the first five characters of string you would have string_copy(str, 1, 5).

`str` — The string to copy from.

`index` — The position of the first character in the string to copy from (numbered from 1)

`count` — The number of characters, starting from the position of the first, to copy

</details>

[Карточка темы](../Темы/Strings.md#p-05bb88081642) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_copy.htm)

## string_count

`string_count(substr, str)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает количество раз, когда заданная подстрока появляется в конкретной строке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `substr` | `String` | Обязательный | Подстройка, чтобы проверить нитку. |
| `str` | `String` | Обязательный | Надо проверить нитку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the number of times the given substring appears within a specific string.

`substr` — The substring to check the string for.

`str` — The string to check.

</details>

**Особенности применения**

- Это позволит установить переменный ось на число "о" в стр1 в данном случае 2.

[Карточка темы](../Темы/Strings.md#p-101ef08b06ae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_count.htm)

## string_delete

`string_delete(str, index, count)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для удаления конкретной части строки. Вы поставляете входную строку и запуск и конец положения в этой строке для удаления символов (индекс начинается на 1), и функция возвращает новую строку без этого раздела.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которую нужно скопировать и удалить. |
| `index` | `Real` | Обязательный | Положение первого символа, которое нужно удалить. |
| `count` | `Real` | Обязательный | Количество символов, которые нужно удалить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to remove a specific part of a string. You supply the input string and the start and end position within that string to remove characters (index starts at 1) and the function will return a new string without that section in it.

`str` — The string to copy and delete from.

`index` — The position of the first character to remove.

`count` — The number of characters to remove.

</details>

**Особенности применения**

- Это будет показываться в str на "Hello World", поскольку он удаляет дополнительную "o" из "Hello" (которая присутствует на позиции 5).
- Это будет str к "1, 2, 3!", так как вызов на string_delete удаляет слово "4", а также пространство и запятые символы перед ним (всего 6 символов, начиная с первого перед последним символом).

[Карточка темы](../Темы/Strings.md#p-da8387087a30) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_delete.htm)

## string_digits

`string_digits(string)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы обработать определенную строки и получить любые числа из нее.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, чтобы получить цифры. |

Подсказка имён компилятора — `string_digits(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to parse a given string and get any numbers from it.

`string` — The string to get the digits from.

</details>

[Карточка темы](../Темы/Strings.md#p-528eae2eb3f2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_digits.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_digits.htm)

## string_ends_with

`string_ends_with(str, substr)` → `Bool`

**Статус** — Pure=`true`.

Эта функция определяет, заканчивается ли строчка символами указанной строки, возвращая соответственно true или false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `substr` | `String` | Обязательный | Строка, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function determines whether a string ends with the characters of a specified string, returning true or false as appropriate.

`str` — The input string.

`substr` — The string to check against.

</details>

[Карточка темы](../Темы/Strings.md#p-db1343cb5619) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_ends_with.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_ends_with.htm)

## string_ext

`string_ext(format, val_array)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает новую строку с помощью строки формата с информацией о местодержателе и массивом значений. Владельцы должны следовать формату " {x}", где x является индексом значения в массиве, на который его следует заменить.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `format` | `String` | Обязательный | Формат входных струн. |
| `val_array` | `Array` | Обязательный | Целый ряд значений, которые заменят местообладателей. |

Подсказка имён компилятора — `string_ext(format,arg_array)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a new string using a format string with placeholder information and an array of values. The placeholders should follow the format "{x}" where x is the index of the value in the array that it should be replaced with.

`format` — The input string format.

`val_array` — An array of values to replace the placeholders.

</details>

**Особенности применения**

- Вы также можете использовать шаблон Стрингс для вставки переменных и выражений в строки.
- Первый аргумент - это Стринг Формата, а второй - массив, содержащий значения, которые будут вставлены в строки формата.
- Информацию о струнах формата см. в: string()
- Эта функция работает аналогичным образом, но вместо того, чтобы передавать значения в качестве отдельных аргументов, они передаются как массив во втором аргументе.

[Карточка темы](../Темы/Strings.md#p-5774758fbbce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_ext.htm)

## string_foreach

`string_foreach(str, func, [pos], [length])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция итерирует каждый символ строки, называющий предусмотренную функцию. Обратите внимание, что начальная позиция основана на 1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Струна, чтобы итерировать. |
| `func` | `Function` | Обязательный | Функция, которую нужно использовать для каждого персонажа в диапазоне (выражает аргументы "Char" и ""). |
| `pos` | `Real` | Необязательный | Положение для начала итерации (низит отрицательные значения, от конца строки). |
| `length` | `Real` | Необязательный | Количество итераций, которые необходимо выполнить (низит отрицательные значения, обратное переключение). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function iterates over each character of a string calling a provided function. Note that the start position is 1-based.

`str` — The string to iterate over.

`func` — A function to be called for each character in range (allows arguments 'char' and 'pos').

`pos` — The position to start the iteration from (allows negative values, from end of string).

`length` — The number of iterations to execute (allows negative values, reverse traversing).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Сообщение - выход консоли, когда вы пытаетесь получить доступ к элементам, которые не вписываются в рамки.
- В GameMaker, позиции струн начинаются на 1 (что означает, что они основаны на одном), по сравнению с другими типами данных в GameMaker, которые все являются нулевыми (начинающимися с 0). Таким образом, первый символ в строки имеет положение 1, второй символ - 2 и так далее.
- Функция факультативно берется в исходное положение и длину, которые определяют диапазон символов, над которыми следует итерировать, и направление итерации (лево-право или право-лево).
- Функция обратной связи получит два аргумента для каждого символа в строке: сам персонаж и его положение в строке.

[Карточка темы](../Темы/Strings.md#p-5a6f00655513) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_foreach.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_foreach.htm)

## string_format

`string_format(val, tot, dec)` → `String`

**Статус** — Pure=`true`.

Превращает плавающее число в строку, используя собственную форматировку, где вы можете выбрать, сколько "мест" сохранено в строчке и сколько десятичных знаков также сохранено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Номер плавающей точки, который должен быть превращен в веревку. |
| `tot` | `Real` | Обязательный | Для этого будут вставлены места. |
| `dec` | `Real` | Обязательный | Количество десятичных знаков, подлежащих включению. |

Подсказка имён компилятора — `string_format(val,total,dec)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Turns a real number into a string using your own formatting, where you can choose how many "places" are saved to the string and how many decimal places are saved also.

`val` — The real number to be turned into a string.

`tot` — The total number of places of the main number to be shown. Spaces will be inserted to match this.

`dec` — The number of decimal places to be included.

</details>

**Особенности применения**

- В целом, это число цифр с левой стороны десятичной дроби, и если оно выше, чем это позволяет ваше значение, то для заполнения остальных цифр вставляются пробелы.
- По умолчанию не имеется дополнительных промежутков слева и только два десятичных знака справа, например "265.73".
- Следует отметить, что если валь является десятичным значением и решетка меньше числа десятичных знаков в первоначальном числе, то округление производится для того, чтобы получить соответствующее число десятичных знаков.

[Карточка темы](../Темы/Strings.md#p-9359d494f21c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_format.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_format.htm)

## string_hash_to_newline

`string_hash_to_newline(string)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает строку, где символ "#" был преобразован в новую строку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка для преобразования по нескольким линиям |

Подсказка имён компилятора — `string_hash_to_newline(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a string where the "#" symbol has been converted into a new line.

`string` — The string to convert over multiple lines

</details>

**Особенности применения**

- Эта функция предусмотрена для обеспечения совместимости между GameMaker и предыдущими версиями программного обеспечения, и поэтому она не должна использоваться, кроме как в случае необходимости для воспроизведения устаревших функций. Вместо этого вы должны использовать символы Escape для обозначения новой строки.

[Карточка темы](../Темы/Strings.md#p-03ed35d6812a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_hash_to_newline.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_hash_to_newline.htm)

## string_height

`string_height(string)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает высоту (в пикселях) входящей строки с учетом разделения линии и любого разрыва строки, который может быть у текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Струна, которая измеряет высоту. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the height (in pixels) of the input string, taking into account the line separation and any line breaks the text may have.

`string` — The string to measure the height of.

</details>

[Карточка темы](../Темы/Strings.md#p-96df6021aea1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_height.htm)

## string_height_ext

`string_height_ext(string, sep, w)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает высоту (в пикселях) входящей строки с учетом расстояния линии и ширины разрыва линии (что определяется как число пикселей, которые струна может занять перед вставкой линии).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Струна, которая измеряет высоту. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста, как если бы была нарисована строка. |
| `w` | `Real` | Обязательный | Максимальная ширина (в пикселях) строки перед разрывом строки, как если бы она была нарисована. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the height (in pixels) of the input string, taking into account the line separation and line break width (which is defined as the number of pixels that the string can occupy before a line break is inserted).

`string` — The string to measure the height of.

`sep` — The distance in pixels between lines of text as if the string was being drawn.

`w` — The maximum width (in pixels) of the string before a line break as if the string was bring drawn.

</details>

[Карточка темы](../Темы/Strings.md#p-20be57f6ce84) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_height_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_height_ext.htm)

## string_insert

`string_insert(substr, str, index)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно создать новую строки, состоящую из двух строк, где один был вставлен в другое в данном положении. Помните при расчете положения для вставки строк индексируется от 1, так что первый символ в строке равен 1, а не 0, как вы можете ожидать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `substr` | `String` | Обязательный | Подстроку, которую следует вставить. |
| `str` | `String` | Обязательный | Строка, которую нужно скопировать. |
| `index` | `Real` | Обязательный | Положение в символах строки для вставки подстроки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new string made up of two strings, where one has been inserted into the other at a given position. Keep in mind when calculating the position to insert into that strings are indexed from 1, so the first character in a string is 1 and not 0 as you may expect.

`substr` — The substring to be inserted.

`str` — The string to be copied.

`index` — The position in characters of the string to insert the substring.

</details>

**Особенности применения**

- Это вставит строки в переменную "имя пользователя" в заданную фразу, и в результате будет выглядеть вот так: "Привет, Наз, как поживаете?"

[Карточка темы](../Темы/Strings.md#p-bd3d975c54c4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_insert.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_insert.htm)

## string_join

`string_join(delimiter, ...)` → `String`

**Статус** — Pure=`true`.

Эта функция объединяет набор аргументов с использованием предоставленного ограждающего устройства, нестрочные значения будут преобразованы в строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `delimiter` | `String` | Обязательный | Предельный орган, используемый при добавлении значений. |
| `...` | `ArgumentIdentity` | Повторяемый | Значения соединяются с использованием делютер. |

Подсказка имён компилятора — `string_join(delim,arg0,arg1,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function joins a set of arguments using the provided delimiter, non-string values will be converted to string.

`delimiter` — The delimiter to use when joining the values.

`...` — The values be joined using the delimiter.

</details>

**Особенности применения**

- Аргументы, которые не являются струнами, будут иметь функцию string() на них косвенно.

[Карточка темы](../Темы/Strings.md#p-40ba44060c48) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_join.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_join.htm)

## string_join_ext

`string_join_ext(delimiter, values_array, [offset], [length])` → `String`

**Статус** — Pure=`true`.

Эта функция соединяет элементы массива с использованием предоставленного ограждающего устройства, а нестрочные значения преобразуются в строки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `delimiter` | `String` | Обязательный | Предельный орган, используемый при добавлении значений. |
| `values_array` | `Array` | Обязательный | С помощью ограждающего устройства соединяется ряд значений. |
| `offset` | `Real` | Необязательный | Смещение диапазона (отрицательное значение, от конца строки). |
| `length` | `Real` | Необязательный | Количество элементов, которые должны сливаться (отрицательные значения, обратный переворот). |

Подсказка имён компилятора — `string_join_ext(delim,val_array,[offset],[length])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function joins the elements of an array using the provided delimiter, non-string values will be converted to string.

`delimiter` — The delimiter to use when joining the values.

`values_array` — An array of values be joined using the delimiter.

`offset` — The offset of the range (allows negative values, from end of string).

`length` — The number of elements to join (allows negative values, reverse traversing).

</details>

**Особенности применения**

- Значения, которые не являются струнами, будут иметь функцию string() на них имплицитно.

[Карточка темы](../Темы/Strings.md#p-f15d597d384b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_join_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_join_ext.htm)

## string_last_pos

`string_last_pos(substr, str)` → `Real`

**Статус** — Pure=`true`.

Данная функция возвращает положение персонажа объекта в подстроке, поиск из конца строки в начало (так что обратное значение string_pos(). Функция возвратит 0, если строка поиска не найдена, или положение первого символа строки поиска, если оно есть.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `substr` | `String` | Обязательный | Подстройку, чтобы найти в нитке. |
| `str` | `String` | Обязательный | Струнку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the character position of an instance of a substring within a string, searching from the end of the string to the beginning (so the reverse of string_pos()). The function will return 0 if the search string is not found, or the position of the first character of the search string if it is.

`substr` — The substring to look for in the string.

`str` — The string.

</details>

[Карточка темы](../Темы/Strings.md#p-6f5ca0833d05) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_last_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_last_pos.htm)

## string_last_pos_ext

`string_last_pos_ext(substr, str, start_pos)` → `Real`

**Статус** — Pure=`true`.

Данная функция возвращает положение символа объект-образца подстроки в строку, поиск назад через строку из позиции, указанной как исходное положение. Функция возвращает 0, если строчка поиска не найдена, или положение первого символа строки поиска, если она есть.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `substr` | `String` | Обязательный | Подстройку, чтобы найти в нитке. |
| `str` | `String` | Обязательный | Струнку. |
| `start_pos` | `Real` | Обязательный | Начальная позиция для поиска. |

Подсказка имён компилятора — `string_last_pos_ext(substr,str,startpos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the character position of an instance of a substring within a string, searching backwards through the string from the position given as the starting position. The function will return 0 if the search string is not found, or the position of the first character of the search string if it is.

`substr` — The substring to look for in the string.

`str` — The string.

`start_pos` — The starting position to search from.

</details>

[Карточка темы](../Темы/Strings.md#p-5a8f31b0cbe1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_last_pos_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_last_pos_ext.htm)

## string_length

`string_length(string)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает число символов в данной строке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка для измерения числа символов. |

Подсказка имён компилятора — `string_length(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the number of characters in a given string.

`string` — The string to measure the number of characters of.

</details>

**Особенности применения**

- Это будет проверять, больше ли строки имени, чем десять символов, и если это так, то копирует и использует только первые десять знаков.

[Карточка темы](../Темы/Strings.md#p-c69441b15f49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_length.htm)

## string_letters

`string_letters(string)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно удалить все символы, которые не отнесены к категории букв.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, чтобы переключиться на буквы. |

Подсказка имён компилятора — `string_letters(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove all characters that are not classed as letters.

`string` — The string to convert to letters.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция выявляет и возвращает только 26 букв из A - Z (верхний или нижний).

[Карточка темы](../Темы/Strings.md#p-99a5fa8a1fcb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_letters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_letters.htm)

## string_lettersdigits

`string_lettersdigits(string)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает копию данной строки, но ее буквы и цифры удаляются, что означает, что она может быть использована для удаления любых нежелательных символов (например, «# » или « « », или « »?

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, преобразующая в буквы и цифры. |

Подсказка имён компилятора — `string_lettersdigits(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a copy of a given string with everything but its letters and digits removed, which means it can be used to remove any unwanted characters (like "#" or "?") from, for example, a login name or a password.

`string` — The string to convert to letters and digits.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвращает только 26 букв английский алфавит из A - Z (верхний или нижний) и числа 0 - 9.

[Карточка темы](../Темы/Strings.md#p-484f1f482423) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_lettersdigits.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_lettersdigits.htm)

## string_lower

`string_lower(string)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно заставить строку содержать только нижние символы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, чтобы перейти в нижнюю. |

Подсказка имён компилятора — `string_lower(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can force a string to contain only lowercase characters.

`string` — The string to convert to lowercase.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция позволяет обнаружить только 26 букв английского алфавита из A - Z.

[Карточка темы](../Темы/Strings.md#p-234e8067ff0d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_lower.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_lower.htm)

## string_ord_at

`string_ord_at(str, index)` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для возврата конкретного кода символов в определенном положении в строке, с индексом, начинающимся с 1 для первого символа. Если не найден символ или строка короче значения, данного индексу, -1 возвращается.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Надо проверить нитку. |
| `index` | `Real` | Обязательный | Место, где можно получить код персонажа. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to return a specific character code at a specific position within a string, with the index starting at 1 for the first character. If no character is found or the string is shorter than the value given to index, -1 is returned.

`str` — The string to check.

`index` — The position to get the character code from.

</details>

**Особенности применения**

- Он получит код символа седьмого символа (где "H" считается первым) в строке "str" и хранит его в переменной "char_code".

[Карточка темы](../Темы/Strings.md#p-1c369c905a0a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_ord_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_ord_at.htm)

## string_pos

`string_pos(substr, str)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение объекта в подстроке, поиск с самого начала строки (для поиска с конца, для использования функции string_last_pos()). Функция возвращает 0, если она не найдена вообще, или положение первого символа подструктуры, если она найдена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `substr` | `String` | Обязательный | Подстройку, чтобы найти в нитке. |
| `str` | `String` | Обязательный | Струнку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the character position of an instance of a substring within a string, searching from the beginning of the string (to search from the end, use the function string_last_pos()). The function will return 0 if it's not found at all, or the position of the first character of the substring if it is found.

`substr` — The substring to look for in the string.

`str` — The string.

</details>

[Карточка темы](../Темы/Strings.md#p-9fd25afe0e6f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_pos.htm)

## string_pos_ext

`string_pos_ext(substr, str, start_pos)` → `Real`

**Статус** — Pure=`true`.

Данная функция возвращает положение символа объект-образца подстроки в строку, поиск вперед через строку из позиции, указанной как исходное положение. Функция возвращает 0, если строка поиска не найдена, или положение первого символа строки поиска, если она есть.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `substr` | `String` | Обязательный | Подстройку, чтобы найти в нитке. |
| `str` | `String` | Обязательный | Струнку. |
| `start_pos` | `Real` | Обязательный | Начальная позиция для поиска. |

Подсказка имён компилятора — `string_pos_ext(substr,str,startpos)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the character position of an instance of a substring within a string, searching forwards through the string from the position given as the starting position. The function will return 0 if the search string is not found, or the position of the first character of the search string if it is.

`substr` — The substring to look for in the string.

`str` — The string.

`start_pos` — The starting position to search from.

</details>

[Карточка темы](../Темы/Strings.md#p-67a358c3963f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_pos_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_pos_ext.htm)

## string_repeat

`string_repeat(str, count)` → `String`

**Статус** — Pure=`true`.

Эта функция просто возвращает ту же строки, повторяемую в определенном числе раз над собой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, чтобы повторить. |
| `count` | `Real` | Обязательный | Количество раз, чтобы повторить строки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function simply returns the same string repeated a given number of times over itself.

`str` — The string to repeat.

`count` — The number of times to repeat the string.

</details>

[Карточка темы](../Темы/Strings.md#p-e7bb9f3b42e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_repeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_repeat.htm)

## string_replace

`string_replace(str, substr, newstr)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для обработки строки, ищущей конкретную часть, которую затем можно заменить новой строки, которую вы указали.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которую нужно скопировать. |
| `substr` | `String` | Обязательный | Подстрока в строку, которую нужно заменить. |
| `newstr` | `String` | Обязательный | Новая подстройка для замены предыдущей. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to parse a string looking for a specific part, which can then be replaced by the new string that you have specified.

`str` — The string to be copied.

`substr` — The substring within the string to be replaced.

`newstr` — The new substring to replace the previous one.

</details>

**Особенности применения**

- Это позволит установить стр2-стр1, но с его первым объектом "Земля" заменить на "Мир", в результате чего стр2 будет "Приветствующий мир".

[Карточка темы](../Темы/Strings.md#p-7fe4dbf0a444) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_replace.htm)

## string_replace_all

`string_replace_all(str, substr, newstr)` → `String`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию для обработки строки, ищущей конкретные части, которые затем могут быть заменены новой строки, которую вы указали во всех местах, где они происходят.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Строка, которую нужно скопировать. |
| `substr` | `String` | Обязательный | Подстрока в строке, которая должна быть заменена во всех случаях объекта. |
| `newstr` | `String` | Обязательный | Новая подстрака для замены предыдущей подстроки (предыдущих подстроек). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to parse a string looking for specific parts, which can then be replaced by the new string that you have specified in all places that they occur.

`str` — The string to be copied.

`substr` — The substring within the string to be replaced in all instances.

`newstr` — The new substring to replace the previous one(s).

</details>

**Особенности применения**

- Это будет устанавливать стр2-стр1, но с его объективными образцами "x" заменить на "l", в результате чего стр2 будет "Hello World".

[Карточка темы](../Темы/Strings.md#p-245d7551612f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_replace_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_replace_all.htm)

## string_set_byte_at

`string_set_byte_at(str, pos, byte)` → `String`

**Статус** — Pure=`false`.

Эта функция устанавливает байт непосредственно в строке (на основе формата UTF-8) и возвращает копию строки с изменениями.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Струна, чтобы изменить байт. |
| `pos` | `Real` | Обязательный | Положение в строке (начинается с 1) для изменения байта. |
| `byte` | `Real` | Обязательный | Новое байт-то значение. |

Подсказка имён компилятора — `string_set_byte_at(str,index,val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets a byte directly in a string (based on the UTF-8 format) and returns a copy of the string with the changes.

`str` — The string to change the byte of.

`pos` — The position within the string (starting at 1) to change the byte of.

`byte` — The new byte value.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция невероятно медленная, поэтому тщательно подумайте, является ли она необходимой и где вы ее используете.

[Карточка темы](../Темы/Strings.md#p-b4a4603f0f9d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_set_byte_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_set_byte_at.htm)

## string_split

`string_split(str, delimiter, [remove_empty], [max_splits])` → `Array[String]`

**Статус** — Pure=`true`.

Эта функция разделяет строки на список заказанных подстроек, ищущих делимитатор, помещает эти подстрочные элементы в массив и возвращает массив.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `delimiter` | `String` | Обязательный | Строка, которая должна искать. |
| `remove_empty` | `Bool` | Необязательный | Удалить пустые записи из выходного массива. |
| `max_splits` | `Real` | Необязательный | Максимальное количество разрешенных делений. |

Подсказка имён компилятора — `string_split(str,delim,[remove_empty],[max_splits])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function splits string into an ordered list of substrings by searching for the delimiter, puts these substrings into an array, and returns the array.

`str` — The input string.

`delimiter` — The delimiter string to search for.

`remove_empty` — Removes empty entries from the output array.

`max_splits` — The maximum number of splits that are allowed.

</details>

**Особенности применения**

- Строка деления — это граница (либо один символ, либо ряд символов), которая вызывает раскол строки.
- Например, если струна "Это строчка", то ее можно разделить на один космический символ " в качестве ограничителя".
- Сама демаркатор никогда не включается в соответствующие строки.

[Карточка темы](../Темы/Strings.md#p-dddd2ac6efc1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_split.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_split.htm)

## string_split_ext

`string_split_ext(str, delimiter_array, [remove_empty], [max_splits])` → `Array[String]`

**Статус** — Pure=`true`.

Эта функция разделяет строки на список заказанных подстроек, исследуя из множества делимитаторов, помещает эти подстрочные элементы в массив и возвращает массив.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `delimiter_array` | `Array[String]` | Обязательный | Целый ряд демаркирующих струн для поиска. |
| `remove_empty` | `Bool` | Необязательный | Удалить пустые записи из выходного массива. |
| `max_splits` | `Real` | Необязательный | Максимальное количество разрешенных делений. |

Подсказка имён компилятора — `string_split_ext(str,delim_array,[remove_empty],[max_splits])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function splits string into an ordered list of substrings by searching from an array of delimiters, puts these substrings into an array, and returns the array.

`str` — The input string.

`delimiter_array` — An array of delimiter strings to search for.

`remove_empty` — Removes empty entries from the output array.

`max_splits` — The maximum number of splits that are allowed.

</details>

**Особенности применения**

- Диаметр ограждающего устройства содержит все возможные значения, при которых строчка разделена.

[Карточка темы](../Темы/Strings.md#p-33a9d5910948) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_split_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_split_ext.htm)

## string_starts_with

`string_starts_with(str, substr)` → `Bool`

**Статус** — Pure=`true`.

Эта функция определяет, начинается ли строка с символов указанной строки, возвращая соответственно true или false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `substr` | `String` | Обязательный | Строка, которую нужно проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function determines whether a string begins with the characters of a specified string, returning true or false as appropriate.

`str` — The input string.

`substr` — The string to check against.

</details>

[Карточка темы](../Темы/Strings.md#p-3bc8848b16bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_starts_with.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_starts_with.htm)

## string_trim

`string_trim(str, [substrs])` → `String`

**Статус** — Pure=`true`.

Эта функция удаляет белое пространство с обоих концов строки и возвращает новую строку без изменения оригинальной строки. Вы можете предоставить набор строк для обработки, если вы хотите удалить что-то, кроме белых.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `substrs` | `Array[String]` | Необязательный | Интервал струн, которые будут использоваться во время обрезки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes whitespace from both ends of a string and returns a new string, without modifying the original string. You can optionally provide an array of strings to be used for trimming if you want to remove something other than whitespaces.

`str` — The input string.

`substrs` — An array of strings to be used during trimming.

</details>

**Особенности применения**

- Следующие символы являются белыми буквами: пространство ("", вкладка ("t"), возврат к перевозке ("r"), новая строка ("n"), форма питания ("f") и вертикальная вкладка ("v"). См. White-Space Carmes for the situation, включая Unicode prices.
- Проходя через ряд струн в качестве второго аргумента (подстрока) функции удаляет любую из этих подстрок в начале и конце строки, вместо белого пространства.

[Карточка темы](../Темы/Strings.md#p-05da8083157f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_trim.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_trim.htm)

## string_trim_end

`string_trim_end(str, [substrs])` → `String`

**Статус** — Pure=`true`.

Эта функция удаляет белое пространство из конца строки (справа). Вы можете предоставить набор строк для обработки, если вы хотите удалить что-то, кроме белого пространства.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `substrs` | `Array[String]` | Необязательный | Интервал струн, которые будут использоваться во время обрезки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes whitespace from the end of a string (right). You can optionally provide an array of strings to be used for trimming if you want to remove something other than whitespace.

`str` — The input string.

`substrs` — An array of strings to be used during trimming.

</details>

**Особенности применения**

- Следующие символы являются белыми буквами: пространство ("", вкладка ("t"), возврат к перевозке ("r"), новая строка ("n"), форма питания ("f") и вертикальная вкладка ("v"). См. White-Space Carmes for the situation, включая Unicode prices.
- Проходя через ряд струн в качестве второго аргумента (подстрока) функции удаляет любую из этих подстрок в конце строки, вместо белого пространства.
- Это удаляет слово "любовь" из конца строки. "любовь" появляется дважды в конце и удаляется оба раза.

[Карточка темы](../Темы/Strings.md#p-4db3f4ac1ee7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_trim_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_trim_end.htm)

## string_trim_start

`string_trim_start(str, [substrs])` → `String`

**Статус** — Pure=`true`.

Эта функция удаляет белое пространство от начала строки (слева). Вы можете предоставить набор строк для обработки, если вы хотите удалить что-то, кроме белого пространства.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `str` | `String` | Обязательный | Вводная строка. |
| `substrs` | `Array[String]` | Необязательный | Интервал струн, которые будут использоваться во время обрезки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes whitespace from the beginning of a string (left). You can optionally provide an array of strings to be used for trimming if you want to remove something other than whitespace.

`str` — The input string.

`substrs` — An array of strings to be used during trimming.

</details>

**Особенности применения**

- Следующие символы являются белыми буквами: пространство ("", вкладка ("t"), возврат к перевозке ("r"), новая строка ("n"), форма питания ("f") и вертикальная вкладка ("v"). См. White-Space Carmes for the situation, включая Unicode prices.
- Проходя через ряд струн как второй аргумент (подстрока) функции удаляет любую из этих подстрок в начале строки, вместо белого пространства.
- Это удаляет слово "это" из начала строки. "Это" появляется дважды в начале и удаляется оба раза.

[Карточка темы](../Темы/Strings.md#p-ed341732d998) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_trim_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_trim_start.htm)

## string_upper

`string_upper(string)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно заставить строку содержать только верхние символы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Строка, чтобы перейти в верхний ящик. |

Подсказка имён компилятора — `string_upper(str)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can force a string to contain only uppercase characters.

`string` — The string to convert to uppercase.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция позволяет обнаружить только 26 букв английского алфавита из A - Z.

[Карточка темы](../Темы/Strings.md#p-864b3041937e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_upper.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_upper.htm)

## string_width

`string_width(string)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает ширину (в пикселях) входящей строки с учетом любых разрывов строк, которые могут быть в тексте.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Струна, которая измеряет ширину. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the width (in pixels) of the input string, taking into account any line breaks the text may have.

`string` — The string to measure the width of.

</details>

[Карточка темы](../Темы/Strings.md#p-c19ec32f0617) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_width.htm)

## string_width_ext

`string_width_ext(string, sep, w)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает максимальную ширину (в пикселях) входной строки с учетом расстояния линии и ширины разрыва линии (что определяется как число пикселей, которые струна может занимать до вставки линии). Разделение и ширина могут быть установлены на -1 для установления интервала по умолчанию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `string` | `String` | Обязательный | Струна, которая измеряет ширину. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста, как если бы была нарисована строка. |
| `w` | `Real` | Обязательный | Максимальная ширина (в пикселях) строки перед разрывом строки, как если бы она была нарисована. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the maximum width (in pixels) of the input string, taking into account the line separation and line break width (which is defined as the number of pixels that the string can occupy before a line break is inserted). Separation and width can be set to -1 to get the default spacing.

`string` — The string to measure the width of.

`sep` — The distance in pixels between lines of text as if the string was being drawn.

`w` — The maximum width (in pixels) of the string before a line break as if the string was bring drawn.

</details>

[Карточка темы](../Темы/Strings.md#p-4589609a9ca8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_width_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_width_ext.htm)
