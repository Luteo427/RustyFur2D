# Strings

[Все разделы](../Темы.md)

<a id="p-812042b49061"></a>

## Strings

Когда вы хотите использовать текст в игре, для диалога, меню или просто отладка, используйте строки.

Разделы страницы — String Basics, Escape Characters, Multi-Line String Literal, Template Strings, toString() Method, Function Reference, Creating Strings, Character Code, Searching and Information, Manipulating Strings, Drawing-Related, Iteration, Data Type, Methods, Related functions.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| \n | — | Новая линия |
| \r | — | Возвращение (0x0d) |
| \b | — | Заднее пространство (0x08) |
| \f | — | Форма корма (0x0c) |
| \t | — | Горизонтальная вкладка (0x09) |
| \v | — | Вертикальная вкладка (0x0b) |
| \\ | — | Сама реанимация (0x5c) |
| \a | — | Тревога (0x07) |
| \u[Hex Digits] | — | Вставить символ Unicode |
| \x[Hex Digits] | — | Вставить буквальный символ |
| \[Octal Digits] | — | Вставить октальский символ Unicode |

В GML текст создан как строчка, которая может храниться в переменной. "Строка" означает "струну символов", которая составляет ваш текст.

У GameMaker есть полный набор функций, которые позволяют вам манипулировать Стрингами различными способами, включая вложение одной строки в другую, копирование строк и способность обрабатывать Стринги для цифр или букв, которые они содержат.

Также у него есть более совершенные функции для работы со струнами, включая зачистку, разделение на массив, конктацию из массива и итерацию над символами.

ПРИМЕЧАНИЕ Единые цитаты " не принимаются".

ПРИМЕЧАНИЕ: Вы не можете разделить строки на несколько строк в вашем коде и ожидать, что GameMaker сделает ее так, как если бы разрывы строк были новенькими, однако вы можете сделать это с помощью литерального идентификатора строки @ перед знаком стартовой кавычки вашей строки, как объясняется ниже.

ПРИМЕЧАНИЕ Подача в поддержку формы Стрингса, вертикальная вкладка и т.д., но это не означает, что перевод имеет значение, и при рисовании строк эти символы могут быть проигнорированы.

Для замены недостающих глифов, которые могут быть у вас в указанном шрифте при записи на рисунке, используется символ Unicode 9647 ( ). Если у вашего шрифта нет, например, символа °, то написание 90° фактически произведет 90.

ТИП-разведчики автоматически преобразуются в строку, когда они передаются на одну из вышеупомянутых функций, без необходимости отводить функцию браузера.

В GameMaker, позиции струн начинаются на 1 (что означает, что они основаны на одном), по сравнению с другими типами данных в GameMaker, которые все являются нулевыми (начинающимися с 0). Таким образом, первый символ в строки имеет положение 1, второй символ - 2 и так далее.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/Strings.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/Strings.htm)

<a id="p-0af352f8dbf5"></a>

## ansi_char

Эта функция возвращает строку, содержащую символ с неочищенным значением BYTE. Эта функция не будет и не должна быть отображаться, но она будет сохранена правильно для использования на диске для кодирования.

[Сигнатура и параметры ansi_char](../API/Strings.md#ansi_char)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/ansi_char.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/ansi_char.htm)

<a id="p-4d56bc1bb7e4"></a>

## chr

Эта функция возвращает строку, содержащую символ, который относится к входящему коду Unicode для показа. Этот символ зависит от текущей страницы, на которой нарисованы шрифты, и если шрифт не установлен, то он будет использовать страницу кода по умолчанию для машины.

[Сигнатура и параметры chr](../API/Strings.md#chr)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/chr.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/chr.htm)

<a id="p-857e394ed337"></a>

## clipboard_get_text

Эта функция возвращает строку текста, содержащегося в буфере обмена. Если текст не хранится, она возвращает пустую строку ".

[Сигнатура и параметры clipboard_get_text](../API/Strings.md#clipboard_get_text)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/clipboard_get_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/clipboard_get_text.htm)

<a id="p-54896dab3ad7"></a>

## clipboard_has_text

Эта функция возвращает true, если буфер обмена содержит текст или false, если нет.

[Сигнатура и параметры clipboard_has_text](../API/Strings.md#clipboard_has_text)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/clipboard_has_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/clipboard_has_text.htm)

<a id="p-60d0d3c5172b"></a>

## clipboard_set_text

Эта функция устанавливает буфер обмена для удержания определенной строки. Вы можете установить его в пустую строку ", чтобы эффективно очистить буфер обмена текста.

[Сигнатура и параметры clipboard_set_text](../API/Strings.md#clipboard_set_text)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/clipboard_set_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/clipboard_set_text.htm)

<a id="p-7ec64a0b1495"></a>

## ord

Эта функция берет одну введённую строку символа и возвращает значение Unicode (UTF-8) для этого символа. Обратите внимание, что при использовании функции keyboard_check* вводная строчка может быть только одним символом в длину и может быть только числом от 0 до 9 или капитализированным римским символом от A до Z.

[Сигнатура и параметры ord](../API/Strings.md#ord)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/ord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/ord.htm)

<a id="p-5a1c735fad57"></a>

## show_debug_message_ext

Эта функция показывает сообщение о отладке в Window и Debug Overlay в режиме работы.

[Сигнатура и параметры show_debug_message_ext](../API/Strings.md#show_debug_message_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/show_debug_message_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/show_debug_message_ext.htm)

<a id="p-9eb7f331f3cd"></a>

## string

Эта функция создает новую строку из различных типов данных.

[Сигнатура и параметры string](../API/Strings.md#string)

Разделы страницы — Conversion From Non-String Types, Format String.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string.htm)

<a id="p-499b6e2930cd"></a>

## string_byte_at

Возвращает значение неочищенного байта в качестве реального значения в данном положении в данной строке.

[Сигнатура и параметры string_byte_at](../API/Strings.md#string_byte_at)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_byte_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_byte_at.htm)

<a id="p-9d1cebc6133f"></a>

## string_byte_length

Эта функция возвращает число байтов в строке. В связи с их сохранением как UTF8, это не будет равно числу символов в строке.

[Сигнатура и параметры string_byte_length](../API/Strings.md#string_byte_length)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_byte_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_byte_length.htm)

<a id="p-bb72869aab91"></a>

## string_char_at

Вы можете использовать эту функцию для возврата конкретного символа в определенном положении в строке, с индексом, начинающимся с 1 первого символа. Если не найден символ или строка короче указанного индекса, то возвращается пустая строка "", однако если указанный индекс равен 0 или меньше 0, то возвращается первый символ строки.

[Сигнатура и параметры string_char_at](../API/Strings.md#string_char_at)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_char_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_char_at.htm)

<a id="p-55032cf28ac6"></a>

## string_concat

Эта функция конкретизирует (присоединяется) струнные представления всех аргументов, которые передаются ей, и возвращает результат как новую строки.

[Сигнатура и параметры string_concat](../API/Strings.md#string_concat)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| value1 | Any | Первое значение, которое нужно для конконцентрации |
| [, value2, ... max_val] | Any | Дополнительные значения для конкатации |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_concat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_concat.htm)

<a id="p-2d46ebc25490"></a>

## string_concat_ext

Эта функция конкретизирует (присоединение вместе) рамные представления всех элементов в данном массиве, и возвращает результат как новую строки.

[Сигнатура и параметры string_concat_ext](../API/Strings.md#string_concat_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_concat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_concat_ext.htm)

<a id="p-05bb88081642"></a>

## string_copy

С помощью функции можно легко выбрать несколько символов внутри строки для копирования в другой. Первый символ в строке всегда индексируется как 1, а не 0, как вы можете ожидать, так что для копирования (например) первых пяти символов строки у вас будет string_copy(str, 1, 5).

[Сигнатура и параметры string_copy](../API/Strings.md#string_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_copy.htm)

<a id="p-101ef08b06ae"></a>

## string_count

Эта функция возвращает количество раз, когда заданная подстрока появляется в конкретной строке. Таким образом вы можете проверить, сколько раз одна буква или фраза повторяется в разделе сохраненного текста.

[Сигнатура и параметры string_count](../API/Strings.md#string_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_count.htm)

<a id="p-da8387087a30"></a>

## string_delete

Эта функция используется для удаления части данной строки. Вы поставляете входную строку, исходное положение в этой строке для удаления символов из (индекс начинается на 1) и число символов для удаления.

[Сигнатура и параметры string_delete](../API/Strings.md#string_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_delete.htm)

<a id="p-528eae2eb3f2"></a>

## string_digits

Вы можете использовать эту функцию, чтобы обработать определенную строчку и получить любые числа из нее. Например, скажите, что у вас есть этот текст - "Мне 81 год".

[Сигнатура и параметры string_digits](../API/Strings.md#string_digits)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_digits.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_digits.htm)

<a id="p-db1343cb5619"></a>

## string_ends_with

Эта функция проверяет, если строчка заканчивается данной подстрокой. Она возвращает true, если это так, или false, если нет.

[Сигнатура и параметры string_ends_with](../API/Strings.md#string_ends_with)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_ends_with.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_ends_with.htm)

<a id="p-5774758fbbce"></a>

## string_ext

Эта функция создает новую строку, позволяющую вам вставить позиционеры в основной "форматной строки" и указать массив, содержащий значения, которые должны быть вставлены в эти площадки.

[Сигнатура и параметры string_ext](../API/Strings.md#string_ext)

Разделы страницы — Format String.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_ext.htm)

<a id="p-5a6f00655513"></a>

## string_foreach

Функция выполняет функцию обратной связи на всех символах данной строки.

[Сигнатура и параметры string_foreach](../API/Strings.md#string_foreach)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_foreach.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_foreach.htm)

<a id="p-9359d494f21c"></a>

## string_format

Эта функция преобразует число плавающей точки в строку, где вы можете указать, сколько цифр видно с каждой стороны десятичной дроби.

[Сигнатура и параметры string_format](../API/Strings.md#string_format)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_format.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_format.htm)

<a id="p-03ed35d6812a"></a>

## string_hash_to_newline

Эта функция возвращает строку, где символ "#" был преобразован в новую строку. Таким образом, строки, оформленные следующим образом:

[Сигнатура и параметры string_hash_to_newline](../API/Strings.md#string_hash_to_newline)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_hash_to_newline.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_hash_to_newline.htm)

<a id="p-96df6021aea1"></a>

## string_height

Эта функция возвращает высоту (в пикселях) входной строки с учетом разделения линии и любых разрывов строк, которые может иметь текст. Она очень удобна для расчета расстояния между текстовыми элементами на основе самой высокой из букв, составляющих строку, как она будет нарисована на draw_text() с использованием нынешнего определенного шрифта.

[Сигнатура и параметры string_height](../API/Strings.md#string_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_height.htm)

<a id="p-20be57f6ce84"></a>

## string_height_ext

Эта функция возвращает высоту (в пикселях) входной строки с учетом разделения линии и ширины разрыва линии (которая определяется как число пикселей, которые струна может занимать перед вставкой линии). Она очень удобна для расчета расстояния между текстовыми элементами на основе самой высокой из букв, составляющих строки, а также фактической длины строки, когда она будет распределена по нескольким линиям, как она будет нарисована на draw_text_ext() с использованием нынешнего определенного шрифта.

[Сигнатура и параметры string_height_ext](../API/Strings.md#string_height_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_height_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_height_ext.htm)

<a id="p-bd3d975c54c4"></a>

## string_insert

С помощью функции можно создать новую строки, состоящую из двух строк, где один был вставлен в другое в заданном положении. Например, может быть полезно добавить имя пользователя в предопределенный текст и таким образом заставить игрок вашей игры чувствовать себя более вовлеченным в действие.

[Сигнатура и параметры string_insert](../API/Strings.md#string_insert)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_insert.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_insert.htm)

<a id="p-40ba44060c48"></a>

## string_join

Эта функция соединяет в себе рамки всех аргументов, которые передаются ей, вставив данное "ограничившее" между каждым аргументом. Функция возвращает соединенную строки.

[Сигнатура и параметры string_join](../API/Strings.md#string_join)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| delimiter | String | Строка, которая вставит между значениями |
| value1 | Any | Первое значение, которое мы присоединимся |
| [, value2, ... max_val] | Any | Другие ценности, которые должны быть использованы |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_join.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_join.htm)

<a id="p-f15d597d384b"></a>

## string_join_ext

Эта функция соединяет строку изображения всех значений в данном массиве (или части массива), вставив данное "ограничитель" между каждым значением. Функция возвращает соединенную строчку.

[Сигнатура и параметры string_join_ext](../API/Strings.md#string_join_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_join_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_join_ext.htm)

<a id="p-6f5ca0833d05"></a>

## string_last_pos

Данная функция возвращает положение персонажа объект-образца подстроки в строку, ищущая от конца строки до начала (так что обратное значение string_pos(). Функция возвратит 0, если строка поиска не найдена, или положение первого символа строки поиска, если она есть.

[Сигнатура и параметры string_last_pos](../API/Strings.md#string_last_pos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_last_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_last_pos.htm)

<a id="p-5a8f31b0cbe1"></a>

## string_last_pos_ext

Данная функция возвращает положение символа объект-образца в строке, поиск назад через строку из позиции, указанной как исходное положение. Функция возвращает 0, если строчка поиска не найдена, или положение первого символа строки поиска, если она есть.

[Сигнатура и параметры string_last_pos_ext](../API/Strings.md#string_last_pos_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_last_pos_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_last_pos_ext.htm)

<a id="p-c69441b15f49"></a>

## string_length

Функция возвращает число символов, составляющих определенную строку. Она может быть полезной для вещей, например, когда нужно ограничить длину символа в заказе текста (например: сквозить имя игрока до 10 знаков).

[Сигнатура и параметры string_length](../API/Strings.md#string_length)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_length.htm)

<a id="p-99a5fa8a1fcb"></a>

## string_letters

С помощью функции можно удалить все символы, которые не отнесены к категории букв. Это удобно для предотвращения включения людей в нежелательные символы в текстовую запись (например, вход в "#" для взлома новой строки).

[Сигнатура и параметры string_letters](../API/Strings.md#string_letters)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_letters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_letters.htm)

<a id="p-484f1f482423"></a>

## string_lettersdigits

Эта функция возвращает копию данной строки, но ее буквы и цифры удаляются, что означает, что она может быть использована для удаления любых нежелательных символов (например, «# » или « « », или « »?

[Сигнатура и параметры string_lettersdigits](../API/Strings.md#string_lettersdigits)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_lettersdigits.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_lettersdigits.htm)

<a id="p-234e8067ff0d"></a>

## string_lower

С помощью функции можно заставить строку содержать только нижние символы.

[Сигнатура и параметры string_lower](../API/Strings.md#string_lower)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_lower.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_lower.htm)

<a id="p-1c369c905a0a"></a>

## string_ord_at

Вы можете использовать эту функцию для возврата конкретного кода символов в определенном положении в строке, с индексом, начинающимся с 1 для первого символа. Если не найден символ или строка короче значения, данного индексу, -1 возвращается.

[Сигнатура и параметры string_ord_at](../API/Strings.md#string_ord_at)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_ord_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_ord_at.htm)

<a id="p-9fd25afe0e6f"></a>

## string_pos

Эта функция возвращает положение объекта в подстроке, поиск с самого начала строки (для поиска с конца, использование функции string_last_pos()). Функция возвращает 0, если она не найдена вообще, или положение первого символа подструктуры, если она найдена.

[Сигнатура и параметры string_pos](../API/Strings.md#string_pos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_pos.htm)

<a id="p-67a358c3963f"></a>

## string_pos_ext

Данная функция возвращает положение символа объект-образца в строке, поиск вперёд через строку из исходного положения. Функция возвращает 0, если поисковая строчка не найдена, или положение первого символа строки поиска, если она есть.

[Сигнатура и параметры string_pos_ext](../API/Strings.md#string_pos_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_pos_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_pos_ext.htm)

<a id="p-e7bb9f3b42e5"></a>

## string_repeat

Эта функция просто возвращает ту же строки, повторяемую в определенном числе раз над собой.

[Сигнатура и параметры string_repeat](../API/Strings.md#string_repeat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_repeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_repeat.htm)

<a id="p-7fe4dbf0a444"></a>

## string_replace

Вы можете использовать эту функцию, чтобы обработать строку в поисках конкретной подстроки, которая затем может быть заменена новой строкой, которую вы указали. Это заменит только одно событие, чтобы заменить все из них используя string_replace_all.

[Сигнатура и параметры string_replace](../API/Strings.md#string_replace)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_replace.htm)

<a id="p-245d7551612f"></a>

## string_replace_all

Вы можете использовать эту функцию для обработки строк в поисках конкретных подстроек, которые затем могут быть заменены новой строки, которую вы указали во всех местах, где они происходят.

[Сигнатура и параметры string_replace_all](../API/Strings.md#string_replace_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_replace_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_replace_all.htm)

<a id="p-b4a4603f0f9d"></a>

## string_set_byte_at

Эта функция устанавливает байт непосредственно в строке (на основе формата UTF-8) и возвращает копию строки с изменениями.

[Сигнатура и параметры string_set_byte_at](../API/Strings.md#string_set_byte_at)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_set_byte_at.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_set_byte_at.htm)

<a id="p-dddd2ac6efc1"></a>

## string_split

Эта функция разделяет строки на отдельные строки с использованием данного ограждающего устройства. Разделенные строки возвращаются в новом массиве.

[Сигнатура и параметры string_split](../API/Strings.md#string_split)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_split.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_split.htm)

<a id="p-33a9d5910948"></a>

## string_split_ext

Эта функция разбивает строки на отдельные строки с использованием любого из детерминаторов в массиве. Вытекающие строки возвращаются в новый массив.

[Сигнатура и параметры string_split_ext](../API/Strings.md#string_split_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_split_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_split_ext.htm)

<a id="p-3bc8848b16bb"></a>

## string_starts_with

Эта функция проверяет, если строчка начинается с данной подстроки. Она возвращает true, если это так, или false, если нет.

[Сигнатура и параметры string_starts_with](../API/Strings.md#string_starts_with)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_starts_with.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_starts_with.htm)

<a id="p-05da8083157f"></a>

## string_trim

Эта функция возвращает новую строку, и все ведущие и ведущие символы удалены.

[Сигнатура и параметры string_trim](../API/Strings.md#string_trim)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_trim.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_trim.htm)

<a id="p-4db3f4ac1ee7"></a>

## string_trim_end

Эта функция возвращает новую строку, и все следящие за ней символы удалены (т.е. с правой стороны строки).

[Сигнатура и параметры string_trim_end](../API/Strings.md#string_trim_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_trim_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_trim_end.htm)

<a id="p-ed341732d998"></a>

## string_trim_start

Эта функция возвращает новую строку, и все ведущие символы удалены (т.е. слева от строки).

[Сигнатура и параметры string_trim_start](../API/Strings.md#string_trim_start)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_trim_start.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_trim_start.htm)

<a id="p-864b3041937e"></a>

## string_upper

С помощью функции можно заставить строку содержать только верхние символы.

[Сигнатура и параметры string_upper](../API/Strings.md#string_upper)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_upper.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_upper.htm)

<a id="p-c19ec32f0617"></a>

## string_width

Эта функция возвращает ширину (в пикселях) входной строки с учетом любых разрывов строк, которые может иметь текст. Она очень удобна для расчета расстояний между текстовыми элементами на основе общей ширины букв, составляющих строку, как она будет нарисована на draw_text() с использованием нынешнего определенного шрифта.

[Сигнатура и параметры string_width](../API/Strings.md#string_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_width.htm)

<a id="p-4589609a9ca8"></a>

## string_width_ext

Эта функция возвращает максимальную ширину (в пикселях) входной строки с учетом разделения линии и ширины разрыва линии (что определяется как число пикселей, которые струна может занимать перед вставкой линии). Она очень удобна для расчета расстояний между текстовыми элементами на основе максимальной ширины строки, которая разделена на несколько линий, так как она будет нарисована на draw_text_ext() с использованием нынешнего определенного шрифта.

[Сигнатура и параметры string_width_ext](../API/Strings.md#string_width_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Strings/string_width_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Strings/string_width_ext.htm)
