# Color

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Color.xml)

Цвет, представленный в формате RGBA.

Цвет, представленный в формате RGBA компонентами красного (`r`), зеленого (`g`), синего (`b`) и альфа-канала (`a`). Каждый компонент представляет собой 32-битное значение с плавающей запятой, обычно в диапазоне от `0.0` до `1.0`. Некоторые свойства (например, `CanvasItem.modulate`) могут поддерживать значения больше `1.0` для слишком ярких цветов или цветов HDR (High Dynamic Range).
Цвета могут быть созданы несколькими способами: с помощью различных конструкторов [Color](type-Color.md), с помощью статических методов, таких как `from_hsv`, и с помощью имени из набора стандартизированных цветов, основанных на [названиях цветов X11](https://en.wikipedia.org/wiki/X11_color_names) с добавлением `TRANSPARENT`.
[Шпаргалка по цветовым константам](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/color_constants.png)
Хотя [Color](type-Color.md) может использоваться для хранения значений любой кодировки, Godot ожидает, что свойства красного (`r`), зеленого (`g`) и синего (`b`) из [Color](type-Color.md) будут закодированы с использованием [нелинейной функции преобразования sRGB](https://en.wikipedia.org/wiki/SRGB#Transfer_function_(%22gamma%22)), если не указано иное. Эта цветовая кодировка используется многими традиционными инструментами для работы с графикой и веб-контентом, что упрощает сопоставление цветов между Godot и этими инструментами. Godot использует [Rec. Основные цвета ITU-R BT.709](https://en.wikipedia.org/wiki/Rec._709), используемые стандартом sRGB.
Все физические расчеты, такие как расчеты освещения, и преобразования колориметрии, такие как `get_luminance`, должны выполняться над линейно закодированными значениями для получения корректных результатов. При выполнении этих расчетов преобразуйте [Color](type-Color.md) в линейное кодирование и обратно, используя `srgb_to_linear` и `linear_to_srgb`.
**Примечание:** В логическом контексте значение Color будет равно `false`, если оно равно `Color(0, 0, 0, 1)` (непрозрачный черный). В противном случае значение Color всегда будет равно `true`.
**Примечание:** В C# цветовые константы определены в статическом классе `Colors`, а не в `Color`. Кроме того, имена цветов используют синтаксис `PascalCase` вместо `UPPER_SNAKE_CASE`. Например, `Color.ALICE_BLUE` в GDScript соответствует `Colors.AliceBlue` в C#.

## Руководства

- [2D GD Paint Demo](https://godotengine.org/asset-library/asset/2768)
- [Tween Interpolation Demo](https://godotengine.org/asset-library/asset/2733)
- [GUI Drag And Drop Demo](https://godotengine.org/asset-library/asset/2767)

## Методы

<a id="entry-fbb25572dc09a6"></a>

### `blend(over: Color) → Color`

[color.h, строка 178](../source/core/338a6122d06ba4.html#f11)

Модификаторы `const`

Возвращает новый цвет, полученный в результате наложения этого цвета на заданный цвет. В программе рисования вы можете представить его как цвет `over`, нарисованный поверх этого цвета (включая альфу).



```gdscript
var bg = Color(0.0, 1.0, 0.0, 0.5) # Зеленый с альфа 50%
var fg = Color(1.0, 0.0, 0.0, 0.5) # Красный с альфой 50%
var blended_color = bg.blend(fg) # Коричневый с альфа 75%
```




```csharp
var bg = new Color(0.0f, 1.0f, 0.0f, 0.5f); // Зеленый с альфа 50%
var fg = new Color(1.0f, 0.0f, 0.0f, 0.5f); // Красный с альфой 50%
Color blendedColor = bg.Blend(fg); // Коричневый с альфа 75%
```

<a id="entry-b0998798615aa8"></a>

### `clamp(min: Color = Color(0, 0, 0, 0), max: Color = Color(1, 1, 1, 1)) → Color`

[color.cpp, строка 270](../source/core/3daced7fcd2656.html#f16)

Модификаторы `const`

Возвращает новый цвет со всеми компонентами, зажатыми между компонентами `min` и `max`, путем запуска `@GlobalScope.clamp` для каждого компонента.

<a id="entry-ce3a03eedda188"></a>

### `darkened(amount: float) → Color`

[color.h, строка 119](../source/core/338a6122d06ba4.html#f8)

Модификаторы `const`

Возвращает новый цвет, полученный в результате затемнения этого цвета на указанное `amount` (соотношение от 0,0 до 1,0). См. также `lightened`.



```gdscript
var green = Color(0.0, 1.0, 0.0)
var darkgreen = green.darkened(0.2) # на 20% темнее обычного зеленого
```




```csharp
var green = new Color(0.0f, 1.0f, 0.0f);
Color darkgreen = green.Darkened(0.2f); // на 20% темнее обычного зеленого
```

<a id="entry-da985d305cb23c"></a>

### `from_hsv(h: float, s: float, v: float, alpha: float = 1.0) → Color`

[color.cpp, строка 458](../source/core/3daced7fcd2656.html#f32)

Модификаторы `static`

Создает цвет из [профиля HSV](https://en.wikipedia.org/wiki/HSL_and_HSV). Оттенок (`h`), насыщенность (`s`) и значение (`v`) обычно находятся в диапазоне от 0,0 до 1,0.



```gdscript
var color = Color.from_hsv(0.58, 0.5, 0.79, 0.8)
```




```csharp
var color = Color.FromHsv(0.58f, 0.5f, 0.79f, 0.8f);
```

<a id="entry-a4557d39c930e0"></a>

### `from_ok_hsl(h: float, s: float, l: float, alpha: float = 1.0) → Color`

[color.cpp, строка 486](../source/core/3daced7fcd2656.html#f36)

Модификаторы `static`

Создает цвет из [OK HSL-профиля](https://bottosson.github.io/posts/colorpicker/). Оттенок (`h`), насыщенность (`s`) и яркость (`l`) обычно находятся в диапазоне от 0,0 до 1,0.



```gdscript
var color = Color.from_ok_hsl(0.58, 0.5, 0.79, 0.8)
```




```csharp
var color = Color.FromOkHsl(0.58f, 0.5f, 0.79f, 0.8f);
```

<a id="entry-dfb4a13b04efcd"></a>

### `from_rgba8(r8: int, g8: int, b8: int, a8: int = 255) → Color`

[color.cpp, строка 478](../source/core/3daced7fcd2656.html#f34)

Модификаторы `static`

Возвращает [Color](type-Color.md), составленный из красного (`r8`), зеленого (`g8`), синего (`b8`) и, необязательно, альфа (`a8`) целочисленных каналов, каждый из которых делится на `255.0` для получения окончательного значения.


```
var red = Color.from_rgba8(255, 0, 0)             # Тоже что и Color(1, 0, 0).
var dark_blue = Color.from_rgba8(0, 0, 51)        # Тоже что и Color(0, 0, 0.2).
var my_color = Color.from_rgba8(306, 255, 0, 102) # Тоже что и Color(1.2, 1, 0, 0.4).
```


**Примечание:** Из-за более низкой точности `from_rgba8` по сравнению со стандартным конструктором [Color](type-Color.md), цвет, созданный с помощью `from_rgba8`, как правило, не будет равен тому же цвету, созданному с помощью стандартного конструктора [Color](type-Color.md). Используйте `is_equal_approx` для сравнений, чтобы избежать проблем с ошибкой точности с плавающей точкой.

<a id="entry-66256c32a76db6"></a>

### `from_rgbe9995(rgbe: int) → Color`

[color.cpp, строка 464](../source/core/3daced7fcd2656.html#f33)

Модификаторы `static`

Декодирует [Color](type-Color.md) из целого числа формата RGBE9995. См. `Image.FORMAT_RGBE9995`.

<a id="entry-d95bdb543e3284"></a>

### `from_string(str: String, default: Color) → Color`

[color.cpp, строка 450](../source/core/3daced7fcd2656.html#f31)

Модификаторы `static`

Создает [Color](type-Color.md) из заданной строки, которая может быть либо кодом цвета HTML, либо именованным цветом (без учета регистра). Возвращает `default`, если цвет не может быть выведен из строки.
Если вы хотите создать цвет из String в константном выражении, используйте вместо этого эквивалентный конструктор (т. е. `Color("color string")`).

<a id="entry-b6e23b4d017a0c"></a>

### `get_luminance() → float`

[color.h, строка 106](../source/core/338a6122d06ba4.html#f6)

Модификаторы `const`

Возвращает интенсивность цвета в виде значения от 0,0 до 1,0 (включительно). Это полезно при определении светлого или темного цвета. Цвета с яркостью меньше 0,5 обычно считаются темными.
**Примечание:** Метод `get_luminance` использует линейное кодирование для возврата точного значения относительной яркости. Если цвет использует нелинейное кодирование sRGB по умолчанию, сначала используйте `srgb_to_linear` для преобразования его в линейное кодирование.

<a id="entry-235378c3dc5fbb"></a>

### `hex(hex: int) → Color`

[color.cpp, строка 284](../source/core/3daced7fcd2656.html#f18)

Модификаторы `static` · keywords `from_rgba32`

Возвращает [Color](type-Color.md), связанный с предоставленным целым числом `hex` в 32-битном формате RGBA (8 бит на канал). Этот метод является обратным `to_rgba32`.
В GDScript и C# [int](type-int.md) лучше всего визуализировать с помощью шестнадцатеричной записи (префикс `"0x"`, что делает его `"0xRRGGBBAA"`).



```gdscript
var red = Color.hex(0xff0000ff)
var dark_cyan = Color.hex(0x008b8bff)
var my_color = Color.hex(0xbbefd2a4)
```




```csharp
var red = new Color(0xff0000ff);
var dark_cyan = new Color(0x008b8bff);
var my_color = new Color(0xbbefd2a4);
```



Если вы хотите использовать шестнадцатеричную запись в константном выражении, используйте вместо этого эквивалентный конструктор (т. е. `Color(0xRRGGBBAA)`).

<a id="entry-fea7ea3d596eff"></a>

### `hex64(hex: int) → Color`

[color.cpp, строка 296](../source/core/3daced7fcd2656.html#f19)

Модификаторы `static` · keywords `from_rgba64`

Возвращает [Color](type-Color.md), связанный с предоставленным целым числом `hex` в 64-битном формате RGBA (16 бит на канал). Этот метод является обратным `to_rgba64`.
В GDScript и C# [int](type-int.md) лучше всего визуализировать с помощью шестнадцатеричной записи (префикс `"0x"`, что делает его `"0xRRRRGGGGBBBBAAAA"`).

<a id="entry-6eaae2366d78a1"></a>

### `html(rgba: String) → Color`

[color.cpp, строка 331](../source/core/3daced7fcd2656.html#f23)

Модификаторы `static`

Возвращает новый цвет из `rgba`, шестнадцатеричной строки цвета HTML. `rgba` не чувствителен к регистру и может иметь префикс в виде знака решетки (`#`).
`rgba` должен быть допустимой трехзначной или шестизначной шестнадцатеричной строкой цвета и может содержать значение альфа-канала. Если `rgba` не содержит значение альфа-канала, применяется значение альфа-канала 1.0. Если `rgba` недопустим, возвращает пустой цвет.



```gdscript
var blue = Color.html("#0000ff") # синий — это Color(0.0, 0.0, 1.0, 1.0)
var green = Color.html("#0F0")   # зеленый — это Color(0.0, 1.0, 0.0, 1.0)
var col = Color.html("663399cc") # col — это Color(0.4, 0.2, 0.6, 0.8)
```




```csharp
var blue = Color.FromHtml("#0000ff"); // синий — это Color(0.0, 0.0, 1.0, 1.0)
var green = Color.FromHtml("#0F0");   // зеленый — это Color(0.0, 1.0, 0.0, 1.0)
var col = Color.FromHtml("663399cc"); // col — это Color(0.4, 0.2, 0.6, 0.8)
```

<a id="entry-290867fe479d68"></a>

### `html_is_valid(color: String) → bool`

[color.cpp, строка 372](../source/core/3daced7fcd2656.html#f24)

Модификаторы `static`

Возвращает `true`, если `color` является допустимой шестнадцатеричной строкой цвета HTML. Строка должна быть шестнадцатеричным значением (без учета регистра) из 3, 4, 6 или 8 цифр и может иметь префикс в виде знака решетки (`#`). Этот метод идентичен `String.is_valid_html_color`.



```gdscript
Color.html_is_valid("#55aaFF")   # Возвращает true
Color.html_is_valid("#55AAFF20") # Возвращает true
Color.html_is_valid("55AAFF")    # Возвращает true
Color.html_is_valid("#F2C")      # Возвращает true

Color.html_is_valid("#AABBC")    # Возвращает false
Color.html_is_valid("#55aaFF5")  # Возвращает false
```




```csharp
Color.HtmlIsValid("#55AAFF");   // Возвращает true
Color.HtmlIsValid("#55AAFF20"); // Возвращает true
Color.HtmlIsValid("55AAFF");    // Возвращает true
Color.HtmlIsValid("#F2C");      // Возвращает true

Color.HtmlIsValid("#AABBC");    // Возвращает false
Color.HtmlIsValid("#55aaFF5");  // Возвращает false
```

<a id="entry-b7b991a95b6bcb"></a>

### `inverted() → Color`

[color.cpp, строка 325](../source/core/3daced7fcd2656.html#f22)

Модификаторы `const`

Возвращает цвет с инвертированными компонентами `r`, `g` и `b`. (`(1 - r, 1 - g, 1 - b, a)`).



```gdscript
var black = Color.WHITE.inverted()
var color = Color(0.3, 0.4, 0.9)
var inverted_color = color.inverted() # Эквивалентно `Color(0.7, 0.6, 0.1)`
```




```csharp
var black = Colors.White.Inverted();
var color = new Color(0.3f, 0.4f, 0.9f);
Color invertedColor = color.Inverted(); // Эквивалентно `new Color(0.7f, 0.6f, 0.1f)`
```

<a id="entry-89d4a838407502"></a>

### `is_equal_approx(to: Color) → bool`

[color.cpp, строка 262](../source/core/3daced7fcd2656.html#f14)

Модификаторы `const`

Возвращает `true`, если этот цвет и `to` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-31708f5ca30a11"></a>

### `lerp(to: Color, weight: float) → Color`

[color.h, строка 110](../source/core/338a6122d06ba4.html#f7)

Модификаторы `const` · keywords `interpolate`

Возвращает линейную интерполяцию между компонентами этого цвета и компонентами `to`. Коэффициент интерполяции `weight` должен быть между 0,0 и 1,0 (включительно). См. также `@GlobalScope.lerp`.



```gdscript
var red = Color(1.0, 0.0, 0.0)
var aqua = Color(0.0, 1.0, 0.8)

red.lerp(aqua, 0.2) # Вернет Color(0.8, 0.2, 0.16)
red.lerp(aqua, 0.5) # Вернет Color(0.5, 0.5, 0.4)
red.lerp(aqua, 1.0) # Вернет Color(0.0, 1.0, 0.8)
```




```csharp
var red = new Color(1.0f, 0.0f, 0.0f);
var aqua = new Color(0.0f, 1.0f, 0.8f);

red.Lerp(aqua, 0.2f); // Вернет Color(0.8f, 0.2f, 0.16f)
red.Lerp(aqua, 0.5f); // Вернет Color(0.5f, 0.5f, 0.4f)
red.Lerp(aqua, 1.0f); // Вернет Color(0.0f, 1.0f, 0.8f)
```

<a id="entry-5e8908bfed7769"></a>

### `lightened(amount: float) → Color`

[color.h, строка 127](../source/core/338a6122d06ba4.html#f9)

Модификаторы `const`

Возвращает новый цвет, полученный в результате осветления этого цвета на указанное `amount`, которое должно быть отношением от 0,0 до 1,0. См. также `darkened`.



```gdscript
var green = Color(0.0, 1.0, 0.0)
var light_green = green.lightened(0.2) # На 20% светлее обычного зеленого
```




```csharp
var green = new Color(0.0f, 1.0f, 0.0f);
Color lightGreen = green.Lightened(0.2f); // На 20% светлее обычного зеленого
```

<a id="entry-8e23a7bf8491a5"></a>

### `linear_to_srgb() → Color`

[color.h, строка 199](../source/core/338a6122d06ba4.html#f13)

Модификаторы `const`

Возвращает копию цвета, закодированного с использованием [нелинейной функции преобразования sRGB](https://en.wikipedia.org/wiki/SRGB). Этот метод требует, чтобы исходный цвет использовал линейное кодирование. См. также `srgb_to_linear`, который выполняет обратную операцию.
**Примечание:** Альфа-канал цвета (`a`) не затрагивается. Альфа-канал всегда хранится с линейным кодированием, независимо от цветового пространства других цветовых каналов.

<a id="entry-b13964fee410e1"></a>

### `srgb_to_linear() → Color`

[color.h, строка 192](../source/core/338a6122d06ba4.html#f12)

Модификаторы `const`

Возвращает копию цвета, использующую линейное кодирование. Для этого метода требуется, чтобы исходный цвет был закодирован с использованием [нелинейной функции преобразования sRGB](https://en.wikipedia.org/wiki/SRGB). См. также `linear_to_srgb`, который выполняет обратную операцию.
**Примечание:** Альфа-канал цвета (`a`) не затрагивается. Альфа-канал всегда хранится с линейным кодированием, независимо от цветового пространства других цветовых каналов.

<a id="entry-d47c3ec00bf365"></a>

### `to_abgr32() → int`

[color.cpp, строка 52](../source/core/3daced7fcd2656.html#f1)

Модификаторы `const`

Возвращает цвет, преобразованный в 32-битное целое число в формате ABGR (каждый компонент — 8 бит). ABGR — это обратная версия формата RGBA по умолчанию.



```gdscript
var color = Color(1, 0.5, 0.2)
print(color.to_abgr32()) # Вернет 4281565439
```




```csharp
var color = new Color(1.0f, 0.5f, 0.2f);
GD.Print(color.ToAbgr32()); // Вернет 4281565439
```

<a id="entry-97a0d90a40fab2"></a>

### `to_abgr64() → int`

[color.cpp, строка 76](../source/core/3daced7fcd2656.html#f3)

Модификаторы `const`

Возвращает цвет, преобразованный в 64-битное целое число в формате ABGR (каждый компонент — 16 бит). ABGR — это обратная версия формата RGBA по умолчанию.



```gdscript
var color = Color(1, 0.5, 0.2)
print(color.to_abgr64()) # Вернет -225178692812801
```




```csharp
var color = new Color(1.0f, 0.5f, 0.2f);
GD.Print(color.ToAbgr64()); // Вернет -225178692812801
```

<a id="entry-f38553acc1cc73"></a>

### `to_argb32() → int`

[color.cpp, строка 40](../source/core/3daced7fcd2656.html#f0)

Модификаторы `const`

Возвращает цвет, преобразованный в 32-битное целое число в формате ARGB (каждый компонент — 8 бит). ARGB более совместим с DirectX.



```gdscript
var color = Color(1, 0.5, 0.2)
print(color.to_argb32()) # Вернет 4294934323
```




```csharp
var color = new Color(1.0f, 0.5f, 0.2f);
GD.Print(color.ToArgb32()); // Вернет 4294934323
```

<a id="entry-e440296125f444"></a>

### `to_argb64() → int`

[color.cpp, строка 88](../source/core/3daced7fcd2656.html#f4)

Модификаторы `const`

Возвращает цвет, преобразованный в 64-битное целое число в формате ARGB (каждый компонент — 16 бит). ARGB более совместим с DirectX.



```gdscript
var color = Color(1, 0.5, 0.2)
print(color.to_argb64()) # Вернет -2147470541
```




```csharp
var color = new Color(1.0f, 0.5f, 0.2f);
GD.Print(color.ToArgb64()); // Вернет -2147470541
```

<a id="entry-dad753ca9d2af1"></a>

### `to_html(with_alpha: bool = true) → String`

[color.cpp, строка 120](../source/core/3daced7fcd2656.html#f7)

Модификаторы `const`

Возвращает цвет, преобразованный в шестнадцатеричный цвет HTML [String](type-String.md) в формате RGBA, без префикса решетки (`#`). 
Установка `with_alpha` в `false` исключает альфа из шестнадцатеричной строки, используя формат RGB вместо формата RGBA.



```gdscript
var white = Color(1, 1, 1, 0.5)
var with_alpha = white.to_html() # Вернет "ffffff7f"
var without_alpha = white.to_html(false) # Вернет "ffffff"
```




```csharp
var white = new Color(1, 1, 1, 0.5f);
string withAlpha = white.ToHtml(); // Вернет "ffffff7f"
string withoutAlpha = white.ToHtml(false); // Вернет "ffffff"
```

<a id="entry-d5e73aa98c3e38"></a>

### `to_rgba32() → int`

[color.cpp, строка 64](../source/core/3daced7fcd2656.html#f2)

Модификаторы `const` · keywords `to_hex`

Возвращает цвет, преобразованный в 32-битное целое число в формате RGBA (каждый компонент — 8 бит). RGBA — формат Godot по умолчанию. Этот метод является обратным `hex`.



```gdscript
var color = Color(1, 0.5, 0.2)
print(color.to_rgba32()) # Вернет 4286526463
```




```csharp
var color = new Color(1, 0.5f, 0.2f);
GD.Print(color.ToRgba32()); // Вернет 4286526463
```

<a id="entry-6bf38d8e72b7eb"></a>

### `to_rgba64() → int`

[color.cpp, строка 100](../source/core/3daced7fcd2656.html#f5)

Модификаторы `const` · keywords `to_hex64`

Возвращает цвет, преобразованный в 64-битное целое число в формате RGBA (каждый компонент — 16 бит). RGBA — формат Godot по умолчанию. Этот метод является обратным `hex64`.



```gdscript
var color = Color(1, 0.5, 0.2)
print(color.to_rgba64()) # Вернет -140736629309441
```




```csharp
var color = new Color(1, 0.5f, 0.2f);
GD.Print(color.ToRgba64()); // Вернет -140736629309441
```

## Конструкторы

<a id="entry-8aa3611bd08a5d"></a>

### `Color() → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) по умолчанию из непрозрачного черного. Это то же самое, что и `BLACK`.
**Примечание:** В C# это создает [Color](type-Color.md) со всеми его компонентами, установленными на `0.0` (прозрачный черный).

<a id="entry-90b7c4e5edd41d"></a>

### `Color(from: Color, alpha: float) → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) из существующего цвета, при этом `a` устанавливается на заданное значение `alpha`.



```gdscript
var red = Color(Color.RED, 0.2) # 20% непрозрачного красного цвета.
```




```csharp
var red = new Color(Colors.Red, 0.2f); // 20% непрозрачного красного цвета.
```

<a id="entry-7018cf58e81e2d"></a>

### `Color(from: Color) → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) как копию заданного [Color](type-Color.md).

<a id="entry-8e0673e0af3aa0"></a>

### `Color(code: String) → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) либо из кода цвета HTML, либо из стандартизированного имени цвета. Поддерживаемые имена цветов совпадают с константами.

<a id="entry-991e64f6667b17"></a>

### `Color(code: String, alpha: float) → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) либо из кода цвета HTML, либо из стандартизированного имени цвета с `alpha` в диапазоне от 0,0 до 1,0. Поддерживаемые имена цветов совпадают с константами.

<a id="entry-b393f13af29914"></a>

### `Color(r: float, g: float, b: float) → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) из значений RGB, обычно в диапазоне от 0,0 до 1,0. `a` устанавливается в значение 1,0.



```gdscript
var color = Color(0.2, 1.0, 0.7) # Аналогично `Color.from_rgba8(51, 255, 178, 255)`
```




```csharp
var color = new Color(0.2f, 1.0f, 0.7f); // Аналогично `Color.from_rgba8(51, 255, 178, 255)`
```

<a id="entry-70e29785208fd5"></a>

### `Color(r: float, g: float, b: float, a: float) → Color`

[color.h, строка 251](../source/core/338a6122d06ba4.html#f29) · [color.h, строка 258](../source/core/338a6122d06ba4.html#f30) · [color.h, строка 264](../source/core/338a6122d06ba4.html#f31) · [color.h, строка 270](../source/core/338a6122d06ba4.html#f32) · [color.h, строка 274](../source/core/338a6122d06ba4.html#f33) · [color.h, строка 282](../source/core/338a6122d06ba4.html#f34) · [Color.cs, строка 589](../source/modules/233b1b7f12ce9a.html#f14) · [Color.cs, строка 606](../source/modules/233b1b7f12ce9a.html#f15) · [Color.cs, строка 619](../source/modules/233b1b7f12ce9a.html#f16) · [Color.cs, строка 635](../source/modules/233b1b7f12ce9a.html#f17) · [Color.cs, строка 656](../source/modules/233b1b7f12ce9a.html#f18) · [Color.cs, строка 675](../source/modules/233b1b7f12ce9a.html#f19)

Создает [Color](type-Color.md) из значений RGBA, обычно в диапазоне от 0,0 до 1,0.



```gdscript
var color = Color(0.2, 1.0, 0.7, 0.8) # Аналогично `Color.from_rgba8(51, 255, 178, 204)`
```




```csharp
var color = new Color(0.2f, 1.0f, 0.7f, 0.8f); // Аналогично `Color.from_rgba8(51, 255, 178, 204)`
```

## Операторы

<a id="entry-05dc2ed43f966f"></a>

### `operator !=(right: Color) → bool`

Возвращает `true`, если цвета не совсем равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-c3a72e4b0e1ba4"></a>

### `operator *(right: Color) → Color`

Умножает каждый компонент [Color](type-Color.md) на компоненты заданного [Color](type-Color.md).

<a id="entry-45bf44622a4f10"></a>

### `operator *(right: float) → Color`

Умножает каждый компонент [Color](type-Color.md) на заданное [float](type-float.md).

<a id="entry-29e2c56888e277"></a>

### `operator *(right: int) → Color`

Умножает каждый компонент [Color](type-Color.md) на заданное [int](type-int.md).

<a id="entry-beab11cfed276d"></a>

### `operator +(right: Color) → Color`

Складывает каждый компонент [Color](type-Color.md) с компонентами указанного [Color](type-Color.md).

<a id="entry-b20d8ad7ff754d"></a>

### `operator -(right: Color) → Color`

Вычитает каждый компонент [Color](type-Color.md) из компонентов заданного [Color](type-Color.md).

<a id="entry-d31981927c8d69"></a>

### `operator /(right: Color) → Color`

Делит каждый компонент [Color](type-Color.md) на компоненты заданного [Color](type-Color.md).

<a id="entry-3139a8efc8ef8b"></a>

### `operator /(right: float) → Color`

Делит каждый компонент [Color](type-Color.md) на заданное [float - число с плавающей точкой].

<a id="entry-ffdd3c2f3f8a58"></a>

### `operator /(right: int) → Color`

Делит каждый компонент [Color](type-Color.md) на заданное [int](type-int.md).

<a id="entry-a0bf95d8423356"></a>

### `operator ==(right: Color) → bool`

Возвращает `true`, если цвета точно равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-803c4327690227"></a>

### `operator [](index: int) → float`

Доступ к компонентам цвета осуществляется с помощью их индекса. `[0]` эквивалентно `r`, `[1]` эквивалентно `g`, `[2]` эквивалентно `b`, а `[3]` эквивалентно `a`.

<a id="entry-e1de9580236415"></a>

### `operator unary+() → Color`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-f2c3fc5ba13078"></a>

### `operator unary-() → Color`

Инвертирует заданный цвет. Это эквивалентно `Color.WHITE - c` или `Color(1 - c.r, 1 - c.g, 1 - c.b, 1 - c.a)`. В отличие от `inverted`, компонент `a` также инвертируется.

## Свойства

<a id="entry-5319f012702580"></a>

### `a`

Тип `float` · По умолчанию `1.0`

Альфа-канал цвета обычно находится в диапазоне от 0 до 1. Значение 0 означает, что цвет полностью прозрачен. Значение 1 означает, что цвет полностью непрозрачен.
**Примечание:** Альфа-канал всегда хранится с линейным кодированием, независимо от кодирования других цветовых каналов. Методы `linear_to_srgb` и `srgb_to_linear` не влияют на альфа-канал.

<a id="entry-90fc9aba0c141d"></a>

### `a8`

Тип `int` · По умолчанию `255`

Оболочка для `a`, которая использует диапазон от 0 до 255 вместо 0 до 1.

<a id="entry-6d245be06a5936"></a>

### `b`

Тип `float` · По умолчанию `0.0`

Синяя составляющая цвета, обычно в диапазоне от 0 до 1.

<a id="entry-37371a4c31aca3"></a>

### `b8`

Тип `int` · По умолчанию `0`

Оболочка для `b`, которая использует диапазон от 0 до 255 вместо 0 до 1.

<a id="entry-00dfb3f2152f5d"></a>

### `g`

Тип `float` · По умолчанию `0.0`

Зеленый компонент цвета, обычно в диапазоне от 0 до 1.

<a id="entry-1b847603bad360"></a>

### `g8`

Тип `int` · По умолчанию `0`

Оболочка для `g`, которая использует диапазон от 0 до 255 вместо 0 до 1.

<a id="entry-30f7aa665e7bc1"></a>

### `h`

Тип `float` · По умолчанию `0.0`

Оттенок HSV этого цвета в диапазоне от 0 до 1.

<a id="entry-95eb92b08757c2"></a>

### `ok_hsl_h`

Тип `float` · По умолчанию `0.0`

Оттенок OKHSL этого цвета в диапазоне от 0 до 1.

<a id="entry-e9497380cf29d4"></a>

### `ok_hsl_l`

Тип `float` · По умолчанию `0.0`

Яркость OKHSL этого цвета в диапазоне от 0 до 1.

<a id="entry-99bff604682f6a"></a>

### `ok_hsl_s`

Тип `float` · По умолчанию `0.0`

Насыщенность OKHSL этого цвета в диапазоне от 0 до 1.

<a id="entry-b9dc5dfa68ad52"></a>

### `r`

Тип `float` · По умолчанию `0.0`

Красный компонент цвета, обычно в диапазоне от 0 до 1.

<a id="entry-b4c4b25416e2bc"></a>

### `r8`

Тип `int` · По умолчанию `0`

Оболочка для `r`, которая использует диапазон от 0 до 255 вместо 0 до 1.

<a id="entry-3f653c48da07bb"></a>

### `s`

Тип `float` · По умолчанию `0.0`

Насыщенность HSV этого цвета в диапазоне от 0 до 1.

<a id="entry-8ad26c26a7ad3e"></a>

### `v`

Тип `float` · По умолчанию `0.0`

Значение HSV (яркость) данного цвета в диапазоне от 0 до 1.

## Константы и перечисления

<a id="entry-2f648bdf9e18e1"></a>

### `ALICE_BLUE`

Значение `Color(0.9411765, 0.972549, 1, 1)`

Синяя Элис.

<a id="entry-01fd5a7e27f53f"></a>

### `ANTIQUE_WHITE`

Значение `Color(0.98039216, 0.92156863, 0.84313726, 1)`

Античный белый.

<a id="entry-db3647a926e977"></a>

### `AQUA`

Значение `Color(0, 1, 1, 1)`

Цвет аква.

<a id="entry-eb860a5dc2345c"></a>

### `AQUAMARINE`

Значение `Color(0.49803922, 1, 0.83137256, 1)`

Цвет аквамарина.

<a id="entry-b5b99043a2f696"></a>

### `AZURE`

Значение `Color(0.9411765, 1, 1, 1)`

Лазурный цвет.

<a id="entry-53657649bfa87c"></a>

### `BEIGE`

Значение `Color(0.9607843, 0.9607843, 0.8627451, 1)`

Бежевый цвет.

<a id="entry-0520d92607f859"></a>

### `BISQUE`

Значение `Color(1, 0.89411765, 0.76862746, 1)`

Цвет бисквита.

<a id="entry-44b07ebe49ec76"></a>

### `BLACK`

Значение `Color(0, 0, 0, 1)`

Черный цвет. В GDScript это значение по умолчанию для любого цвета.

<a id="entry-6bb28d279a65d6"></a>

### `BLANCHED_ALMOND`

Значение `Color(1, 0.92156863, 0.8039216, 1)`

Цвет бланшированного миндаля.

<a id="entry-20a37166ff3956"></a>

### `BLUE`

Значение `Color(0, 0, 1, 1)`

Синий цвет.

<a id="entry-826bec1dccc141"></a>

### `BLUE_VIOLET`

Значение `Color(0.5411765, 0.16862746, 0.8862745, 1)`

Сине-фиолетовый.

<a id="entry-3ec245d75c20ee"></a>

### `BROWN`

Значение `Color(0.64705884, 0.16470589, 0.16470589, 1)`

Коричневый цвет.

<a id="entry-49711e04c4c757"></a>

### `BURLYWOOD`

Значение `Color(0.87058824, 0.72156864, 0.5294118, 1)`

Цвет бурливуда.

<a id="entry-fe6fc419a821dd"></a>

### `CADET_BLUE`

Значение `Color(0.37254903, 0.61960787, 0.627451, 1)`

Серо-синий.

<a id="entry-78d5b5e50a80d3"></a>

### `CHARTREUSE`

Значение `Color(0.49803922, 1, 0, 1)`

Цвет шартрез.

<a id="entry-48f7ff07c1e264"></a>

### `CHOCOLATE`

Значение `Color(0.8235294, 0.4117647, 0.11764706, 1)`

Шоколадный цвет.

<a id="entry-3338efc01a67f8"></a>

### `CORAL`

Значение `Color(1, 0.49803922, 0.3137255, 1)`

Коралловый цвет.

<a id="entry-795650921f6aff"></a>

### `CORNFLOWER_BLUE`

Значение `Color(0.39215687, 0.58431375, 0.92941177, 1)`

Васильково-синий цвет.

<a id="entry-bd8a09c93bac7c"></a>

### `CORNSILK`

Значение `Color(1, 0.972549, 0.8627451, 1)`

Цвет кукурузных рылец.

<a id="entry-3f2a06580d1a05"></a>

### `CRIMSON`

Значение `Color(0.8627451, 0.078431375, 0.23529412, 1)`

Багровый цвет.

<a id="entry-17751153a3c5e3"></a>

### `CYAN`

Значение `Color(0, 1, 1, 1)`

Голубой цвет.

<a id="entry-fd14b3c048d900"></a>

### `DARK_BLUE`

Значение `Color(0, 0, 0.54509807, 1)`

Темно-синий цвет.

<a id="entry-d55955d7d804f0"></a>

### `DARK_CYAN`

Значение `Color(0, 0.54509807, 0.54509807, 1)`

Тёмный циан.

<a id="entry-5c49e2684f6da3"></a>

### `DARK_GOLDENROD`

Значение `Color(0.72156864, 0.5254902, 0.043137256, 1)`

Темно-золотистый.

<a id="entry-c7c45fd4b15c43"></a>

### `DARK_GRAY`

Значение `Color(0.6627451, 0.6627451, 0.6627451, 1)`

Темно-серый.

<a id="entry-4262dce989d4c1"></a>

### `DARK_GREEN`

Значение `Color(0, 0.39215687, 0, 1)`

Темно-зеленый.

<a id="entry-a0ea0c233f93a6"></a>

### `DARK_KHAKI`

Значение `Color(0.7411765, 0.7176471, 0.41960785, 1)`

Темный хаки.

<a id="entry-fe70bdb4785e34"></a>

### `DARK_MAGENTA`

Значение `Color(0.54509807, 0, 0.54509807, 1)`

Тёмный фуксин.

<a id="entry-fc841ea54cc67d"></a>

### `DARK_OLIVE_GREEN`

Значение `Color(0.33333334, 0.41960785, 0.18431373, 1)`

Цвет темно-оливково-зеленый.

<a id="entry-0723d65990f046"></a>

### `DARK_ORANGE`

Значение `Color(1, 0.54901963, 0, 1)`

Темно-оранжевый.

<a id="entry-e79ec05d996d0e"></a>

### `DARK_ORCHID`

Значение `Color(0.6, 0.19607843, 0.8, 1)`

Темно-лиловый.

<a id="entry-fb0765930bc061"></a>

### `DARK_RED`

Значение `Color(0.54509807, 0, 0, 1)`

Темно-красный.

<a id="entry-10a8c53f8680df"></a>

### `DARK_SALMON`

Значение `Color(0.9137255, 0.5882353, 0.47843137, 1)`

Тёмная лососина.

<a id="entry-53961aeea35a11"></a>

### `DARK_SEA_GREEN`

Значение `Color(0.56078434, 0.7372549, 0.56078434, 1)`

Цвет темно-зеленой морской волны.

<a id="entry-768d32cf34303f"></a>

### `DARK_SLATE_BLUE`

Значение `Color(0.28235295, 0.23921569, 0.54509807, 1)`

Цвет темно-синий.

<a id="entry-87474d38f1c97b"></a>

### `DARK_SLATE_GRAY`

Значение `Color(0.18431373, 0.30980393, 0.30980393, 1)`

Цвет темно-серый.

<a id="entry-33f662b7009fef"></a>

### `DARK_TURQUOISE`

Значение `Color(0, 0.80784315, 0.81960785, 1)`

Темно-бирюзовый.

<a id="entry-a2b6a2e0597720"></a>

### `DARK_VIOLET`

Значение `Color(0.5803922, 0, 0.827451, 1)`

Темно-фиолетовый цвет.

<a id="entry-1ae211cc23df6f"></a>

### `DEEP_PINK`

Значение `Color(1, 0.078431375, 0.5764706, 1)`

Пурпурно-розовый.

<a id="entry-a2152143a305dd"></a>

### `DEEP_SKY_BLUE`

Значение `Color(0, 0.7490196, 1, 1)`

Насыщенный небесно-голубой цвет.

<a id="entry-a25570035e7001"></a>

### `DIM_GRAY`

Значение `Color(0.4117647, 0.4117647, 0.4117647, 1)`

Тускло-серый.

<a id="entry-21c40688244d5c"></a>

### `DODGER_BLUE`

Значение `Color(0.11764706, 0.5647059, 1, 1)`

Защитно-синий.

<a id="entry-f2c323bb6be1ff"></a>

### `FIREBRICK`

Значение `Color(0.69803923, 0.13333334, 0.13333334, 1)`

Кирпичный цвет.

<a id="entry-5dd40434f28fdd"></a>

### `FLORAL_WHITE`

Значение `Color(1, 0.98039216, 0.9411765, 1)`

Цветочно-белый.

<a id="entry-128a3f7470ad1a"></a>

### `FOREST_GREEN`

Значение `Color(0.13333334, 0.54509807, 0.13333334, 1)`

Лесная зелень.

<a id="entry-bf33287c45cbad"></a>

### `FUCHSIA`

Значение `Color(1, 0, 1, 1)`

Цвет фуксии.

<a id="entry-b2269a15b777c3"></a>

### `GAINSBORO`

Значение `Color(0.8627451, 0.8627451, 0.8627451, 1)`

Цвет Гейнсборо.

<a id="entry-728046d217ddba"></a>

### `GHOST_WHITE`

Значение `Color(0.972549, 0.972549, 1, 1)`

Призрачно-белый.

<a id="entry-647481126fb11a"></a>

### `GOLD`

Значение `Color(1, 0.84313726, 0, 1)`

Золотой цвет.

<a id="entry-adad27fe701571"></a>

### `GOLDENROD`

Значение `Color(0.85490197, 0.64705884, 0.1254902, 1)`

Золотисто-рыжий цвет.

<a id="entry-b1c2d4e49c049f"></a>

### `GRAY`

Значение `Color(0.74509805, 0.74509805, 0.74509805, 1)`

Серый цвет.

<a id="entry-c4d78035c00e1e"></a>

### `GREEN`

Значение `Color(0, 1, 0, 1)`

Зеленый цвет.

<a id="entry-23aa6d3c3ef8b5"></a>

### `GREEN_YELLOW`

Значение `Color(0.6784314, 1, 0.18431373, 1)`

Жёлто-зелёный.

<a id="entry-e2efa2521c93b7"></a>

### `HONEYDEW`

Значение `Color(0.9411765, 1, 0.9411765, 1)`

Цвет медовой росы.

<a id="entry-bc197fdc0936f8"></a>

### `HOT_PINK`

Значение `Color(1, 0.4117647, 0.7058824, 1)`

Ярко-розовый.

<a id="entry-b1bb1e7d484691"></a>

### `INDIAN_RED`

Значение `Color(0.8039216, 0.36078432, 0.36078432, 1)`

Индийский красный.

<a id="entry-6ed8e8f590109a"></a>

### `INDIGO`

Значение `Color(0.29411766, 0, 0.50980395, 1)`

Цвет индиго.

<a id="entry-78b79342ee2901"></a>

### `IVORY`

Значение `Color(1, 1, 0.9411765, 1)`

Цвет слоновой кости.

<a id="entry-6a1db192de9a0f"></a>

### `KHAKI`

Значение `Color(0.9411765, 0.9019608, 0.54901963, 1)`

Цвет хаки.

<a id="entry-3d8654a46e1e4f"></a>

### `LAVENDER`

Значение `Color(0.9019608, 0.9019608, 0.98039216, 1)`

Цвет лаванды.

<a id="entry-50fcf9324bed5f"></a>

### `LAVENDER_BLUSH`

Значение `Color(1, 0.9411765, 0.9607843, 1)`

Лавандовый румянец.

<a id="entry-8d427e13d02daa"></a>

### `LAWN_GREEN`

Значение `Color(0.4862745, 0.9882353, 0, 1)`

Зеленый газон.

<a id="entry-e732e6fece08cd"></a>

### `LEMON_CHIFFON`

Значение `Color(1, 0.98039216, 0.8039216, 1)`

Лимонный шифон.

<a id="entry-5e6fe9a1527273"></a>

### `LIGHT_BLUE`

Значение `Color(0.6784314, 0.84705883, 0.9019608, 1)`

Светло-голубой.

<a id="entry-7f8e28d8c0cba7"></a>

### `LIGHT_CORAL`

Значение `Color(0.9411765, 0.5019608, 0.5019608, 1)`

Светло-коралловый.

<a id="entry-fb1e21e6595df5"></a>

### `LIGHT_CYAN`

Значение `Color(0.8784314, 1, 1, 1)`

Светло-синий.

<a id="entry-7a2b8d8db93440"></a>

### `LIGHT_GOLDENROD`

Значение `Color(0.98039216, 0.98039216, 0.8235294, 1)`

Светло-золотистый.

<a id="entry-2dc4803aa64192"></a>

### `LIGHT_GRAY`

Значение `Color(0.827451, 0.827451, 0.827451, 1)`

Светло-серый цвет.

<a id="entry-41a6d7e636676c"></a>

### `LIGHT_GREEN`

Значение `Color(0.5647059, 0.93333334, 0.5647059, 1)`

Светло-зеленый.

<a id="entry-2780b2bc499298"></a>

### `LIGHT_PINK`

Значение `Color(1, 0.7137255, 0.75686276, 1)`

Светло-розовый.

<a id="entry-6ad301b5c5a107"></a>

### `LIGHT_SALMON`

Значение `Color(1, 0.627451, 0.47843137, 1)`

Светло-лососевый.

<a id="entry-a7240047863675"></a>

### `LIGHT_SEA_GREEN`

Значение `Color(0.1254902, 0.69803923, 0.6666667, 1)`

Цвет светло-зеленой морской волны.

<a id="entry-7740fb81932a22"></a>

### `LIGHT_SKY_BLUE`

Значение `Color(0.5294118, 0.80784315, 0.98039216, 1)`

Цвет светло-голубой.

<a id="entry-ea585c0a1417ce"></a>

### `LIGHT_SLATE_GRAY`

Значение `Color(0.46666667, 0.53333336, 0.6, 1)`

Цвет светло-серый.

<a id="entry-b857c152d9e176"></a>

### `LIGHT_STEEL_BLUE`

Значение `Color(0.6901961, 0.76862746, 0.87058824, 1)`

Цвет светло-стальной синевы.

<a id="entry-2371bbc750a9df"></a>

### `LIGHT_YELLOW`

Значение `Color(1, 1, 0.8784314, 1)`

Светло-желтый.

<a id="entry-2803b66c7fb7d2"></a>

### `LIME`

Значение `Color(0, 1, 0, 1)`

Цвет лайма.

<a id="entry-5bc25919f039ce"></a>

### `LIME_GREEN`

Значение `Color(0.19607843, 0.8039216, 0.19607843, 1)`

Зеленый лайм.

<a id="entry-f7f400f9882e11"></a>

### `LINEN`

Значение `Color(0.98039216, 0.9411765, 0.9019608, 1)`

Цвет льна.

<a id="entry-6fcfe7768ba5d5"></a>

### `MAGENTA`

Значение `Color(1, 0, 1, 1)`

Пурпурный цвет.

<a id="entry-9b037f85e53bfb"></a>

### `MAROON`

Значение `Color(0.6901961, 0.1882353, 0.3764706, 1)`

Бордовый цвет.

<a id="entry-10500b0b7eaa9f"></a>

### `MEDIUM_AQUAMARINE`

Значение `Color(0.4, 0.8039216, 0.6666667, 1)`

Умеренный аквамарин.

<a id="entry-86fabdb98ae456"></a>

### `MEDIUM_BLUE`

Значение `Color(0, 0, 0.8039216, 1)`

Умеренно-синий.

<a id="entry-d88db82d9009ea"></a>

### `MEDIUM_ORCHID`

Значение `Color(0.7294118, 0.33333334, 0.827451, 1)`

Умеренный лиловый.

<a id="entry-3bf6d39939cf51"></a>

### `MEDIUM_PURPLE`

Значение `Color(0.5764706, 0.4392157, 0.85882354, 1)`

Средне-фиолетовый.

<a id="entry-f2f0d0d94f8662"></a>

### `MEDIUM_SEA_GREEN`

Значение `Color(0.23529412, 0.7019608, 0.44313726, 1)`

Цвет морской волны средней насыщенности.

<a id="entry-94d4ad5c6aa657"></a>

### `MEDIUM_SLATE_BLUE`

Значение `Color(0.48235294, 0.40784314, 0.93333334, 1)`

Цвет средне-синий.

<a id="entry-f38e19d2ba94fb"></a>

### `MEDIUM_SPRING_GREEN`

Значение `Color(0, 0.98039216, 0.6039216, 1)`

Цвет средне-весенне-зеленый.

<a id="entry-33d00227beb30b"></a>

### `MEDIUM_TURQUOISE`

Значение `Color(0.28235295, 0.81960785, 0.8, 1)`

Средне-бирюзовый.

<a id="entry-b65237bd1ecb9c"></a>

### `MEDIUM_VIOLET_RED`

Значение `Color(0.78039217, 0.08235294, 0.52156866, 1)`

Цвет средне-фиолетово-красный.

<a id="entry-b5752e5328fbde"></a>

### `MIDNIGHT_BLUE`

Значение `Color(0.09803922, 0.09803922, 0.4392157, 1)`

Полуночно-синий.

<a id="entry-f91eafd5673d94"></a>

### `MINT_CREAM`

Значение `Color(0.9607843, 1, 0.98039216, 1)`

Мятно-кремовый.

<a id="entry-02e342da339829"></a>

### `MISTY_ROSE`

Значение `Color(1, 0.89411765, 0.88235295, 1)`

Туманно-розовый.

<a id="entry-c77c478e023b8f"></a>

### `MOCCASIN`

Значение `Color(1, 0.89411765, 0.70980394, 1)`

Цвет мокасин.

<a id="entry-156fbc9cb64925"></a>

### `NAVAJO_WHITE`

Значение `Color(1, 0.87058824, 0.6784314, 1)`

Белый навахо.

<a id="entry-5ea867003ab088"></a>

### `NAVY_BLUE`

Значение `Color(0, 0, 0.5019608, 1)`

Темно-синий.

<a id="entry-d45483fc391085"></a>

### `OLD_LACE`

Значение `Color(0.99215686, 0.9607843, 0.9019608, 1)`

Старое кружево.

<a id="entry-5a58a48c8a0079"></a>

### `OLIVE`

Значение `Color(0.5019608, 0.5019608, 0, 1)`

Оливковый цвет.

<a id="entry-714d3228088d50"></a>

### `OLIVE_DRAB`

Значение `Color(0.41960785, 0.5568628, 0.13725491, 1)`

Нежно-оливковый.

<a id="entry-ae78420dd93cc1"></a>

### `ORANGE`

Значение `Color(1, 0.64705884, 0, 1)`

Оранжевый цвет.

<a id="entry-65c460f9dd73cd"></a>

### `ORANGE_RED`

Значение `Color(1, 0.27058825, 0, 1)`

Оранжево-красный.

<a id="entry-c7c7c939b7f0dd"></a>

### `ORCHID`

Значение `Color(0.85490197, 0.4392157, 0.8392157, 1)`

Цвет орхидеи.

<a id="entry-28f41140f0c2dd"></a>

### `PALE_GOLDENROD`

Значение `Color(0.93333334, 0.9098039, 0.6666667, 1)`

Бледно-золотистый.

<a id="entry-770cf0073cb987"></a>

### `PALE_GREEN`

Значение `Color(0.59607846, 0.9843137, 0.59607846, 1)`

Бледно-зеленый.

<a id="entry-55bdfc86634f22"></a>

### `PALE_TURQUOISE`

Значение `Color(0.6862745, 0.93333334, 0.93333334, 1)`

Бледно-бирюзовый.

<a id="entry-bfd6708c777d0c"></a>

### `PALE_VIOLET_RED`

Значение `Color(0.85882354, 0.4392157, 0.5764706, 1)`

Бледно-фиолетово-красный цвет.

<a id="entry-2f3e42ef2a1db4"></a>

### `PAPAYA_WHIP`

Значение `Color(1, 0.9372549, 0.8352941, 1)`

Побег папайи.

<a id="entry-53c355daef99cb"></a>

### `PEACH_PUFF`

Значение `Color(1, 0.85490197, 0.7254902, 1)`

Тёмно-персиковый.

<a id="entry-2eb866c34017a4"></a>

### `PERU`

Значение `Color(0.8039216, 0.52156866, 0.24705882, 1)`

Перуанский цвет.

<a id="entry-e451c519707f14"></a>

### `PINK`

Значение `Color(1, 0.7529412, 0.79607844, 1)`

Розовый цвет.

<a id="entry-403921e8b305b6"></a>

### `PLUM`

Значение `Color(0.8666667, 0.627451, 0.8666667, 1)`

Цвет сливы.

<a id="entry-1dbf1c45d12f49"></a>

### `POWDER_BLUE`

Значение `Color(0.6901961, 0.8784314, 0.9019608, 1)`

Зеленовато-голубой.

<a id="entry-2d1212e40b2a94"></a>

### `PURPLE`

Значение `Color(0.627451, 0.1254902, 0.9411765, 1)`

Фиолетовый цвет.

<a id="entry-28ccd5702c1c82"></a>

### `REBECCA_PURPLE`

Значение `Color(0.4, 0.2, 0.6, 1)`

Фиолетовый Ребекки.

<a id="entry-feb6358ea7b812"></a>

### `RED`

Значение `Color(1, 0, 0, 1)`

Красный цвет.

<a id="entry-9a2f2d21dfed3d"></a>

### `ROSY_BROWN`

Значение `Color(0.7372549, 0.56078434, 0.56078434, 1)`

Розово-коричневый.

<a id="entry-69314ed87d3511"></a>

### `ROYAL_BLUE`

Значение `Color(0.25490198, 0.4117647, 0.88235295, 1)`

Королевский синий.

<a id="entry-58c086ad9dfded"></a>

### `SADDLE_BROWN`

Значение `Color(0.54509807, 0.27058825, 0.07450981, 1)`

Кожаного седла.

<a id="entry-1235cd6b581e06"></a>

### `SALMON`

Значение `Color(0.98039216, 0.5019608, 0.44705883, 1)`

Цвет лосося.

<a id="entry-81f270cc4aed1b"></a>

### `SANDY_BROWN`

Значение `Color(0.95686275, 0.6431373, 0.3764706, 1)`

Рыжеватый.

<a id="entry-45282c5423915a"></a>

### `SEA_GREEN`

Значение `Color(0.18039216, 0.54509807, 0.34117648, 1)`

Морской волны.

<a id="entry-38b336eb28c2e2"></a>

### `SEASHELL`

Значение `Color(1, 0.9607843, 0.93333334, 1)`

Цвет морской раковины.

<a id="entry-bb8a514df4362d"></a>

### `SIENNA`

Значение `Color(0.627451, 0.32156864, 0.1764706, 1)`

Цвет сиены.

<a id="entry-611a3ac3b6cfe7"></a>

### `SILVER`

Значение `Color(0.7529412, 0.7529412, 0.7529412, 1)`

Серебряный цвет.

<a id="entry-3ee5271ad7d268"></a>

### `SKY_BLUE`

Значение `Color(0.5294118, 0.80784315, 0.92156863, 1)`

Небесно-голубой цвет.

<a id="entry-cf596be93773ac"></a>

### `SLATE_BLUE`

Значение `Color(0.41568628, 0.3529412, 0.8039216, 1)`

Аспидно-синий.

<a id="entry-4cda8a89b74eaa"></a>

### `SLATE_GRAY`

Значение `Color(0.4392157, 0.5019608, 0.5647059, 1)`

Серый шифер.

<a id="entry-d51c4e8fd5c2b3"></a>

### `SNOW`

Значение `Color(1, 0.98039216, 0.98039216, 1)`

Цвет снега.

<a id="entry-9cc283f45f051d"></a>

### `SPRING_GREEN`

Значение `Color(0, 1, 0.49803922, 1)`

Зелёная весна.

<a id="entry-9f9f602d45f051"></a>

### `STEEL_BLUE`

Значение `Color(0.27450982, 0.50980395, 0.7058824, 1)`

Голубовато-стальной.

<a id="entry-5d24fa334ced4a"></a>

### `TAN`

Значение `Color(0.8235294, 0.7058824, 0.54901963, 1)`

Цвет загара.

<a id="entry-825d66a274f2f5"></a>

### `TEAL`

Значение `Color(0, 0.5019608, 0.5019608, 1)`

Цвет тила.

<a id="entry-67cb8e4308ce1f"></a>

### `THISTLE`

Значение `Color(0.84705883, 0.7490196, 0.84705883, 1)`

Цвет чертополоха.

<a id="entry-26b817786e16e0"></a>

### `TOMATO`

Значение `Color(1, 0.3882353, 0.2784314, 1)`

Цвет томатов.

<a id="entry-3a24abd11a7c62"></a>

### `TRANSPARENT`

Значение `Color(1, 1, 1, 0)`

Прозрачный цвет (белый с нулевой альфа-каналом).

<a id="entry-e61780b21a5b4e"></a>

### `TURQUOISE`

Значение `Color(0.2509804, 0.8784314, 0.8156863, 1)`

Бирюзовый цвет.

<a id="entry-169b4950f09e5d"></a>

### `VIOLET`

Значение `Color(0.93333334, 0.50980395, 0.93333334, 1)`

Фиолетовый цвет.

<a id="entry-6a8cd889b324e4"></a>

### `WEB_GRAY`

Значение `Color(0.5019608, 0.5019608, 0.5019608, 1)`

Серый.

<a id="entry-062ed8cd6f0ea9"></a>

### `WEB_GREEN`

Значение `Color(0, 0.5019608, 0, 1)`

Зеленый.

<a id="entry-54fe994af8c95a"></a>

### `WEB_MAROON`

Значение `Color(0.5019608, 0, 0, 1)`

Бордовый.

<a id="entry-c57650918aa23f"></a>

### `WEB_PURPLE`

Значение `Color(0.5019608, 0, 0.5019608, 1)`

Пурпурный.

<a id="entry-1ae3ebdedbddd9"></a>

### `WHEAT`

Значение `Color(0.9607843, 0.87058824, 0.7019608, 1)`

Цвет пшеницы.

<a id="entry-67ed5bf483603d"></a>

### `WHITE`

Значение `Color(1, 1, 1, 1)`

Белый цвет.

<a id="entry-a8c4b3fec6ed25"></a>

### `WHITE_SMOKE`

Значение `Color(0.9607843, 0.9607843, 0.9607843, 1)`

Дымчатый.

<a id="entry-2a5f29a6b92887"></a>

### `YELLOW`

Значение `Color(1, 1, 0, 1)`

Желтый цвет.

<a id="entry-21264d72f70bd1"></a>

### `YELLOW_GREEN`

Значение `Color(0.6039216, 0.8039216, 0.19607843, 1)`

Желто-зеленый.

## Реализация в исходниках

- [core/math/color.cpp](../source/core/3daced7fcd2656.html)
- [core/math/color.h](../source/core/338a6122d06ba4.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `float`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Color == Variant → bool`
- `Color != Variant → bool`
- `Color unary-  → Color`
- `Color unary+  → Color`
- `Color not  → bool`
- `Color * int → Color`
- `Color / int → Color`
- `Color * float → Color`
- `Color / float → Color`
- `Color == Color → bool`
- `Color != Color → bool`
- `Color + Color → Color`
- `Color - Color → Color`
- `Color * Color → Color`
- `Color / Color → Color`
- `Color in Dictionary → bool`
- `Color in Array → bool`
- `Color in PackedColorArray → bool`
- Конструктор ABI №0 · `Color()`
- Конструктор ABI №1 · `Color(from: Color)`
- Конструктор ABI №2 · `Color(from: Color, alpha: float)`
- Конструктор ABI №3 · `Color(r: float, g: float, b: float)`
- Конструктор ABI №4 · `Color(r: float, g: float, b: float, a: float)`
- Конструктор ABI №5 · `Color(code: String)`
- Конструктор ABI №6 · `Color(code: String, alpha: float)`
