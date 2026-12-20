# Drawing

[Алфавитный указатель](../Функции.md)

## application_get_position

`application_get_position()` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает положение поверхности приложения в массиве с четырьмя элементами, где элементы 0 и 1 - это положение (x, y) верхнего левого угла поверхности, а элементы 2 и 3 - x и y нижнего правого угла поверхности, все из которых относительно размера дисплея или окна.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the position of the application surface in an array with four elements, where elements 0 and 1 are the (x, y) position of the top left-hand corner of the surface, and elements 2 and 3 are the x and y of the bottom right-hand corner of the surface, all relative to the size of the display or window.

</details>

**Особенности применения**

- Когда в опционах игры для целевой платформы будет указано "соотношение сторон", GameMaker автоматически установит положение нарисования для поверхности приложения таким образом, чтобы он отображался правильно сфокусирован и растянут на данном дисплее.

[Карточка темы](../Темы/Drawing.md#p-ced90ed2c417) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_get_position.htm)

## application_surface_draw_enable

`application_surface_draw_enable(flag)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет или отключает автоматический чертеж поверхности приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Bool` | Обязательный | Флаг будет иметь либо true (прикрепляемое значение по умолчанию), либо false (инвалид). |

Подсказка имён компилятора — `application_surface_draw_enable(on_off)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function enables or disables the automatic drawing of the application surface.

`flag` — The flag will be either true (enabled, the default value) or false (disabled).

</details>

**Особенности применения**

- По умолчанию эта функция включена, но во многих случаях вы захотите взять её на себя, когда и как нарисуется поверхность (например, при использовании программ GPU), в этом случае вы используете эту функцию, чтобы установить ее до false, чтобы вы могли нарисовать её сами, когда и как вы требуете.

[Карточка темы](../Темы/Drawing.md#p-2e04804354d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_draw_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_draw_enable.htm)

## application_surface_enable

`application_surface_enable(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет или отключает поверхность приложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Установка для установки (true) или отключения (false) поверхности приложения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function enables or disables the application surface.

`enable` — Set to enable (true) or disable (false) the application surface.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Уничтожение поверхности приложения при использовании фильтров и эффектов в вашей игре может привести к катастрофе.
- Отключение этого отключит маски с клипированием в последовательности, поскольку эта функция использует буферный механизм.
- По умолчанию вводится в действие поверхность приложения, и все чертежи для Draw события будут сделаны для этого и покрытия на экране.
- Вы можете использовать эту функцию, чтобы создать или отключить поверхность приложения в любое время игры, но вы должны отметить, что для ее реализации требуется по крайней мере один рам (шаг).
- Рекомендуется использовать эту функцию осторожно, поскольку она повлияет на то, как все будет отвлечено на экран.

[Карточка темы](../Темы/Drawing.md#p-7b1d37d677a0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_enable.htm)

## application_surface_is_draw_enabled

`application_surface_is_draw_enabled()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если включена автоматическая сцепка поверхности приложения.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the automatic draw of the application surface is enabled.

</details>

[Карточка темы](../Темы/Drawing.md#p-1d3a52bc6c99) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_draw_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_draw_enabled.htm)

## application_surface_is_enabled

`application_surface_is_enabled()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если для рисования используется поверхность приложения, или false, если используется экранный буфер.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the application surface is being used for drawing, or false if the screen buffer is being used.

</details>

[Карточка темы](../Темы/Drawing.md#p-66f7d949afc5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_enabled.htm)

## color_get_blue

`color_get_blue(col)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает количество синего, использованное для создания указанного цвета, значение между 0 и 255, где 0 не является синим, а 255 - синим.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the amount of blue used to make the given color, with the value being between 0 and 255, where 0 is no blue and 255 is all blue.

`col` — The color to check

</details>

[Карточка темы](../Темы/Drawing.md#p-d25648fe2dc4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_blue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_blue.htm)

## color_get_green

`color_get_green(col)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает количество зелёного, использованное для создания данного цвета, с значением 0-255, где 0 не зелёный и 255 - зелёный.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the amount of green used to make the given color, with the value being between 0 and 255, where 0 is no green and 255 is all green.

`col` — The color to check

</details>

[Карточка темы](../Темы/Drawing.md#p-98c5f5539404) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_green.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_green.htm)

## color_get_hue

`color_get_hue(col)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает оттенок указанного цвета. Это цвет "чистый", являющийся частью метода "оттенка, насыщение и значение" (люминестивность) для определения цвета.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the hue of the given color. This is the "pure" color tone which is part of the hue, saturation and value (luminosity) method for defining a color.

`col` — The color to check

</details>

[Карточка темы](../Темы/Drawing.md#p-cf9ea7497124) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_hue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_hue.htm)

## color_get_red

`color_get_red(col)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает количество красного, использованное для создания указанного цвета, с значением 0-255, где 0 не красного, а 255 красного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the amount of red used to make the given color, with the value being between 0 and 255, where 0 is no red and 255 is all red.

`col` — The color to check

</details>

[Карточка темы](../Темы/Drawing.md#p-5a4acf489b30) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_red.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_red.htm)

## color_get_saturation

`color_get_saturation(col)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает насыщение данного цвета. Это количество цвета, смешанного в конечный цвет и являющегося частью метода хью, насыщенности и значения (люминесценции) для определения цвета.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the saturation of the given color. This is the amount of the color tone that is mixed into the final color and is part of the hue, saturation and value (luminosity) method for defining a color.

`col` — The color to check

</details>

[Карточка темы](../Темы/Drawing.md#p-9add00d56c0b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_saturation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_saturation.htm)

## color_get_value

`color_get_value(col)` → `Real`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает значение (люминесцентность) данного цвета. Это количество "легкого", которое смешивается в конечный цвет и является частью метода определения цвета, насыщения и значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the value (luminosity) of the given color. This is the amount of the "light" that is mixed into the final color and is part of the hue, saturation and value method for defining a color.

`col` — The color to check

</details>

[Карточка темы](../Темы/Drawing.md#p-b878e4dd0bf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_value.htm)

## colour_get_blue

`colour_get_blue(col)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает количество синего, использованное для изготовления указанного цвета, значение между 0 и 255, где 0 не является синим, а 255 - синим.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the amount of blue used to make the given colour, with the value being between 0 and 255, where 0 is no blue and 255 is all blue.

`col` — The colour to check

</details>

[Карточка темы](../Темы/Drawing.md#p-d25648fe2dc4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_blue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_blue.htm)

## colour_get_green

`colour_get_green(col)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает количество зеленого, использованное для изготовления данного цвета, с значением 0-255, где 0 не является зеленым, а 255 - зелёным.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the amount of green used to make the given colour, with the value being between 0 and 255, where 0 is no green and 255 is all green.

`col` — The colour to check

</details>

[Карточка темы](../Темы/Drawing.md#p-98c5f5539404) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_green.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_green.htm)

## colour_get_hue

`colour_get_hue(col)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает оттенок указанного цвета. Это "чистый" цвет, являющийся частью метода определения цвета, насыщенности и значения (люминесценции).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the hue of the given colour. This is the "pure" colour tone which is part of the hue, saturation and value (luminosity) method for defining a colour.

`col` — The colour to check

</details>

[Карточка темы](../Темы/Drawing.md#p-cf9ea7497124) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_hue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_hue.htm)

## colour_get_red

`colour_get_red(col)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает количество красного, использованное для изготовления указанного цвета, с значением 0-255, где 0 не красного, а 255 красного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the amount of red used to make the given colour, with the value being between 0 and 255, where 0 is no red and 255 is all red.

`col` — The colour to check

</details>

[Карточка темы](../Темы/Drawing.md#p-5a4acf489b30) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_red.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_red.htm)

## colour_get_saturation

`colour_get_saturation(col)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает насыщение данного цвета. Это количество цвета, смешанного в конечный цвет и являющегося частью метода определения цвета, насыщения и значения (люминесценции).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the saturation of the given colour. This is the amount of the colour tone that is mixed into the final colour and is part of the hue, saturation and value (luminosity) method for defining a colour.

`col` — The colour to check

</details>

[Карточка темы](../Темы/Drawing.md#p-9add00d56c0b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_saturation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_saturation.htm)

## colour_get_value

`colour_get_value(col)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает значение (люминесцентность) данного цвета. Это количество "легкого", которое смешивается с конечным цветом и является частью метода определения цвета, насыщения и значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the value (luminosity) of the given colour. This is the amount of the "light" that is mixed into the final colour and is part of the hue, saturation and value method for defining a colour.

`col` — The colour to check

</details>

[Карточка темы](../Темы/Drawing.md#p-b878e4dd0bf2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_value.htm)

## draw_arrow

`draw_arrow(x1, y1, x2, y2, size)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет нарисовать стрелку из точки (x1, y1) в точку (x2, y2). Стебель стрелки нарисуется вдоль этих точек, причем фактический головка стрелки наносится в конце, где размер стрелки определяется аргументом "размер" и рассчитывается как часть стержня, с тем чтобы конечная точка всегда соответствовала положению, определенному (x2, y2). Ширина стрелки рассчитывается автоматически пропорционально длине.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | x координаты конца линии (где заканчивается стрелка). |
| `y2` | `Real` | Обязательный | Координаты y конца линии (где заканчивается стрелка). |
| `size` | `Real` | Обязательный | Длина стрелы в пикселях. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw an arrow from point (x1, y1) to point (x2, y2). The stem of the arrow is drawn along these points with the actual arrow head being drawn at the end, where the size of the arrowhead is defined by the argument "size" and is calculated as being part of the stem so that the end point is always aligned with the position defined by (x2, y2). The width of the arrow head is calculated automatically in proportion to the length.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line (where the arrowhead ends).

`y2` — The y coordinate of the end of the line (where the arrowhead ends).

`size` — The length of the arrow in pixels.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).

[Карточка темы](../Темы/Drawing.md#p-9fbaad6c1899) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_arrow.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_arrow.htm)

## draw_button

`draw_button(x1, y1, x2, y2, up)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет рисовать очень простой прямоугольный "button" с использованием выбранного в настоящее время цвета рисунка и альфа, где аргумент вверх определяет, как выглядит эффект изогнутого края.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x левой кнопки |
| `y1` | `Real` | Обязательный | Координаты y верхней части кнопки |
| `x2` | `Real` | Обязательный | Координаты x справа от кнопки |
| `y2` | `Real` | Обязательный | Координаты y нижней части кнопки |
| `up` | `Bool` | Обязательный | Кнопка вверх (true) или вниз (false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw a very simple, rectangular "button" using the currently selected draw colour and alpha where the up argument defines how the beveled edge effect looks.

`x1` — The x coordinate of the left of the button

`y1` — The y coordinate of the top of the button

`x2` — The x coordinate of the right of the button

`y2` — The y coordinate of the bottom of the button

`up` — Whether the button is up (true) or down (false)

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует кнопку, которая будет нажата, если левая кнопка мыши будет удерживаться.

[Карточка темы](../Темы/Drawing.md#p-8432cf379e73) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_button.htm)

## draw_circle

`draw_circle(x, y, r, outline)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать либо контур окружности, либо заполненный круг. Вы можете определить, насколько точен рисунок с функцией draw_set_circle_precision().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты центра круга. |
| `y` | `Real` | Обязательный | Координаты y центра круга. |
| `r` | `Real` | Обязательный | Радиус круга (длина от центра до края) |
| `outline` | `Bool` | Обязательный | Заполнен ли круг (false) или в виде одного очертания пикселя (true). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a circle or a filled circle. You can define how precise the drawing is with the function draw_set_circle_precision().

`x` — The x coordinate of the center of the circle.

`y` — The y coordinate of the center of the circle.

`r` — The circle's radius (length from its center to its edge)

`outline` — Whether the circle is drawn filled (false) or as a one pixel wide outline (true).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует один очертания белого круга с радиусом 50 пикселей.

[Карточка темы](../Темы/Drawing.md#p-cb2c0a05a668) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle.htm)

## draw_circle_color

`draw_circle_color(x, y, r, col1, col2, outline)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур окружности, либо заполненный круг, и если он заполнен, вы можете определить внутренние и внешние цвета заполнения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты центра круга. |
| `y` | `Real` | Обязательный | Координаты y центра круга. |
| `r` | `Real` | Обязательный | Радиус (от центра до края) круга в пикселях. |
| `col1` | `Constant.Color` | Обязательный | Цвет в центре круга. |
| `col2` | `Constant.Color` | Обязательный | Цвет на краю круга. |
| `outline` | `Bool` | Обязательный | Независимо от того, является ли круг контуром (true) или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a circle or a filled circle, and if it is filled you can define the interior and exterior fill colors.

`x` — The x coordinate of the center of the circle.

`y` — The y coordinate of the center of the circle.

`r` — The radius (distance from center to edge) of the circle in pixels.

`col1` — The color at the center of the circle.

`col2` — The color at the edge of the circle.

`outline` — Whether the circle is an outline (true) or not (false). If true, col1 is irrelevant.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует полный круг с центром в положении объекта-исполнителя x и y, радиусом 100 пикселей, от белого в центре до черного снаружи.

[Карточка темы](../Темы/Drawing.md#p-8b7ec27a212f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle_colour.htm)

## draw_circle_colour

`draw_circle_colour(x, y, r, col1, col2, outline)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур окружности, либо заполненный круг, и если он заполнен, вы можете определить внутренние и внешние цвета заполнения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты центра круга. |
| `y` | `Real` | Обязательный | Координаты y центра круга. |
| `r` | `Real` | Обязательный | Радиус (от центра до края) круга в пикселях. |
| `col1` | `Constant.Color` | Обязательный | Цвет в центре круга. |
| `col2` | `Constant.Color` | Обязательный | Цвет на краю круга. |
| `outline` | `Bool` | Обязательный | Независимо от того, является ли круг контуром (true) или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a circle or a filled circle, and if it is filled you can define the interior and exterior fill colours.

`x` — The x coordinate of the center of the circle.

`y` — The y coordinate of the center of the circle.

`r` — The radius (distance from center to edge) of the circle in pixels.

`col1` — The colour at the center of the circle.

`col2` — The colour at the edge of the circle.

`outline` — Whether the circle is an outline (true) or not (false). If true, col1 is irrelevant.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует полный круг с центром в положении объекта-исполнителя x и y, радиусом 100 пикселей, от белого в центре до черного снаружи.

[Карточка темы](../Темы/Drawing.md#p-8b7ec27a212f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle_colour.htm)

## draw_clear

`draw_clear(col)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для очистки всего экрана (без альфа-смещений) до указанного цвета и предназначена только для использования в ничьем случае объекта (эта функция не будет показываться, если она используется в любом другом случае). Она также может быть полезной для очистки поверхностей при их создании.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, с которого будет очищен экран |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to clear the entire screen (with no alpha blend) to the given colour, and is only for use in the draw event of an instance (it will not show if used in any other event). It can also be useful for clearing surfaces when they are newly created.

`col` — The colour with which the screen will be cleared

</details>

**Особенности применения**

- Это очистит экран от цвета синим.

[Карточка темы](../Темы/Drawing.md#p-4bd6ede45c43) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear.htm)

## draw_clear_alpha

`draw_clear_alpha(col, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для очистки всего экрана или поверхности с указанным цветом, и альфа-компонент места назначения установлен на установленное вами значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, с которого будет очищен экран |
| `alpha` | `Real` | Обязательный | Транспарентность цвета, с которой будет очищен экран |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to clear the entire screen or a surface with the given colour and the alpha component of the destination is set to the value you have set.

`col` — The colour with which the screen will be cleared

`alpha` — The transparency of the colour with which the screen will be cleared

</details>

**Особенности применения**

- Следует отметить, что при использовании модуля HTML5 вы можете использовать эту функцию для обеспечения прозрачности фонового холста, что позволит видеть любые изображения, используемые в хост-хотеле, с игрой, которая их прогоняет.
- Это очистит экран от красного цвета с 50-процентной (0,5) транспарентностью.

[Карточка темы](../Темы/Drawing.md#p-f129c57e6f09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear_alpha.htm)

## draw_clear_depth

`draw_clear_depth(depth)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для очистки глубинного буфера текущей дозы цели.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `depth` | `Real` | Обязательный | Значение для очистки буфера глубины. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to clear the depth buffer of the current render target.

`depth` — The value to clear the depth buffer with.

</details>

**Особенности применения**

- Значение 0 соответствует znear, значение 1 соответствует zfar.

[Карточка темы](../Темы/Drawing.md#p-353c5fedca63) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_clear_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_clear_depth.htm)

## draw_clear_ext

`draw_clear_ext([col], [alpha], [depth], [stencil])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для расчистки цвета, глубины и структуры цели, образующейся в настоящее время.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color,Undefined` | Необязательный | Цвет для очистки текущей цели. Если undefined, то цвет не очищен. Необходимо уточнить, если аргумент альфа не равен undefined. |
| `alpha` | `Real,Undefined` | Необязательный | Альфа-значение для очистки текущей цели. Если undefined, то цвет не очищен. Нужно уточнить, если аргумент не равен undefined. |
| `depth` | `Real,Undefined` | Необязательный | Значение для очистки буфера глубины с. Если undefined, то глубина не очищена. |
| `stencil` | `Real,Undefined` | Необязательный | Значение для очистки буфера стенки не очищено. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to clear colour, depth and stencil of the current render target.

`col` — The colour to clear the current render target with. If undefined, then colour is not cleared. Must be specified if the argument alpha is not undefined.

`alpha` — The alpha value to clear the current render target with. If undefined, then colour is not cleared. Must be specified if the argument col is not undefined.

`depth` — The value to clear the depth buffer with. If undefined, then depth is not cleared.

`stencil` — The value to clear the stencil buffer with. If undeifned, then stencil is not cleared.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если все аргументы составляют undefined, то функция ничего не делает.

[Карточка темы](../Темы/Drawing.md#p-85f5cdfe78ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_clear_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_clear_ext.htm)

## draw_clear_stencil

`draw_clear_stencil(stencil)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для очистки буфера, используемого для текущего дисплея.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stencil` | `Real` | Обязательный | Цена, с которой можно очистить буфер. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to clear the stencil buffer of the current render target.

`stencil` — The value to clear the stencil buffer with.

</details>

[Карточка темы](../Темы/Drawing.md#p-e297f1aa08e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_clear_stencil.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_clear_stencil.htm)

## draw_ellipse

`draw_ellipse(x1, y1, x2, y2, outline)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать либо контур эллипса, либо заполненный эллипс, определив прямоугольную область, которая затем будет создана для приведения эллипса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты левой части эллипса. |
| `y1` | `Real` | Обязательный | Координаты y верхушки эллипса. |
| `x2` | `Real` | Обязательный | Х координаты справа от эллипса. |
| `y2` | `Real` | Обязательный | Координаты y нижней части эллипса. |
| `outline` | `Bool` | Обязательный | Заполнен ли эллипс (false) или в виде одного пиксельного наконечника (true). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of an ellipse or a filled ellipse by defining a rectangular area that will then have the ellipse created to fit.

`x1` — The x coordinate of the left of the ellipse.

`y1` — The y coordinate of the top of the ellipse.

`x2` — The x coordinate of the right of the ellipse.

`y2` — The y coordinate of the bottom of the ellipse.

`outline` — Whether the ellipse is drawn filled (false) or as a one pixel wide outline (true).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это будет означать заполненное эллипс в пределах определенной прямоугольной зоны.

[Карточка темы](../Темы/Drawing.md#p-9b3784de731a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse.htm)

## draw_ellipse_color

`draw_ellipse_color(x1, y1, x2, y2, col1, col2, outline)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур эллипса, либо заполненный эллипс, определив прямоугольную область, которая затем будет создана для приведения эллипса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты левой части эллипса. |
| `y1` | `Real` | Обязательный | Координаты y верхушки эллипса. |
| `x2` | `Real` | Обязательный | Х координаты справа от эллипса. |
| `y2` | `Real` | Обязательный | Координаты y нижней части эллипса. |
| `col1` | `Constant.Color` | Обязательный | Цвет центра. |
| `col2` | `Constant.Color` | Обязательный | Цвет края. |
| `outline` | `Bool` | Обязательный | Является ли эллипс наброском (правда) или заполненным (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of an ellipse or a filled ellipse by defining a rectangular area that will then have the ellipse created to fit.

`x1` — The x coordinate of the left of the ellipse.

`y1` — The y coordinate of the top of the ellipse.

`x2` — The x coordinate of the right of the ellipse.

`y2` — The y coordinate of the bottom of the ellipse.

`col1` — The color of the center.

`col2` — The color of the edge.

`outline` — Whether the ellipse is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует заполненную, горизонтальную эллипсу с чёрным центром и белым краем.

[Карточка темы](../Темы/Drawing.md#p-813c3d44cfc7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse_colour.htm)

## draw_ellipse_colour

`draw_ellipse_colour(x1, y1, x2, y2, col1, col2, outline)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур эллипса, либо заполненный эллипс, определив прямоугольную область, которая затем будет создана для приведения эллипса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты левой части эллипса. |
| `y1` | `Real` | Обязательный | Координаты y верхушки эллипса. |
| `x2` | `Real` | Обязательный | Х координаты справа от эллипса. |
| `y2` | `Real` | Обязательный | Координаты y нижней части эллипса. |
| `col1` | `Constant.Color` | Обязательный | Цвет центра. |
| `col2` | `Constant.Color` | Обязательный | Цвет края. |
| `outline` | `Bool` | Обязательный | Является ли эллипс наброском (правда) или заполненным (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of an ellipse or a filled ellipse by defining a rectangular area that will then have the ellipse created to fit.

`x1` — The x coordinate of the left of the ellipse.

`y1` — The y coordinate of the top of the ellipse.

`x2` — The x coordinate of the right of the ellipse.

`y2` — The y coordinate of the bottom of the ellipse.

`col1` — The colour of the center.

`col2` — The colour of the edge.

`outline` — Whether the ellipse is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует заполненную, горизонтальную эллипсу с чёрным центром и белым краем.

[Карточка темы](../Темы/Drawing.md#p-813c3d44cfc7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse_colour.htm)

## draw_enable_drawevent

`draw_enable_drawevent(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно использовать (true) или отключить (false) ничье событие для всех объектов в игре, что дает вам контроль над тем, как и когда нарисованы вещи. Это может быть полезно, например, если вы хотите применить метод "фрейм пропусти".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Настроить на true или false. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can choose to enable (true) or disable (false) the draw event for all instances in the game, thus giving you control over how and when things are drawn. This can be, for example, useful if you wish to implement a "frame skip" technique.

`enable` — Set to true or false.

</details>

**Особенности применения**

- Важно понять эту функцию, что если вы назовёте ее прямо в начале игры, до того как будет выпущена рамка (т.е. Create событие первого объекта в первой комнате игры), то окно игры не будет переведено.

[Карточка темы](../Темы/Drawing.md#p-21f648104cc0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_enable_drawevent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_enable_drawevent.htm)

## draw_enable_svg_aa

`draw_enable_svg_aa(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно разрешить или отключить антиализационное (AA) для векторных спрайтных изображений формата SVG. AA просто сглаживает края векторных изображений, чтобы придать им более приятный вид. Количество АА будет зависеть от набора значений с использованием функции draw_set_svg_aa_level(). По умолчанию это отключено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включите (true) или отключите (false) AA для всех изображений SVG. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable anti-aliasing (AA) for SVG format vector sprites. AA simply smooths the edges of vector images to give them a nicer look. The amount of AA used will depend on the value set using the function draw_set_svg_aa_level(). By default this is disabled.

`enable` — Enable (true) or disable (false) AA for all SVG sprites.

</details>

[Карточка темы](../Темы/Drawing.md#p-f93e49f0a0cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_svg_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_svg_aa.htm)

## draw_enable_swf_aa

`draw_enable_swf_aa(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно создать или отключить анти-ализационное (AA) для векторных спрайтизированных изображений формата SWF.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить (true) или отключить (false) AA для всех спрайтных изображений SWF. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable anti-aliasing (AA) for SWF format vector sprites.

`enable` — Enable (true) or disable (false) AA for all SWF sprites.

</details>

[Карточка темы](../Темы/Drawing.md#p-44a2aa05b6ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_swf_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_swf_aa.htm)

## draw_flush

`draw_flush()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция смывает весь трубопровод.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function flushes the entire draw pipeline.

</details>

**Особенности применения**

- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.
- Это функция только отладки, и в целом она не должна использоваться без указания одного из сотрудников Службы поддержки GameMaker, поскольку неизбирательное использование может вызвать серьезные проблемы с результатами вашей игры.

[Карточка темы](../Темы/Drawing.md#p-4b30f168ba03) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_flush.htm)

## draw_get_alpha

`draw_get_alpha()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее значение альфа-привода, которое будет варьироваться от 0 (полностью прозрачно) до 1 (полностью непрозрачно). Альфа-привод влияет на прозрачность всех функций-приводов и может быть установлен с функцией draw_set_alpha().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current value of the draw alpha, which will range between 0 (fully transparent) and 1 (fully opaque). The draw alpha affects the transparency of all draw functions, and can be set with the draw_set_alpha() function.

</details>

[Карточка темы](../Темы/Drawing.md#p-d030cc87ba1a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_alpha.htm)

## draw_get_color

`draw_get_color()` → `Constant.Color`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает текущий цвет рисунка, который используется для рисования форм, текста, примитивных и нетекстурированных 3D моделей. Это может быть установлено с функцией draw_set_color().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current draw color which is used for drawing forms, text, primitives and untextured 3D models. This can be set with the draw_set_color() function.

</details>

[Карточка темы](../Темы/Drawing.md#p-1d52a844e116) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_colour.htm)

## draw_get_colour

`draw_get_colour()` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает текущий цвет рисунка, который используется для рисования форм, текста, примитивных и нетекстурированных 3D моделей. Это может быть установлено с функцией draw_set_colour().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current draw colour which is used for drawing forms, text, primitives and untextured 3D models. This can be set with the draw_set_colour() function.

</details>

[Карточка темы](../Темы/Drawing.md#p-1d52a844e116) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_colour.htm)

## draw_get_font

`draw_get_font()` → `Asset.GMFont`

**Статус** — Pure=`true`.

Эта функция получит шрифт, присвоенный в настоящее время для рисования текста, или неверный идентификатор (-1), если шрифт не установлен.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will get the font currently assigned for drawing text, or an invalid handle (-1) if no font is set.

</details>

[Карточка темы](../Темы/Drawing.md#p-3040d0d2dab8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_font.htm)

## draw_get_halign

`draw_get_halign()` → `Constant.HAlign`

**Статус** — Pure=`true`.

Эта функция используется для обеспечения текстового руля вдоль горизонтальной оси.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the text alignment setting along the horizontal axis.

</details>

[Карточка темы](../Темы/Drawing.md#p-46e3c942c11e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_halign.htm)

## draw_get_lighting

`draw_get_lighting()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращается независимо от того, включено ли освещение (true) или нет (false) на всю сцену.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return whether lighting is enabled (true) or not (false) for the whole scene.

</details>

[Карточка темы](../Темы/Drawing.md#p-d4339d6965b1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_get_lighting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_get_lighting.htm)

## draw_get_svg_aa_level

`draw_get_svg_aa_level()` → `Real`

**Статус** — Pure=`true`.

Функция служит для получения уровня, противоречащего векторным изображениям формата SVG (AA). Отчётное значение будет от 0 до 1 и покажет, как будут нарисованы края этих спрайтных изображений. Вы можете установить уровень AA с помощью функции draw_set_svg_aa_level().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the anti-aliasing (AA) level for SVG format vector sprites. The return value will between 0 and 1 and shows how "smooth" the edges of these sprites will be drawn. You can set the AA level using the function draw_set_svg_aa_level().

</details>

[Карточка темы](../Темы/Drawing.md#p-ce00c3ed11f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_svg_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_svg_aa_level.htm)

## draw_get_swf_aa_level

`draw_get_swf_aa_level()` → `Real`

**Статус** — Pure=`true`.

Функция служит для получения уровня противоассигнующего (AA) уровня для векторных изображений формата SWF.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the anti-aliasing (AA) level for SWF format vector sprites.

</details>

[Карточка темы](../Темы/Drawing.md#p-c1012d5f9dae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_swf_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_swf_aa_level.htm)

## draw_get_valign

`draw_get_valign()` → `Constant.VAlign`

**Статус** — Pure=`true`.

Эта функция используется для обеспечения текстового руля вдоль вертикальной оси.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to get the text alignment setting along the vertical axis.

</details>

[Карточка темы](../Темы/Drawing.md#p-e9a07f49a834) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_valign.htm)

## draw_getpixel

`draw_getpixel(x, y)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить цветовое значение любого пикселя, которое притягивается к текущей цели. Это означает, что результаты будут зависеть от события, в котором данная функция называется, а также от используемой поверхности цели. Обратите внимание, что это не возвращает никаких альфа-значений, для того чтобы вы использовали draw_getpixel_ext().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x пикселя для проверки |
| `y` | `Real` | Обязательный | Координаты y пикселя для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the colour value of any pixel that is being drawn to the current render target. This means that the results will depend on the event in which the function is called, and also on the target surface being used. Note that this will not return any alpha values, for that you should use draw_getpixel_ext().

`x` — The x coordinate of the pixel to check

`y` — The y coordinate of the pixel to check

</details>

**Особенности применения**

- Эта функция приведет к огромному удару по эффективности, и поэтому ее следует использовать только в случае крайней необходимости.

[Карточка темы](../Темы/Drawing.md#p-0cabba0c14a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel.htm)

## draw_getpixel_ext

`draw_getpixel_ext(x, y)` → `Real`

**Статус** — Pure=`true`.

С этой функцией можно получить полное значение абgr 32 бита любой пикселя, который притягивается к текущей доставочной цели. Это означает, что результаты будут зависеть от события, в котором эта функция называется, а также от используемой целевой поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x пикселя для проверки |
| `y` | `Real` | Обязательный | Координаты y пикселя для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the full abgr 32bit value of any pixel that is being drawn to the current render target. This means that the results will depend on the event in which the function is called, and also on the target surface being used.

`x` — The x coordinate of the pixel to check

`y` — The y coordinate of the pixel to check

</details>

**Особенности применения**

- Эта функция приведет к огромному удару по эффективности, и поэтому ее следует использовать только в случае крайней необходимости.

[Карточка темы](../Темы/Drawing.md#p-6201b0f238a4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel_ext.htm)

## draw_healthbar

`draw_healthbar(x1, y1, x2, y2, amount, backcol, mincol, maxcol, direction, showback, showborder)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать цветный стержень, чтобы показать постоянное значение. Хотя функция использует слово "здоровый бар", вы можете использовать его для отображения всего, что пожелаете, при условии, что количество, которое будет показано, представляет собой процентное значение от 0 до 100 (процент любого значения может быть рассчитан с помощью формулы (CURRENT_Value / MAXIMUM_value)* 100).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x слева от лечебницы |
| `y1` | `Real` | Обязательный | Координаты y верхней части лечебницы |
| `x2` | `Real` | Обязательный | Х координаты правой части лечебницы |
| `y2` | `Real` | Обязательный | Координаты y нижней части лечебницы |
| `amount` | `Real` | Обязательный | переменная, определяющая общее состояние здоровья (от 0 до 100) |
| `backcol` | `Constant.Color` | Обязательный | Цвет фона для стержня |
| `mincol` | `Constant.Color` | Обязательный | Цвет бара, если он не является здоровым (0) |
| `maxcol` | `Constant.Color` | Обязательный | Цвет бара при полном здоровье (100) |
| `direction` | `Real` | Обязательный | где стержень "анхоред" (0 = левый, 1 = правый, 2 = верхний, 3 = нижний) |
| `showback` | `Bool` | Обязательный | Если фон бара нарисован (верно) или нет, то если он неверен, то аргумент о его хребте игнорируется. |
| `showborder` | `Bool` | Обязательный | Есть ли у элементов бара 1px широкая чёрная граница (true) или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a coloured bar to show a constant value. Although the function uses the word "healthbar" you can use this to display anything you wish as long as the amount to be displayed is a percentage value between 0 and 100 (a percentage of any value can be calculated with the formula (CURRENT_Value / MAXIMUM_value) * 100).

`x1` — The x coordinate of the left of the healthbar

`y1` — The y coordinate of the top of the healthbar

`x2` — The x coordinate of the right of the healthbar

`y2` — The y coordinate of the bottom of the healthbar

`amount` — The variable which defines total health (between 0 and 100)

`backcol` — The colour of the background for the bar

`mincol` — The colour of the bar when at no health (0)

`maxcol` — The colour of the bar when at full health (100)

`direction` — Where the bar is "anchored" (0 = left, 1 = right, 2 = top, 3 = bottom)

`showback` — Whether the bar's background is drawn (true) or not (false). If false, the backcol argument is disregarded.

`showborder` — Whether the bar's elements have a 1px wide black border (true) or not (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Вы можете установить различные вещи, которые изменяют визуальный аспект стержня и которые показаны на рисунке ниже (отметьте, что здесь используются цвета c_green для максимального значения и c_red для минимального значения, но вы можете использовать цвета, которые вы хотите:

[Карточка темы](../Темы/Drawing.md#p-0ff21826a972) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_healthbar.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_healthbar.htm)

## draw_highscore

`draw_highscore(x1, y1, x2, y2)` → `Undefined`

**Статус** — Pure=`false`.

Эта простая функция будет нарисовать текущий список внутренних высокочтенных данных с использованием выделенных в настоящее время шрифтов, цветов и альфа-значений в пределах указанного прямоугольника.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x слева от прямоугольника с высоким уровнем коры. |
| `y1` | `Real` | Обязательный | Координаты y верхней части прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты x справа от прямоугольника с высоким уровнем коры. |
| `y2` | `Real` | Обязательный | Координаты y нижней части прямоугольника. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This simple function will draw the current list of internally stored high scores using the currently set font, colour and alpha values within the specified rectangle.

`x1` — The x coordinate of the left of the highscore rectangle.

`y1` — The y coordinate of the top of the highscore rectangle.

`x2` — The x coordinate of the right of the highscore rectangle.

`y2` — The y coordinate of the bottom of the highscore rectangle.

</details>

**Особенности применения**

- Это нарисует столик в прямоугольнике посреди комнаты с границей 100px.

[Карточка темы](../Темы/Drawing.md#p-53f20c6a7de1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_highscore.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_highscore.htm)

## draw_light_define_ambient

`draw_light_define_ambient(col)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для контроля окружающего света сцены, который является светом, который вы имеете в сцене, даже не имея определения точки или направленного источника света.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который следует использовать (либо константа, либо реальное или гексическое значение). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to control the ambient light of a scene, which is the light that you have in a scene even without having defined any point or directional light sources.

`col` — The colour to use (either a constant, a real or a hex value).

</details>

[Карточка темы](../Темы/Drawing.md#p-fe462bd3e5be) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_ambient.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_ambient.htm)

## draw_light_define_direction

`draw_light_define_direction(ind, x, y, z, col)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция предназначена для определения направления света, где направление и сила света определяются значениями, вводимые для единичного вектора x, y и z (что означает, что они должны находиться между -1 и 1, где 1 или -1 является полной силой света, а 0 не является силой света).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Real` | Обязательный | Индексный номер света (произвольно) |
| `x` | `Real` | Обязательный | x компонент светового вектора |
| `y` | `Real` | Обязательный | y компонент вектора света |
| `z` | `Real` | Обязательный | z компонент светового вектора |
| `col` | `Constant.Color` | Обязательный | Цвет, используемый для света (либо константа, либо реальное, либо гексическое значение). |

Подсказка имён компилятора — `draw_light_define_direction(ind,dx,dy,dz,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is for defining a directional light, where the direction and intensity are set by the values input for the x, y and z unit vector (meaning that they must be between -1 and 1, where 1 or -1 is full intensity, and 0 is no intensity).

`ind` — The index number of the light (arbitrary)

`x` — The x component of the light vector

`y` — The y component of the light vector

`z` — The z component of the light vector

`col` — The colour to use for the light (either a constant, a real or a hex value).

</details>

**Особенности применения**

- В наличии имеется только 8 огней, поэтому в любой момент времени можно включить только 8 определенных огней (хотя их число может быть больше).
- Направление определяется по входным значениям для x, y и z.
- Огни могут также иметь цвет, который также влияет на воспринимаемую силу света, поскольку некоторые цвета являются "темными", чем другие.

[Карточка темы](../Темы/Drawing.md#p-65f839210163) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_direction.htm)

## draw_light_define_point

`draw_light_define_point(ind, x, y, z, range, col)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция предназначена для определения позиционного света, где вы можете определить положение x, y и z света, диапазон света и его цвет (что также повлияет на воспринимаемую силу света, поскольку некоторые цвета выглядят "нечетко" по сравнению с другими).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Real` | Обязательный | Индексный номер света (произвольно) |
| `x` | `Real` | Обязательный | Положение огня в x |
| `y` | `Real` | Обязательный | Положение y света |
| `z` | `Real` | Обязательный | Положение z света |
| `range` | `Real` | Обязательный | Диапазон освещения (в пикселях) |
| `col` | `Constant.Color` | Обязательный | Цвет, используемый для света (либо константа, либо реальное, либо гексическое значение). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is for defining a positional light, where you can define the x, y and z position of the light, the light range and its colour (which will also affect the perceived intensity of the light as certain colours appear "darker" than others).

`ind` — The index number of the light (arbitrary)

`x` — The x position of the light

`y` — The y position of the light

`z` — The z position of the light

`range` — The light range (in pixels)

`col` — The colour to use for the light (either a constant, a real or a hex value).

</details>

**Особенности применения**

- В наличии имеется только 8 огней, поэтому в любой момент времени можно включить только 8 определенных огней (хотя их число может быть больше).
- Вы можете определить положение х, у и z света, диапазон света и его цвет (что также повлияет на воспринимаемую силу света, поскольку некоторые цвета выглядят "температура", чем другие).

[Карточка темы](../Темы/Drawing.md#p-9bc2496a105f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_point.htm)

## draw_light_enable

`draw_light_enable(ind, enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для включения определенного огня. При определении положения или направления света вы должны присвоить ему индексный номер, который затем используется этой функцией для включения или выключения света. Неисправность (false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Real` | Обязательный | Индексный номер света (от 0 до 7) |
| `enable` | `Bool` | Обязательный | Включить или отключить любое освещение (true или false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to enable a defined light. When you define a positional or a directional light you must assign it an index number which is then used by this function to switch the light on or off. Default is disabled (false).

`ind` — The index number of the light (from 0 to 7)

`enable` — Enable or disable all lighting (true or false)

</details>

**Особенности применения**

- В наличии имеется только 8 огней, поэтому в любой момент времени можно включить только 8 определенных огней (хотя их число может быть больше).

[Карточка темы](../Темы/Drawing.md#p-36f47fe43112) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_enable.htm)

## draw_light_get

`draw_light_get(ind)` → `Array`

**Статус** — Pure=`true`.

Эта функция получит указанные параметры света в виде массива со следующими 6 элементами: * [0] = включено/отключено (true / false) * [1] == Константа светового типа * [2] = x положение * [3] = положение y * [4] = положение z * [5] = радиус света (только для точечных огней, будет 0 для указателей) * [6] = цвет света (реальный)

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Real` | Обязательный | Индексный номер света (от 0 до 7) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will get the specified light parameters as an array with the following 6 elements: * [0] = enabled / disabled (true / false) * [1] = Light Type Constant * [2] = x position * [3] = y position * [4] = z position * [5] = light radius (only for point lights, will be 0 for directional) * [6] = light colour (a real)

`ind` — The index number of the light (from 0 to 7)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значения x, y и z сохраняют положение света в случае точечного света и нормализованного направления вектора света в случае направленного света.
- Тип света (элемент [1]) может быть одной из следующих двух постоянных:

[Карточка темы](../Темы/Drawing.md#p-133c4aa6071f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get.htm)

## draw_light_get_ambient

`draw_light_get_ambient()` → `Real`

**Статус** — Pure=`true`.

Эта функция позволит вернуть нынешний цвет, используемый для окружающего освещения.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current colour used for ambient lighting.

</details>

**Особенности применения**

- Цвет окружающей среды по умолчанию устанавливается на c_black с альфа 1 (т.е. непрозрачным).

[Карточка темы](../Темы/Drawing.md#p-12735b4fff79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get_ambient.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get_ambient.htm)

## draw_line

`draw_line(x1, y1, x2, y2)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать 1 пиксельную широкую линию между любыми двумя точками в комнате игры. Обратите внимание, что выбранная линия может потребовать различных значений (+/-1 на x, y), которые должны быть нанесены с желаемыми размерами из-за различий между различными поддерживаемыми платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a 1 pixel wide line between any two points in the game room. Please note that the line being drawn may need different values (+/-1 on the x, y) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит провести светло-зеленую горизонтальную линию от точки (50,50) до точки (150,50).

[Карточка темы](../Темы/Drawing.md#p-06c5b89bf2f8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line.htm)

## draw_line_color

`draw_line_color(x1, y1, x2, y2, col1, col2)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С этой функцией можно нарисовать 1 пиксельную ширину с цветом, смешанным между цветом 1 в первой точке и цветом 2 в второй точке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `col1` | `Constant.Color` | Обязательный | Цвет начала линии. |
| `col2` | `Constant.Color` | Обязательный | Цвет конца линии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a 1 pixel wide line with the color blended between color 1 at the first point and color 2 at the second point.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`col1` — The color of the start of the line.

`col2` — The color of the end of the line.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит провести горизонтальную линию от (50,50) до (300,50) с плавным красным и синим уклоном.

[Карточка темы](../Темы/Drawing.md#p-2ee83a621212) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_colour.htm)

## draw_line_colour

`draw_line_colour(x1, y1, x2, y2, col1, col2)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать 1 пиксельную ширину с цветом, смешанным между цветом 1 в первой точке и цветом 2 в второй точке. Цветовые параметры будут превышать набор базовых цветов с функцией draw_set_colour(). Просьба иметь в виду, что выбранная линия может нуждаться в различных значениях (+/-1 на x, y), которые должны быть рассчитаны с желаемыми размерами из-за различий между различными поддерживаемыми платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `col1` | `Constant.Color` | Обязательный | Цвет начала линии. |
| `col2` | `Constant.Color` | Обязательный | Цвет конца линии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a 1 pixel wide line with the colour blended between colour 1 at the first point and colour 2 at the second point. The colour settings will override the base colour set with the function draw_set_colour(). Please note that the line being drawn may need different values (+/-1 on the x, y) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`col1` — The colour of the start of the line.

`col2` — The colour of the end of the line.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит провести горизонтальную линию от (50,50) до (300,50) с плавным красным и синим уклоном.

[Карточка темы](../Темы/Drawing.md#p-2ee83a621212) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_colour.htm)

## draw_line_width

`draw_line_width(x1, y1, x2, y2, w)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать линию определенной ширины между любыми двумя точками в комнате игры. Обратите внимание, что выбранная линия может потребовать различных значений (+/-1 на x, y), которые должны быть нанесены с желаемыми размерами из-за различий между различными поддерживаемыми платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `w` | `Real` | Обязательный | Ширина линии в пикселях. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a line of a specified width between any two points in the game room. Please note that the line being drawn may need different values (+/-1 on the x, y) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`w` — The width of the line in pixels.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это приведет к созданию красной диагональной линии шириной 6 пикселей от точки (100 100) до точки (200 200 200).

[Карточка темы](../Темы/Drawing.md#p-4bf97232e590) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width.htm)

## draw_line_width_color

`draw_line_width_color(x1, y1, x2, y2, w, col1, col2)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С этой функцией можно нарисовать линию определенной ширины с цветом, смешанным между цветом 1 в первой точке и цветом 2 в второй точке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `w` | `Real` | Обязательный | Ширина в пикселях линии. |
| `col1` | `Constant.Color` | Обязательный | Цвет начала линии. |
| `col2` | `Constant.Color` | Обязательный | Цвет конца линии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a line of a specific width with the color blended between color 1 at the first point and color 2 at the second point.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`w` — The width in pixels of the line.

`col1` — The color of the start of the line.

`col2` — The color of the end of the line.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это проложит горизонтальную линию от (50,50) до (300,50) - четыре пикселя шириной, с плавным красным и синим уклоном.

[Карточка темы](../Темы/Drawing.md#p-29751a5ba17c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width_colour.htm)

## draw_line_width_colour

`draw_line_width_colour(x1, y1, x2, y2, w, col1, col2)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать линию конкретной ширины с цветом, смешанным между цветом 1 в первой точке и цветом 2 в второй точке. Цветовые параметры будут превышать цветовую линию с функцией draw_set_colour(). Просьба иметь в виду, что выбранная линия может нуждаться в различных значениях (+/-1 на x, y), которые должны быть рассчитаны с желаемыми размерами из-за различий между различными поддерживаемыми платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты начала линии. |
| `y1` | `Real` | Обязательный | Координаты y начала линии. |
| `x2` | `Real` | Обязательный | Х координаты конца линии. |
| `y2` | `Real` | Обязательный | Координаты y конца линии. |
| `w` | `Real` | Обязательный | Ширина в пикселях линии. |
| `col1` | `Constant.Color` | Обязательный | Цвет начала линии. |
| `col2` | `Constant.Color` | Обязательный | Цвет конца линии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a line of a specific width with the colour blended between colour 1 at the first point and colour 2 at the second point. The colour settings will override the base colour set with the function draw_set_colour(). Please note that the line being drawn may need different values (+/-1 on the x, y) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the start of the line.

`y1` — The y coordinate of the start of the line.

`x2` — The x coordinate of the end of the line.

`y2` — The y coordinate of the end of the line.

`w` — The width in pixels of the line.

`col1` — The colour of the start of the line.

`col2` — The colour of the end of the line.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это проложит горизонтальную линию от (50,50) до (300,50) - четыре пикселя шириной, с плавным красным и синим уклоном.

[Карточка темы](../Темы/Drawing.md#p-29751a5ba17c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width_colour.htm)

## draw_path

`draw_path(path, x, y, absolute)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно получить GameMaker, чтобы нарисовать путь к экрану. Путь будет нарисован как простая линия, и может быть либо относительно вызова объекта, либо в абсолютном положении, которое было создано в редакторе пути или через код.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `Any` | Обязательный | Путь рисовать |
| `x` | `Any` | Обязательный | Х координаты места, где проложен путь |
| `y` | `Any` | Обязательный | Координаты y места, где проложен путь |
| `absolute` | `Bool` | Обязательный | Пройдет ли путь в абсолютном положении (true) или относительном положении (false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get GameMaker to draw a path to the screen. The path will be drawn as a simple line, and can be either relative to the calling instance or at the absolute position it was created at in the path editor or through code.

`path` — The path to draw

`x` — The x coordinate of where the path is drawn

`y` — The y coordinate of where the path is drawn

`absolute` — Whether the path is drawn at the absolute position (true) or the relative position (false)

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).

[Карточка темы](../Темы/Drawing.md#p-6151b37d6eec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_path.htm)

## draw_point

`draw_point(x, y)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно нарисовать один пиксель в любом месте экрана, используя в настоящее время выбранный цвет и альфа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x точки, которую необходимо провести. |
| `y` | `Real` | Обязательный | Координаты y точки, которую нужно нарисовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a single pixel anywhere on the screen, using the currently set draw colour and alpha.

`x` — The x coordinate of the point to be drawn.

`y` — The y coordinate of the point to be drawn.

</details>

**Особенности применения**

- Это нарисует желтый пиксель на месте (100 100).

[Карточка темы](../Темы/Drawing.md#p-c4e8115f622b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point.htm)

## draw_point_color

`draw_point_color(x, y, col1)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С этой функцией можно нарисовать один пиксель в любой точке экрана с цветом, который вы определяете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты точки. |
| `y` | `Real` | Обязательный | Координаты точки. |
| `col1` | `Constant.Color` | Обязательный | Цвет точки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a single pixel anywhere on the screen with a color that you define.

`x` — The x coordinate of the point.

`y` — The y coordinate of the point.

`col1` — The color of the point.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).

[Карточка темы](../Темы/Drawing.md#p-30813b636dbb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point_colour.htm)

## draw_point_colour

`draw_point_colour(x, y, col1)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать один пиксель в любой точке экрана с цветом, который вы определяете. Цветовые настройки отменяют набор базовых цветов с функцией draw_set_colour().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты точки. |
| `y` | `Real` | Обязательный | Координаты точки. |
| `col1` | `Constant.Color` | Обязательный | Цвет точки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a single pixel anywhere on the screen with a colour that you define. The colour settings will override the base colour set with the function draw_set_colour().

`x` — The x coordinate of the point.

`y` — The y coordinate of the point.

`col1` — The colour of the point.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).

[Карточка темы](../Темы/Drawing.md#p-30813b636dbb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point_colour.htm)

## draw_primitive_begin

`draw_primitive_begin(kind)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция начинает рисовать примитивную из данного типа (это должно быть названо прежде, чем вы сможете определить любые примитивные).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `kind` | `Constant.PrimitiveType` | Обязательный | Такой примитивный, как ты собираешься рисовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function starts drawing a primitive of the given type (this must be called before you can define any primitives).

`kind` — The kind of primitive you are going to draw.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на некоторых платформах (Windows, Xbox) pr_trianglefan тип не поддерживается на местном уровне, и поэтому GameMaker делает преобразование, когда игра составляется для того, чтобы заставить их работать. Это означает, что на этих платформах pr_trianglefan тип будет гораздо медленнее, чем другие.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.
- Существует шесть типов примитивных примитивных, которые можно определить как следующие константы:
- Нижеприведенный рисунок показывает, как они должны выглядеть, а также порядок, в котором вы должны определить вершины:

[Карточка темы](../Темы/Drawing.md#p-664161c3b0e1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin.htm)

## draw_primitive_begin_texture

`draw_primitive_begin_texture(kind, tex)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция начинает рисовать текстурированный примитив данного типа (это должно быть названо до того, как вы определите вершины текстурированного примитивного).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `kind` | `Constant.PrimitiveType` | Обязательный | Такой примитивный, как ты собираешься рисовать. |
| `tex` | `Pointer.Texture,Real` | Обязательный | Текстура, которую можно использовать с примитивным. |

Подсказка имён компилятора — `draw_primitive_begin_texture(kind,texid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function starts drawing a textured primitive of the given type (this must be called before you define the vertices of the textured primitive).

`kind` — The kind of primitive you are going to draw.

`tex` — The texture to use with the primitive.

</details>

**Особенности применения**

- Для повторения текстура должна иметь мощность в два размера, т.е. 32x32, 128x128 и т.д.
- Вы должны дать вид примитивной для использования (более подробную информацию см. draw_primitive_begin) и идентификатор текстуры для использования, который может относиться к активу скрипта или поверхности.

[Карточка темы](../Темы/Drawing.md#p-304d8a9d5798) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin_texture.htm)

## draw_primitive_end

`draw_primitive_end()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция заканчивается определением примитивного и эффективно нарисует его.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function ends the definition of a primitive and effectively draws it.

</details>

**Особенности применения**

- Если вы не назовете эту функцию, то ничего не будет нарисовано так, как это эффективно говорит GameMaker, что вы закончили и что теперь она может нарисовать определенный примитив.

[Карточка темы](../Темы/Drawing.md#p-c594028f7ace) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_end.htm)

## draw_rectangle

`draw_rectangle(x1, y1, x2, y2, outline)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать либо контур прямоугольника, либо заполненный прямоугольник, где верхним левым углом (x1, y1) является верхний, а (x2, y2) - нижний правый угол. Просьба учесть, что нарисованный прямоугольник может потребовать различных значений (+/-1 по x, y или ширине или высоте), которые должны быть нанесены с желаемыми размерами из-за различий между различными опорными платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x верхнего левого угла прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхнего левого угла прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты x нижнего правого угла прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижнего правого угла прямоугольника. |
| `outline` | `Bool` | Обязательный | Заполнен ли прямоугольник (false) или в виде одной ширины пикселя (true). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rectangle or a filled rectangle where the (x1, y1) position is the top left corner and the (x2, y2) position is the bottom right corner. Please note that the rectangle being drawn may need different values (+/-1 on the x, y, or width or height) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the top left corner of the rectangle.

`y1` — The y coordinate of the top left corner of the rectangle.

`x2` — The x coordinate of the bottom right corner of the rectangle.

`y2` — The y coordinate of the bottom right corner of the rectangle.

`outline` — Whether the rectangle is drawn filled (false) or as a one pixel wide outline (true).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует прямоугольник с верхним левым углом (100 100) и нижним правым углом (300 200).

[Карточка темы](../Темы/Drawing.md#p-2aa5e05f0abc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle.htm)

## draw_rectangle_color

`draw_rectangle_color(x1, y1, x2, y2, col1, col2, col3, col4, outline)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур прямоугольника, либо заполненный прямоугольник, определив зону, где (x1, y1) положение является верхним левым углом, а (x2, y2) - нижним правым углом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x слева от прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней части прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты x справа от прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней части прямоугольника. |
| `col1` | `Constant.Color` | Обязательный | Цвет верхнего левого угла. |
| `col2` | `Constant.Color` | Обязательный | Цвет верхнего правого угла. |
| `col3` | `Constant.Color` | Обязательный | Цвет нижней правой стороны. |
| `col4` | `Constant.Color` | Обязательный | Цвет нижнего левого угла. |
| `outline` | `Bool` | Обязательный | Является ли прямоугольник контуром (true) или заполнен (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rectangle or a filled rectangle by defining an area where the (x1, y1) position is the top left corner and the (x2, y2) position is the bottom right corner.

`x1` — The x coordinate of the left of the rectangle.

`y1` — The y coordinate of the top of the rectangle.

`x2` — The x coordinate of the right of the rectangle.

`y2` — The y coordinate of the bottom of the rectangle.

`col1` — The color of the top left corner.

`col2` — The color of the top right corner.

`col3` — The color of the bottom right corner.

`col4` — The color of the bottom left corner.

`outline` — Whether the rectangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит нарисовать заполненное квадратное отверстие с гладким градиентом черно-белого цвета между углами.

[Карточка темы](../Темы/Drawing.md#p-0d1d0bad0439) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle_colour.htm)

## draw_rectangle_colour

`draw_rectangle_colour(x1, y1, x2, y2, col1, col2, col3, col4, outline)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур прямоугольника, либо заполненный прямоугольник, определив зону, где положение (x1, y1) является верхним левым углом, а положение (x2, y2) - нижним правым углом. Если она заполнена, вы можете определить отдельные цвета для каждой точки угла, и если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому (цветные параметры будут превышеть набор базовых цветов с функцией draw_set_colour()). Просьба иметь в виду, что нарисуемый прямоугольник, возможно, потребуется нарисовать различные значения (+/-1 на x, y или ширину или высоту) с желаемыми размерами из-за различий между различными опорными платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты x слева от прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней части прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты x справа от прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней части прямоугольника. |
| `col1` | `Constant.Color` | Обязательный | Цвет левого верхнего угла. |
| `col2` | `Constant.Color` | Обязательный | Цвет верхнего правого угла. |
| `col3` | `Constant.Color` | Обязательный | Цвет нижней правой стороны. |
| `col4` | `Constant.Color` | Обязательный | Цвет нижнего левого угла. |
| `outline` | `Bool` | Обязательный | Является ли прямоугольник контуром (true) или заполнен (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rectangle or a filled rectangle by defining an area where the (x1, y1) position is the top-left corner and the (x2, y2) position is the bottom-right corner. If it is filled you can define the individual colours for each corner point and if these colours are not the same, you will get a gradient effect from one to the other (the colour settings will override the base colour set with the function draw_set_colour()). Please note that the rectangle being drawn may need different values (+/-1 on the x, y, or width or height) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the left of the rectangle.

`y1` — The y coordinate of the top of the rectangle.

`x2` — The x coordinate of the right of the rectangle.

`y2` — The y coordinate of the bottom of the rectangle.

`col1` — The colour of the top left corner.

`col2` — The colour of the top right corner.

`col3` — The colour of the bottom right corner.

`col4` — The colour of the bottom left corner.

`outline` — Whether the rectangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит нарисовать заполненное квадратное отверстие с гладким градиентом черно-белого цвета между углами.

[Карточка темы](../Темы/Drawing.md#p-0d1d0bad0439) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle_colour.htm)

## draw_roundrect

`draw_roundrect(x1, y1, x2, y2, outline)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, в котором (x1, y1) положение является левым верхним углом, а (x2, y2) - нижним правым углом. Вы можете определить, насколько точен рисунок углов с функцией draw_set_circle_precision(), но эта функция использует фиксированный радиус для них (если вам нужно изменить радиус углов, используйте функцию draw_roundrect_ext()). Просьба иметь в виду, что нарисуемый прямоугольник, возможно, потребуется нарисовать различные значения (+/-1 на x, y или ширину или высоту) с желаемыми размерами из-за различий между различными опорными платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х верхнего левого угла закругленного прямоугольника (как если бы это был обычный прямоугольник). |
| `y1` | `Real` | Обязательный | Координаты y верхнего левого угла закругленного прямоугольника (как будто это обычный прямоугольник). |
| `x2` | `Real` | Обязательный | Координаты x нижнего правого угла закругленного прямоугольника (как если бы это был обычный прямоугольник). |
| `y2` | `Real` | Обязательный | Координаты y нижнего правого угла закругленного прямоугольника (как будто это обычный прямоугольник). |
| `outline` | `Bool` | Обязательный | Закругленный прямоугольник нарисован заполнен (false) или в виде одной ширины пикселя (true). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rounded rectangle or a filled rounded rectangle where the (x1, y1) position is the top-left corner and the (x2, y2) position is the bottom-right corner. You can define how precise the drawing of the corners is with the function draw_set_circle_precision(), but this function uses a fixed radius for them (should you need to change the corner radius, use the function draw_roundrect_ext()). Please note that the rectangle being drawn may need different values (+/-1 on the x, y, or width or height) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the top left corner of the rounded rectangle (as if it were a normal rectangle).

`y1` — The y coordinate of the top left corner of the rounded rectangle (as if it were a normal rectangle).

`x2` — The x coordinate of the bottom right corner of the rounded rectangle (as if it were a normal rectangle).

`y2` — The y coordinate of the bottom right corner of the rounded rectangle (as if it were a normal rectangle).

`outline` — Whether the rounded rectangle is drawn filled (false) or as a one pixel wide outline (true).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это будет рисовать заполненный закругленный прямоугольник с теоретическим (до того, как его изогнутую) верхним левым углом на уровне (50 100) и теоретическим нижним правым углом на уровне 250 200.

[Карточка темы](../Темы/Drawing.md#p-8c5b7f60300a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect.htm)

## draw_roundrect_color

`draw_roundrect_color(x1, y1, x2, y2, col1, col2, outline)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где (x1, y1) положение является верхним левым углом, а (x2, y2) - нижним правым углом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х слева от закругленного прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней части закругленного прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты х справа от закругленного прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней части закругленного прямоугольника. |
| `col1` | `Constant.Color` | Обязательный | Цвет центра. |
| `col2` | `Constant.Color` | Обязательный | Цвет внешней границы. |
| `outline` | `Bool` | Обязательный | Является ли прямоугольник контуром (true) или заполнен (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rounded rectangle or a filled rounded rectangle where the (x1, y1) position is the top left corner and the (x2, y2) position is the bottom right corner.

`x1` — The x coordinate of the left of the rounded rectangle.

`y1` — The y coordinate of the top of the rounded rectangle.

`x2` — The x coordinate of the right of the rounded rectangle.

`y2` — The y coordinate of the bottom of the rounded rectangle.

`col1` — The center color.

`col2` — The outside edge color.

`outline` — Whether the rectangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит нарисовать заполненное квадратное квадратное отверстие с закруглёнными углами и плавным градиентом черно-белого цвета от центра до краев.

[Карточка темы](../Темы/Drawing.md#p-f65ebc4fddeb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour.htm)

## draw_roundrect_color_ext

`draw_roundrect_color_ext(x1, y1, x2, y2, xrad, yrad, col1, col2, outline)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где (x1, y1) положение является верхним левым углом, а (x2, y2) - нижним правым углом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х слева от закругленного прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней части закругленного прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты х справа от закругленного прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней части закругленного прямоугольника. |
| `xrad` | `Real` | Обязательный | радиус кривой вдоль оси х от прямоугольников. |
| `yrad` | `Real` | Обязательный | радиус кривой по оси y от прямоугольников. |
| `col1` | `Constant.Color` | Обязательный | Цвет центра. |
| `col2` | `Constant.Color` | Обязательный | Цвет внешней границы. |
| `outline` | `Bool` | Обязательный | Является ли прямоугольник контуром (true) или заполнен (false). |

Подсказка имён компилятора — `draw_roundrect_color_ext(x1,y1,x2,y2,radiusx,radiusy,col1,col2,outline)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rounded rectangle or a filled rounded rectangle where the (x1, y1) position is the top left corner and the (x2, y2) position is the bottom right corner.

`x1` — The x coordinate of the left of the rounded rectangle.

`y1` — The y coordinate of the top of the rounded rectangle.

`x2` — The x coordinate of the right of the rounded rectangle.

`y2` — The y coordinate of the bottom of the rounded rectangle.

`xrad` — The radius of the curve along the x axis from the rectangle corners.

`yrad` — The radius of the curve along the y axis from the rectangle corners.

`col1` — The center color.

`col2` — The outside edge color.

`outline` — Whether the rectangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует заполненное квадрат с закруглёнными углами, радиус которого определяется расстоянием от объекта, делающего рисунок до мыши.

[Карточка темы](../Темы/Drawing.md#p-9c1943c21d50) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour_ext.htm)

## draw_roundrect_colour

`draw_roundrect_colour(x1, y1, x2, y2, col1, col2, outline)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закруглённый прямоугольник, где (x1, y1) положение сверху левого угла и (x2, y2) положение нижний правый угол. Если она заполнена, вы можете определить отдельные цвета для центра и краев, и если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому (цветные настройки будут превышены цветового набора с функцией draw_set_colour(). Вы можете определить, насколько точен чертеж углов с функцией draw_set_circle_precision(), но углы всегда нарисованы с фиксированным радиусом. Если вам нужно изменить радиус угла, вы должны использовать функцию draw_roundrect_colour_ext(). Просьба иметь в виду, что нарисуемый прямоугольник, возможно, потребуется нарисовать различные значения (+/-1 на x, y или ширину или высоту) с желаемыми размерами из-за различий между различными опорными платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х слева от закругленного прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней части закругленного прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты х справа от закругленного прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней части закругленного прямоугольника. |
| `col1` | `Constant.Color` | Обязательный | Цвет центра. |
| `col2` | `Constant.Color` | Обязательный | Цвет внешней кромки. |
| `outline` | `Bool` | Обязательный | Является ли прямоугольник контуром (true) или заполнен (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rounded rectangle or a filled rounded rectangle where the (x1, y1) position is the top-left corner and the (x2, y2) position is the bottom-right corner. If it is filled, you can define the individual colours for the centre and the edges, and if these colours are not the same, you will get a gradient effect from one to the other (the colour settings will override the base colour set with the function draw_set_colour()).You can define how precise the drawing of the corners is with the function draw_set_circle_precision(), but the corners are always drawn with a fixed radius. Should you need to change the corner radius you should use the function draw_roundrect_colour_ext(). Please note that the rectangle being drawn may need different values (+/-1 on the x, y, or width or height) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the left of the rounded rectangle.

`y1` — The y coordinate of the top of the rounded rectangle.

`x2` — The x coordinate of the right of the rounded rectangle.

`y2` — The y coordinate of the bottom of the rounded rectangle.

`col1` — The center colour.

`col2` — The outside edge colour.

`outline` — Whether the rectangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это позволит нарисовать заполненное квадратное квадратное отверстие с закруглёнными углами и плавным градиентом черно-белого цвета от центра до краев.

[Карточка темы](../Темы/Drawing.md#p-f65ebc4fddeb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour.htm)

## draw_roundrect_colour_ext

`draw_roundrect_colour_ext(x1, y1, x2, y2, xrad, yrad, col1, col2, outline)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где (x1, y1) положение является верхним левым углом, а (x2, y2) - нижним правым углом. Если прямоугольник заполнен, то для получения градиента цвета от центра до краев, где цветом 1 является окраска центра, а цветом 2 - окраска края, используются аргументы в отношении цвета. Вы должны также указать радиусы для оси x и y (в пикселях), и углы будут округлены на эти значения. Вы можете определить, насколько точен чертеж углов с функцией draw_set_circle_precision(). Просьба иметь в виду, что нарисуемый прямоугольник, возможно, потребуется нарисовать различные значения (+/-1 на x, y или ширину или высоту) с желаемыми размерами из-за различий между различными опорными платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х слева от закругленного прямоугольника. |
| `y1` | `Real` | Обязательный | Координаты y верхней части закругленного прямоугольника. |
| `x2` | `Real` | Обязательный | Координаты х справа от закругленного прямоугольника. |
| `y2` | `Real` | Обязательный | Координаты y нижней части закругленного прямоугольника. |
| `xrad` | `Real` | Обязательный | радиус кривой вдоль оси х от прямоугольников. |
| `yrad` | `Real` | Обязательный | радиус кривой по оси y от прямоугольников. |
| `col1` | `Constant.Color` | Обязательный | Цвет центра. |
| `col2` | `Constant.Color` | Обязательный | Цвет внешней кромки. |
| `outline` | `Bool` | Обязательный | Является ли прямоугольник контуром (true) или заполнен (false). |

Подсказка имён компилятора — `draw_roundrect_colour_ext(x1,y1,x2,y2,radiusx,radiusy,col1,col2,outline)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rounded rectangle or a filled rounded rectangle where the (x1, y1) position is the top left corner and the (x2, y2) position is the bottom right corner. If the rectangle is filled, then the colour arguments will be used to generate a colour gradient from the centre to the edges, where colour 1 is the centre colour and colour 2 the edge colour. You must also supply radius values for the x and y axis (in pixels) and the corners will be rounded by these amounts. You can define how precise the drawing of the corners is with the function draw_set_circle_precision(). Please note that the rectangle being drawn may need different values (+/-1 on the x, y, or width or height) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the left of the rounded rectangle.

`y1` — The y coordinate of the top of the rounded rectangle.

`x2` — The x coordinate of the right of the rounded rectangle.

`y2` — The y coordinate of the bottom of the rounded rectangle.

`xrad` — The radius of the curve along the x axis from the rectangle corners.

`yrad` — The radius of the curve along the y axis from the rectangle corners.

`col1` — The center colour.

`col2` — The outside edge colour.

`outline` — Whether the rectangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует заполненное квадрат с закруглёнными углами, радиус которого определяется расстоянием от объекта, делающего рисунок до мыши.

[Карточка темы](../Темы/Drawing.md#p-9c1943c21d50) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour_ext.htm)

## draw_roundrect_ext

`draw_roundrect_ext(x1, y1, x2, y2, xrad, yrad, outline)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где (x1, y1) положение является верхним левым углом, а (x2, y2) - нижним правым углом. Вы должны также указать радиусы для оси x и y (в пикселях), и углы будут округлены на эти значения. Вы можете определить, насколько точен чертеж углов с функцией draw_set_circle_precision(). Просьба иметь в виду, что нарисуемый прямоугольник, возможно, потребуется нарисовать различные значения (+/-1 на x, y или ширину или высоту) с желаемыми размерами из-за различий между различными опорными платформами.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Координаты х верхнего левого угла закругленного прямоугольника (как если бы это был обычный прямоугольник). |
| `y1` | `Real` | Обязательный | Координаты y верхнего левого угла закругленного прямоугольника (как будто это обычный прямоугольник). |
| `x2` | `Real` | Обязательный | Координаты x нижнего правого угла закругленного прямоугольника (как если бы это был обычный прямоугольник). |
| `y2` | `Real` | Обязательный | Координаты y нижнего правого угла закругленного прямоугольника (как будто это обычный прямоугольник). |
| `xrad` | `Real` | Обязательный | радиус кривой вдоль оси х от прямоугольников. |
| `yrad` | `Real` | Обязательный | радиус кривой по оси y от прямоугольников. |
| `outline` | `Bool` | Обязательный | Закругленный прямоугольник нарисован заполнен (false) или в виде одной ширины пикселя (true). |

Подсказка имён компилятора — `draw_roundrect_ext(x1,y1,x2,y2,radiusx,radiusy,outline)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a rounded rectangle or a filled rounded rectangle where the (x1, y1) position is the top left corner and the (x2, y2) position is the bottom right corner. You must also supply radius values for the x and y axis (in pixels) and the corners will be rounded by these amounts. You can define how precise the drawing of the corners is with the function draw_set_circle_precision(). Please note that the rectangle being drawn may need different values (+/-1 on the x, y, or width or height) to be drawn with the desired dimensions due to differences across the various supported platforms.

`x1` — The x coordinate of the top left corner of the rounded rectangle (as if it were a normal rectangle).

`y1` — The y coordinate of the top left corner of the rounded rectangle (as if it were a normal rectangle).

`x2` — The x coordinate of the bottom right corner of the rounded rectangle (as if it were a normal rectangle).

`y2` — The y coordinate of the bottom right corner of the rounded rectangle (as if it were a normal rectangle).

`xrad` — The radius of the curve along the x axis from the rectangle corners.

`yrad` — The radius of the curve along the y axis from the rectangle corners.

`outline` — Whether the rounded rectangle is drawn filled (false) or as a one pixel wide outline (true).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует заполненный закругленный прямоугольник, углы которого округляются на количество, основанное на положении мыши по отношению к объекту, делающему чертеж.

[Карточка темы](../Темы/Drawing.md#p-0fefb7ab0e35) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_ext.htm)

## draw_self

`draw_self()` → `Undefined`

**Статус** — Pure=`false`.

Рисует спрайт текущего экземпляра с его кадром, масштабом, углом, цветом и прозрачностью. Удобно в собственном Draw, если поверх стандартного изображения требуется нарисовать дополнительный элемент.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws the sprite assigned to the instance exactly as it would be drawn if the draw event held no code or actions, and will reflect and changes that have been made to the sprite variables in other events.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция выполняет рисунок по умолчанию.
- Таким образом, объект рисует себя свойствами, определяемыми встроенными переменными спрайта.

[Карточка темы](../Темы/Drawing.md#p-c8628763dbc8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_self.htm)

## draw_set_alpha

`draw_set_alpha(alpha)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить для игры альфа-стержень. Это значение может быть установлено от 0 до 1, при этом 0 является полностью прозрачным, а 1 полностью непрозрачным (по умолчанию значение), и будет влиять на все дальнейшие рисунки, включая фоны, спринтные изображения, шрифты, примитивные и 3D.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `alpha` | `Real` | Обязательный | Альфа, подключаемый (от 0 до 1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the base draw alpha for the game. This value can be set from 0 to 1 with 0 being fully transparent and 1 being fully opaque (the default value), and will affect all further drawing, including backgrounds, sprites, fonts, primitives and 3D.

`alpha` — The alpha to set (between 0 and 1)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы используете эту функцию для установки альфа-измерения на другие значения, помимо 1, не забудьте вернуть его обратно к значению по умолчанию с использованием draw_set_alpha(1); в конце события. В противном случае модифицированный рисунок альфа будет продолжать применяться к другим графическим элементам и вызывать нежелательные перепады.
- Обратите внимание, что если вы рисуете какое-либо из активов и предоставляете альфа-спорт в качестве части функции (например, при использовании draw_sprite_ext), то установленное здесь значение альфа будет переключено, так что рисунок скрите с использованием draw_sprite_ext() с помощью альфа-спорта 1 нарисует изображение спрайта полностью непрозрачным независимо от набора альфа с draw_set_alpha (это сработает точно так же при использовании draw_self и установлении image_alpha примера объекта).

[Карточка темы](../Темы/Drawing.md#p-9668b7fbec53) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_alpha.htm)

## draw_set_circle_precision

`draw_set_circle_precision(precision)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает точность GameMaker, используемую при рисовании кругов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `precision` | `Real` | Обязательный | Точность всех кругов, выбранных после этой функции, может быть между 4 и 64 и должна быть разделена на 4. По умолчанию 24. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the precision GameMaker uses when drawing circles.

`precision` — The precision of all circles drawn after this function is called. Can be between 4 and 64 and must be divisible by 4. Default is 24.

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Чтобы оптимизировать производительность рисунков, GameMaker в основном рисует многоугольник с достаточной боковой формой, чтобы он выглядел круговым.

[Карточка темы](../Темы/Drawing.md#p-76dd70de124b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_set_circle_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_set_circle_precision.htm)

## draw_set_color

`draw_set_color(col)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно установить цвет основы для игры. Это значение повлияет на все дальнейшие рисунки, в соответствующих случаях, включая шрифты, формы, примитивные и 3D. Если какое-либо из этих активов будет выбрано с изменением их собственного цвета, то это значение будет проигнорировано.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который можно выбрать для рисования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the base draw color for the game. This value will affect all further drawing where appropriate, including fonts, forms, primitives and 3D. If any of those assets are drawn with their own color value changed, this value will be ignored.

`col` — The color to set for drawing.

</details>

**Особенности применения**

- Это повлияет на рисунок шрифтов, форм, примитивных и 3D, однако это не повлияет на спринтные изображения (изготовленные вручную или по объекту).

[Карточка темы](../Темы/Drawing.md#p-cd9dd745aa5e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_colour.htm)

## draw_set_colour

`draw_set_colour(col)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно установить цвет основы для игры. Это значение будет влиять на все дальнейшие рисунки, в соответствующих случаях, включая шрифты, формы, примитивные и 3D. Если какое-либо из этих активов будет выбрано с изменением их собственного цвета, то это значение будет проигнорировано.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col` | `Constant.Color` | Обязательный | Цвет, который можно установить для рисования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the base draw colour for the game. This value will affect all further drawing where appropriate, including fonts, forms, primitives and 3D. If any of those assets are drawn with their own colour value changed, this value will be ignored.

`col` — The colour to set for drawing.

</details>

**Особенности применения**

- Это повлияет на рисунок шрифтов, форм, примитивных и 3D, однако это не повлияет на спринтные изображения (изготовленные вручную или по объекту).

[Карточка темы](../Темы/Drawing.md#p-cd9dd745aa5e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_colour.htm)

## draw_set_font

`draw_set_font(font)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет определять шрифт, который будет использоваться для всего дальнейшего текстового рисунка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `font` | `Asset.GMFont` | Обязательный | Название шрифта, который нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the font to be used for all further text drawing.

`font` — The name of the font to use.

</details>

**Особенности применения**

- Шрифт должен был быть добавлен в текст игры или был создан с использованием либо font_add, font_add_sprite, либо font_add_sprite_ext.

[Карточка темы](../Темы/Drawing.md#p-c03c897bbd58) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_font.htm)

## draw_set_halign

`draw_set_halign(halign)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для приведения текста в соответствие с горизонтальной осью, и изменение горизонтального профиля приведет к изменению положения и направления, в которых будет составлен весь дополнительный текст, причем значение по умолчанию будет составлять fa_left.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `halign` | `Constant.HAlign` | Обязательный | Горизонтальное расположение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to align text along the horizontal axis and changing the horizontal alignment will change the position and direction in which all further text is drawn with the default value being fa_left.

`halign` — Horizontal alignment.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы используете эту функцию, чтобы установить горизонтальное текстовое согласование, не забудьте перенастроить его до значения по умолчанию с использованием draw_set_halign(fa_left); в конце события. В противном случае модифицированное согласование будет продолжать применяться к другому тексту, нарисованному после этого, и приведет к неожиданным смещениям.

[Карточка темы](../Темы/Drawing.md#p-a940648f9b29) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_halign.htm)

## draw_set_lighting

`draw_set_lighting(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для обеспечения всех световых эффектов. По умолчанию отключен (false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | оборудовать или отключить все освещение (true или false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to enable all lighting effects. Default is disabled (false).

`enable` — enable or disable all lighting (true or false)

</details>

[Карточка темы](../Темы/Drawing.md#p-3921a9d4c682) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_set_lighting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_set_lighting.htm)

## draw_set_svg_aa_level

`draw_set_svg_aa_level(aa)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения уровня противолевых (AA) изображений в формате SVG. Это может быть реальное значение от 0 до 1 и будет "улучшать" края этих спрайтных изображений. Заметьте, что для того, чтобы увидеть этот эффект, вы должны сначала ввести AA с помощью функции draw_enable_svg_aa().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `aa` | `Real` | Обязательный | Анти-латиметрическое значение для использования от 0 до 1. |

Подсказка имён компилятора — `draw_set_svg_aa_level(aa_level)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the anti-aliasing (AA) level for SVG format vector sprites. This can be a real value from 0 to 1 and will "smooth" the edges of these sprites. Note that to see this effect, you must first have enabled AA using the function draw_enable_svg_aa().

`aa` — The anti-aliasing value to use from 0 to 1.

</details>

[Карточка темы](../Темы/Drawing.md#p-d9fd4fdff910) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_svg_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_svg_aa_level.htm)

## draw_set_swf_aa_level

`draw_set_swf_aa_level(aa)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения уровня противополагающего (AA) для векторных изображений формата SWF. Это может быть реальное значение от 0 до 1 и будет "улучшать" края этих спрайтных изображений. Обратите внимание, что для того, чтобы увидеть этот эффект, вы должны сначала ввести AA с помощью функции draw_enable_swf_aa().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `aa` | `Real` | Обязательный | Анти-латиметрическое значение для использования от 0 до 1. |

Подсказка имён компилятора — `draw_set_swf_aa_level(aa_level)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the anti-aliasing (AA) level for SWF format vector sprites. This can be a real value from 0 to 1 and will "smooth" the edges of these sprites. Note that to see this effect, you must first have enabled AA using the function draw_enable_swf_aa().

`aa` — The anti-aliasing value to use from 0 to 1.

</details>

[Карточка темы](../Темы/Drawing.md#p-52d70f73de17) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_swf_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_swf_aa_level.htm)

## draw_set_valign

`draw_set_valign(valign)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция используется для согласования текста вдоль вертикальной оси, и изменение вертикального направления изменит положение и направление, в котором наносится весь дополнительный текст, при этом значение по умолчанию будет составлять fa_top.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `valign` | `Constant.VAlign` | Обязательный | Вертикальное соединение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to align text along the vertical axis and changing the vertical alignment will change the position and direction in which all further text is drawn, with the default value being fa_top.

`valign` — Vertical alignment.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы используете эту функцию для вертикального текстового согласования, не забудьте перенастроить ее до значения по умолчанию с использованием draw_set_valign(fa_top); в конце события. В противном случае модифицированное регулировочное соединение будет продолжать применяться к другому тексту, нарисованному после этого, и вызывать неожиданные смещения.

[Карточка темы](../Темы/Drawing.md#p-512efa5ed030) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_valign.htm)

## draw_sprite

`draw_sprite(sprite, subimg, x, y)` → `Undefined`

**Статус** — Pure=`false`.

Рисует один кадр спрайта в заданной точке с учётом начала координат спрайта. Значение −1 в аргументе кадра использует текущий image_index вызывающего экземпляра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Рама анимации (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws the given sprite and sub-image at a position within the game room.

`sprite` — The index of the sprite to draw.

`subimg` — The sub-image (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция может не работать так, как ожидалось, при использовании скелетных анимационных изображений, и вы можете обнаружить, что эта функция рисует только первую рамку по умолчанию. Вместо этого вы должны использовать функции draw_skeleton_*.
- Для спрайта вы можете использовать объектную переменную sprite_index для получения текущего спрайта, которое присвоено объектному случаю, осуществляющему код, или вы можете использовать любой другой элемент спрайта.
- На этом рисунке будет показан указанный объект-образец (sprite_index) с текущей анимацией в положении x и y объекта в комнате.

[Карточка темы](../Темы/Drawing.md#p-bf48385482ad) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite.htm)

## draw_sprite_ext

`draw_sprite_ext(sprite, subimg, x, y, xscale, yscale, rot, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует данное спрайтное изображение как в функции draw_sprite(), но с дополнительными опциями для изменения шкалы, смешивания, вращения и альфа-изображённого изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения. 0 = направо вверх, 90 = вращено против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок спрайта. c_white - это обычное изображение. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

Подсказка имён компилятора — `draw_sprite_ext(sprite,subimg,x,y,xscale,yscale,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw the given sprite as in the function draw_sprite() but with additional options to change the scale, blending, rotation and alpha of the sprite being drawn.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the sprite. 0=right way up, 90=rotated 90 degrees counter-clockwise, etc.

`colour` — The colour with which to blend the sprite. c_white is to display it normally.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- Примечание Смещение цвета рекомендуется только для цели HTML5 при включении WebGL, хотя вы все еще можете установить смешанный цвет, если он не включен и он будет смешивать скрипчатое изображение как обычное. Однако любое смешивание, совершенное таким образом, создает дубликат изображения, который затем хранится в кэше и используется, когда это требуется.
- ПРИМЕЧАНИЕ Эта функция может не работать так, как ожидалось, при использовании скелетных анимационных изображений, и вы можете обнаружить, что эта функция рисует только первую рамку по умолчанию. Вместо этого вы должны использовать функции draw_skeleton_*.
- Это будет нарисовать отведенное объекту изображение sprite с использованием его значений по умолчанию (что в основном то же самое, что и при использовании draw_self).

[Карточка темы](../Темы/Drawing.md#p-ab2a3ad7025f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_ext.htm)

## draw_sprite_general

`draw_sprite_general(sprite, subimg, left, top, width, height, x, y, xscale, yscale, rot, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция сочетает функцию draw_sprite_ext() с функцией draw_sprite_part(), добавляя в некоторые дополнительные опции смеси, чтобы каждый угол конечной части изображения можно было смешивать с отдельным цветом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `left` | `Real` | Обязательный | Положение x на рисунке верхнего левого угла зоны для рисования. |
| `top` | `Real` | Обязательный | Положение y на рисунке верхнего левого угла зоны для рисования. |
| `width` | `Real` | Обязательный | Ширина зоны для рисования. |
| `height` | `Real` | Обязательный | Высота зоны, где рисовать. |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение спрайта. 0=нормальный, 90=повернулось против часовой стрелки и т.д. |
| `c1` | `Constant.Color` | Обязательный | Цвет, с которым смешивается верхняя левая часть изображения. |
| `c2` | `Constant.Color` | Обязательный | Цвет, с которым смешивается правая верхняя часть изображения. |
| `c3` | `Constant.Color` | Обязательный | Цвет, с которым смешивается правая нижняя часть изображения. |
| `c4` | `Constant.Color` | Обязательный | Цвет, с которым смешивается нижняя левая часть изображения. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function combines the function draw_sprite_ext() with the function draw_sprite_part(), adding in some additional blending options so that each corner of the final sprite part can be blended with an individual colour.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`left` — The x position on the sprite of the top left corner of the area to draw.

`top` — The y position on the sprite of the top left corner of the area to draw.

`width` — The width of the area to draw.

`height` — The height of the area to draw.

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the sprite. 0=normal, 90=turned 90 degrees counter-clockwise, etc.

`c1` — The colour with which to blend the top left area of the sprite.

`c2` — The colour with which to blend the top right area of the sprite.

`c3` — The colour with which to blend the bottom right area of the sprite.

`c4` — The colour with which to blend the bottom left area of the sprite.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- Примечание Смещение цвета рекомендуется только для цели HTML5 при включении WebGL, хотя вы все еще можете установить смешанный цвет, если он не включен и он будет смешивать скрипчатое изображение как нормальное. Однако все смешивание таким образом создает дублирующий спрайт изображения, который затем хранится в кэше и используется, когда это требуется.
- ПРИМЕЧАНИЕ Эта функция может не работать так, как ожидалось, при использовании скелетных анимационных изображений, и вы можете обнаружить, что эта функция рисует только первую рамку по умолчанию. Вместо этого вы должны использовать функции draw_skeleton_*.
- ПРИМЕЧАНИЕ При рисовании с этой функцией sprite изображения х смещений и y не учитывается, а часть sprite изображения нарисуется с верхним левым углом в указанном положении x/y в комнате.
- Заметьте, что применение цветов к углам может выглядеть не так, как вы ожидали из-за того, как рисуются изображения.
- На каждом изображении градиенты не тянутся гладко по всему прямоугольнику и, как представляется, делятся на половинки.

[Карточка темы](../Темы/Drawing.md#p-f6426622e1b0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_general.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_general.htm)

## draw_sprite_part

`draw_sprite_part(sprite, subimg, left, top, width, height, x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать часть изображения в данном положении в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `left` | `Real` | Обязательный | Положение x на рисунке верхнего левого угла зоны для рисования. |
| `top` | `Real` | Обязательный | Положение y на рисунке верхнего левого угла зоны для рисования. |
| `width` | `Real` | Обязательный | Ширина зоны для рисования. |
| `height` | `Real` | Обязательный | Высота зоны, где рисовать. |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw part of any sprite at a given position within the room.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`left` — The x position on the sprite of the top left corner of the area to draw.

`top` — The y position on the sprite of the top left corner of the area to draw.

`width` — The width of the area to draw.

`height` — The height of the area to draw.

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

</details>

**Особенности применения**

- Как и в draw_sprite, вы указываете спрайт и анимационный рамок для рисования, затем вы даете относительные координаты той части спрайта, которую вы хотите нарисовать.
- Ниже приводится пример того, как это работает:
- Это нарисует отведенный объекту изображение спрайта (sprite_index) на его нынешнем раме анимации (image_index), однако он будет брить 4px по ширине с обеих сторон и 8 пикселей по высоте от нижней части оригинального изображения пикселя 24x24.

[Карточка темы](../Темы/Drawing.md#p-cbadb8763d13) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part.htm)

## draw_sprite_part_ext

`draw_sprite_part_ext(sprite, subimg, left, top, width, height, x, y, xscale, yscale, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует часть выбранного изображения спрайта в данном положении по тем же правилам, что и согласно draw_sprite_part(), только сейчас вы можете масштабировать эту часть, смешивать с ней цвет или менять ее альфа при рисовании на экране (так же, как и при рисовании рисунка спрайта с draw_sprite_ext()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `left` | `Real` | Обязательный | Положение x на рисунке верхнего левого угла зоны для рисования. |
| `top` | `Real` | Обязательный | Положение y на рисунке верхнего левого угла зоны для рисования. |
| `width` | `Real` | Обязательный | Ширина зоны для рисования. |
| `height` | `Real` | Обязательный | Высота зоны, где рисовать. |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок спрайта. c_white - это обычное изображение. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

Подсказка имён компилятора — `draw_sprite_part_ext(sprite,subimg,left,top,width,height,x,y,xscale,yscale,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw a part of the chosen sprite at the given position following the same rules as per draw_sprite_part(), only now you can scale the part, blend a colour with it, or change its alpha when drawing it to the screen (the same as when drawing a sprite with draw_sprite_ext()).

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`left` — The x position on the sprite of the top left corner of the area to draw.

`top` — The y position on the sprite of the top left corner of the area to draw.

`width` — The width of the area to draw.

`height` — The height of the area to draw.

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`colour` — The colour with which to blend the sprite. c_white is to display it normally.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При рисовании с этой функцией х sprite изображения и y смещения проигнорированы, и часть sprite изображения будет нарисована с левым верхним углом в указанном положении (x, y) в комнате.
- ПРИМЕЧАНИЕ Эта функция полезна только для биткартографических изображений и не будет работать с векторными или SSPON (Spine) спрайтными изображениями.
- Примечание Смешивание цветов рекомендуется только для цели HTML5 при включении WebGL, хотя вы все еще можете установить смешанный цвет, если он не включен и он будет смешивать скрипчатое изображение как обычное. Однако все смешивание таким образом создает дублирующее спрайтное изображение, которое затем хранится в кэше и используется, когда это требуется.
- Вы должны отметить, что если страница текстуры допускает автоматическую урожаю, то эта функция может не работать так, как ожидалось, поскольку дополнительное "пустое" пространство вокруг спрайта будет удалено для создания страницы текстуры.

[Карточка темы](../Темы/Drawing.md#p-0ebad056cdf4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part_ext.htm)

## draw_sprite_pos

`draw_sprite_pos(sprite, subimg, x1, y1, x2, y2, x3, y3, x4, y4, alpha)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать изображение, искаженное над зоной, определенной четырьмя углами координат.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x1` | `Real` | Обязательный | Первая х-координация. |
| `y1` | `Real` | Обязательный | Первая y координирует. |
| `x2` | `Real` | Обязательный | Вторая х-координация. |
| `y2` | `Real` | Обязательный | Вторая y координирует. |
| `x3` | `Real` | Обязательный | Третья х координирует. |
| `y3` | `Real` | Обязательный | Третья y координирует. |
| `x4` | `Real` | Обязательный | Четвертый x координаты. |
| `y4` | `Real` | Обязательный | Четвёртый y координирует. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a sprite distorted over the area defined by the four corner coordinates.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x1` — The first x coordinate.

`y1` — The first y coordinate.

`x2` — The second x coordinate.

`y2` — The second y coordinate.

`x3` — The third x coordinate.

`y3` — The third y coordinate.

`x4` — The fourth x coordinate.

`y4` — The fourth y coordinate.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- Вышеупомянутое изображение предназначено только для иллюстрации, и если вы используете эту функцию на рисунке, вы получите разные результаты и сможете испытать текстуру "слышущего" из-за того, как спринтное изображение создается из четырёх примитивных веществ.
- ПРИМЕЧАНИЕ Эта функция полезна только для биткартографических изображений и не будет работать с векторными или SSPON (Spine) спрайтными изображениями.
- ПРИМЕЧАНИЕ При использовании этой функции вы должны отключить автоматическую установку для текстовых страниц.

[Карточка темы](../Темы/Drawing.md#p-f07141adb677) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_pos.htm)

## draw_sprite_stretched

`draw_sprite_stretched(sprite, subimg, x, y, w, h)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция берет спринтный элемент изображения и растянут его над данной шириной и высотой, так что он занимает эту область.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `w` | `Real` | Обязательный | Ширина зоны, на которой будет протянуто изображение спрайта, будет занята. |
| `h` | `Real` | Обязательный | Высота зоны, на которой будет протянуто изображение спрайта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes a sprite asset and stretches it over the given width and height so that it occupies that area.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`w` — The width of the area the stretched sprite will occupy.

`h` — The height of the area the stretched sprite will occupy.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При рисовании с этой функцией спрайтное изображение x смещение и y (или происхождение) игнорируются, а спринтное изображение нарисуется с левым верхним углом в указанном положении x/y в комнате.
- Это нарисует выбранное изображение объекта и его анимационный рамок с левым углом в позиции объекта x/y.

[Карточка темы](../Темы/Drawing.md#p-c1195fc1876d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched.htm)

## draw_sprite_stretched_ext

`draw_sprite_stretched_ext(sprite, subimg, x, y, w, h, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция точно такая же, как и функция draw_sprite_stretched(), с дополнительной способностью устанавливать цветовую смесь и альфа-значение для рисунка спрайта (аналогично функции draw_sprite_ext()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `w` | `Real` | Обязательный | Ширина зоны, на которой будет протянуто изображение спрайта, будет занята. |
| `h` | `Real` | Обязательный | Высота зоны, на которой будет протянуто изображение спрайта. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок спрайта. c_white - это обычное изображение. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

Подсказка имён компилятора — `draw_sprite_stretched_ext(sprite,subimg,x,y,w,h,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function does exactly the same as the draw_sprite_stretched() function with the added ability to set the colour blending and alpha value for the sprite when it is drawn (similar to the function draw_sprite_ext()).

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`w` — The width of the area the stretched sprite will occupy.

`h` — The height of the area the stretched sprite will occupy.

`colour` — The colour with which to blend the sprite. c_white is to display it normally.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При рисовании с этой функцией спрайтное изображение x смещение и y (или происхождение) игнорируются, а спринтное изображение нарисуется с левым верхним углом в указанном положении x/y в комнате.
- Примечание Смещение цвета рекомендуется только для цели HTML5 при включении WebGL, хотя вы все еще можете установить смешанный цвет, если он не включен и он будет смешивать скрипчатое изображение как нормальное. Однако все смешивание таким образом создает дублирующий спрайт изображения, который затем хранится в кэше и используется, когда это требуется.
- Это нарисует выбранное изображение объекта и его анимационный рамок с левым углом в позиции объекта x/y.

[Карточка темы](../Темы/Drawing.md#p-9349a08393d5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched_ext.htm)

## draw_sprite_tiled

`draw_sprite_tiled(sprite, subimg, x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет иметь спринтное изображение и затем многократно наклеивать его по всему виду (или комнату, если вид не определен), начиная с координат, которые вы даете в функции. Нажатие основано на ширине и высоте спрайта изображения, как определено переменными спрайтного изображения объекта, осуществляющего код. Эта функция предназначена только для 2D (ортографических) проекций и не будет работать правильно, когда используется 3D фотоаппаратура.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take a sprite and then repeatedly tile it across the whole view (or room if no view is defined), starting from the coordinates that you give in the function. Tiling is based on the width and height of the sprite as defined by the sprite variables of the instance running the code. This function is for 2D (orthographic) projections only, and will not work correctly when a 3D camera projection is used.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

</details>

**Особенности применения**

- Это нарисует выбранный объект-образец (sprite_index) и его текущую структуру анимации (image_index) в точках объекта имеют положение x и y, и расщепляется горизонтально и вертикально по всему виду.

[Карточка темы](../Темы/Drawing.md#p-73b2c39b3e9d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled.htm)

## draw_sprite_tiled_ext

`draw_sprite_tiled_ext(sprite, subimg, x, y, xscale, yscale, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет иметь спринтное изображение, а затем многократно наклеивать его по всему виду (или комнату, если вид не определен), начиная с координат, которые вы даете в функции, и с каждой плиткой в масштабе, цвет в смеси и с альфа, которую вы определяете (эти свойства аналогичны свойствам, используемым в draw_sprite_ext()). Эта функция предназначена только для 2D (ортографических) проекций и не будет работать правильно, когда используется 3D проекция камеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `subimg` | `Real` | Обязательный | Подим (рамка) спрайта для рисования (image_index или -1 коррелирует с текущей структурой анимации в объекте). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта: множитель, где 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта. Множитель, где 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок спрайта. c_white - это обычное изображение. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

Подсказка имён компилятора — `draw_sprite_tiled_ext(sprite,subimg,x,y,xscale,yscale,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take a sprite and then repeatedly tile it across the whole view (or room if no view is defined), starting from the coordinates that you give in the function and with each tile scaled, colour blended and with the alpha that you define (these properties are the same as those used in draw_sprite_ext()). This function is for 2D (orthographic) projections only, and will not work correctly when a 3D camera projection is used.

`sprite` — The index of the sprite to draw.

`subimg` — The subimg (frame) of the sprite to draw (image_index or -1 correlate to the current frame of animation in the object).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite. A multiplier, where 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite. A multiplier, where 1 = normal scaling, 0.5 is half, etc.

`colour` — The colour with which to blend the sprite. c_white is to display it normally.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- Примечание Смещение цвета рекомендуется только для цели HTML5 при включении WebGL, хотя вы все еще можете установить смешанный цвет, если он не включен и он будет смешивать скрипчатое изображение как нормальное. Однако все смешивание таким образом создает дублирующий спрайт изображения, который затем хранится в кэше и используется, когда это требуется.
- Это нарисует выбранный объект-образец (sprite_index) и его текущую структуру анимации (image_index) в точках х и у, но в два раза больше обычного размера, смешанный красный и с половиной обычного альфа.

[Карточка темы](../Темы/Drawing.md#p-3bfa5c91f239) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled_ext.htm)

## draw_surface

`draw_surface(id, x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно рисовать поверхность в заданном положении внутри помещения, причем верхний левый угол изображения нарисован в указанном положении x/y.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw a surface at a given position within the room, with the top-left corner of the image being drawn at the specified x/y position.

`id` — The unique ID value of the surface to draw.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.

[Карточка темы](../Темы/Drawing.md#p-6fa1327342bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface.htm)

## draw_surface_ext

`draw_surface_ext(id, x, y, xscale, yscale, rot, col, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует указанную поверхность, как и в функции draw_surface(), но с дополнительными вариантами изменения шкалы, смеси, вращения и альфа нарисованной поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |
| `xscale` | `Real` | Обязательный | Горизонтальный масштаб. |
| `yscale` | `Real` | Обязательный | Вертикальный масштаб. |
| `rot` | `Real` | Обязательный | Вращение или угол для рисования поверхности. |
| `col` | `Constant.Color` | Обязательный | Цвет, с которым смешивается поверхность. |
| `alpha` | `Real` | Обязательный | Альфа-прозрачность для рисования поверхности. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw the given surface as in the function draw_surface() but with additional options to change the scale, blending, rotation and alpha of the surface being drawn.

`id` — The unique ID value of the surface to draw.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

`xscale` — The horizontal scale.

`yscale` — The vertical scale.

`rot` — The rotation or angle to draw the surface.

`col` — The colour with which to blend the surface.

`alpha` — The alpha transparency for drawing the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Изменение этих дополнительных вариантов никоим образом не изменяет ресурс (только как он используется).

[Карточка темы](../Темы/Drawing.md#p-52553d3f0b17) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_ext.htm)

## draw_surface_general

`draw_surface_general(id, left, top, w, h, x, y, xscale, yscale, rot, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция сочетает функцию draw_surface_ext() с функцией draw_surface_part(), добавляя некоторые дополнительные варианты смеси, с тем чтобы каждый угол конечной поверхности можно было смешивать с отдельным цветом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `left` | `Real` | Обязательный | 3.7.6.1.1 левое положение на поверхности той части, которую надлежит отобрать. |
| `top` | `Real` | Обязательный | 3.1.2 верхнее положение на поверхности той части, которую надлежит отобрать. |
| `w` | `Real` | Обязательный | Ширина рисунка слева. |
| `h` | `Real` | Обязательный | Высота части, которую следует рисовать, сверху. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование, чтобы нарисовать поверхность. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование, чтобы нарисовать поверхность. |
| `rot` | `Real` | Обязательный | Вращение или угол, с помощью которого можно нарисовать поверхность. |
| `c1` | `Constant.Color` | Обязательный | Цвет верхнего левого угла поверхности. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего правого угла поверхности. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижнего правого угла поверхности. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижнего левого угла поверхности. |
| `alpha` | `Real` | Обязательный | Альфа-прозрачность, чтобы нарисовать поверхность... |

Подсказка имён компилятора — `draw_surface_general(id,left,top,width,height,x,y,xscale,yscale,rot,c1,c2,c3,c4,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function combines the function draw_surface_ext() with the function draw_surface_part(), adding in some additional blending options so that each corner of the final surface part can be blended with an individual colour.

`id` — The unique ID value of the surface to draw.

`left` — The left position in the surface of the part to be drawn.

`top` — The top position in the surface of the part to be drawn.

`w` — The width of the part to be draw, from left.

`h` — The height of the part to be draw, from top.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

`xscale` — The horizontal scaling to draw the surface with.

`yscale` — The vertical scaling to draw the surface with.

`rot` — The rotation or angle to draw the surface with.

`c1` — The colour of the top left corner of the surface.

`c2` — The colour of the top right corner of the surface.

`c3` — The colour of the bottom right corner of the surface.

`c4` — The colour of the bottom left corner of the surface.

`alpha` — The alpha transparency to draw the surface with..

</details>

**Особенности применения**

- Для цели HTML5 не имеется градиента градуса, если только не установлен веб-GL.
- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Это нарисует площадь пикселя 32x32 из 8x8 пикселей на поверхности.

[Карточка темы](../Темы/Drawing.md#p-13876de737e9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_general.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_general.htm)

## draw_surface_part

`draw_surface_part(id, left, top, w, h, x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать часть любой поверхности в заданном положении в помещении. Как и с draw_surface() вы можете указать поверхность, но затем вам нужно указать относительные координаты в поверхности зоны для выбора рисунка. Это означает, что левое положение 0 и верхнее положение 0 будут верхним левым углом поверхности и все дальнейшие координаты должны быть взяты из этого положения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `left` | `Real` | Обязательный | 3.7.6.1.1 левое положение на поверхности той части, которую надлежит отобрать. |
| `top` | `Real` | Обязательный | 3.1.2 верхнее положение на поверхности той части, которую надлежит отобрать. |
| `w` | `Real` | Обязательный | Ширина рисунка слева. |
| `h` | `Real` | Обязательный | Высота части, которую надлежит отобрать, сверху. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |

Подсказка имён компилятора — `draw_surface_part(id,left,top,width,height,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw part of any surface at a given position within the room. As with draw_surface() you can specify a surface, but you then need to specify the relative coordinates within the surface of an area to select for drawing. This means that a left position of 0 and a top position of 0 would be the top left corner of the surface and all further coordinates should be taken from that position.

`id` — The unique ID value of the surface to draw.

`left` — The left position in the surface of the part to be drawn.

`top` — The top position in the surface of the part to be drawn.

`w` — The width of the part to be draw, from left.

`h` — The height of the part to be drawn, from top.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Как и в случае с draw_surface, вы можете указать поверхность, но затем вам нужно указать относительные координаты в поверхности зоны для выбора рисунка.
- Это нарисует площадь 32x32 8px на 8px сверху левой поверхности, индексированной в серфе, в позиции объекта (x, y).

[Карточка темы](../Темы/Drawing.md#p-e714d95ab17a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part.htm)

## draw_surface_part_ext

`draw_surface_part_ext(id, left, top, w, h, x, y, xscale, yscale, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует часть выбранной поверхности в заданном положении, следуя тем же правилам, что и согласно draw_surface_part(), только сейчас вы можете масштабировать эту часть, смешивать с ней цвет или менять ее альфа при рисовании на экране (так же, как и при рисовании поверхности с draw_surface_ext()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `left` | `Real` | Обязательный | 3.7.6.1.1 левое положение на поверхности той части, которую надлежит отобрать. |
| `top` | `Real` | Обязательный | 3.1.2 верхнее положение на поверхности той части, которую надлежит отобрать. |
| `w` | `Real` | Обязательный | Ширина рисунка слева. |
| `h` | `Real` | Обязательный | Высота части, которую надлежит отобрать, сверху. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |
| `xscale` | `Real` | Обязательный | Необходимо произвести горизонтальную масштабацию этой части. |
| `yscale` | `Real` | Обязательный | Необходимо произвести вертикальное масштабирование этой части. |
| `colour` | `Constant.Color` | Обязательный | Цвет, смешанный с частью, должен быть вычислен. |
| `alpha` | `Real` | Обязательный | Следует использовать альфа-транспарентность этой части. |

Подсказка имён компилятора — `draw_surface_part_ext(id,left,top,width,height,x,y,xscale,yscale,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw a part of the chosen surface at the given position following the same rules as per draw_surface_part(), only now you can scale the part, blend a colour with it, or change its alpha when drawing it to the screen (the same as when drawing a surface with draw_surface_ext()).

`id` — The unique ID value of the surface to draw.

`left` — The left position in the surface of the part to be drawn.

`top` — The top position in the surface of the part to be drawn.

`w` — The width of the part to be draw, from left.

`h` — The height of the part to be drawn, from top.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

`xscale` — The horizontal scaling the part should be drawn with.

`yscale` — The vertical scaling the part should be drawn with.

`colour` — The colour blending the part should be drawn with.

`alpha` — The alpha transparency the part should be drawn with.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Это нарисует площадь пикселя 32x32 из 8x8 пикселей на поверхности, индексируемой в переменном серфе.

[Карточка темы](../Темы/Drawing.md#p-a0dcfcb9e3d2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part_ext.htm)

## draw_surface_stretched

`draw_surface_stretched(id, x, y, w, h)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция просто берет поверхность и растянут ее над данной шириной и высотой, чтобы она занимала площадь. Как и в случае с draw_surface() вы можете указать поверхность, а затем положение x/y в комнате для рисования поверхности на и, наконец, ширину и высоту (которые должны быть пикселями).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |
| `w` | `Real` | Обязательный | Ширина, на которую можно рисовать поверхность. |
| `h` | `Real` | Обязательный | Высота, на которой можно рисовать поверхность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function simply takes a surface and stretches it over the given width and height so that it occupies the area. As with draw_surface() you can specify a surface and then the x / y position in the room for the surface to be drawn at and finally a width and a height (which must be pixel values).

`id` — The unique ID value of the surface to draw.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

`w` — The width at which to draw the surface.

`h` — The height at which to draw the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Это нарисует поверхность, индексируемую в переменном серфе, с левым верхним углом на 10, 10.

[Карточка темы](../Темы/Drawing.md#p-b00f824985c5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched.htm)

## draw_surface_stretched_ext

`draw_surface_stretched_ext(id, x, y, w, h, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция в точности аналогична функции draw_surface_stretched() с дополнительной способностью устанавливать цветовую смесь и альфа-значение для поверхности, когда она нарисована (аналогично функции draw_surface_ext()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |
| `w` | `Real` | Обязательный | Ширина, на которую можно рисовать поверхность. |
| `h` | `Real` | Обязательный | Высота, на которой можно рисовать поверхность. |
| `colour` | `Constant.Color` | Обязательный | Цвет, которым окрашивается поверхность. |
| `alpha` | `Real` | Обязательный | Альфа, с которой смешивается поверхность. |

Подсказка имён компилятора — `draw_surface_stretched_ext(id,x,y,w,h,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function does exactly the same as the draw_surface_stretched() function with the added ability to set the colour blending and alpha value for the surface when it is drawn (similar to the function draw_surface_ext()).

`id` — The unique ID value of the surface to draw.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

`w` — The width at which to draw the surface.

`h` — The height at which to draw the surface.

`colour` — The colour with which to colour the surface.

`alpha` — The alpha with which to blend the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Это нарисует указанную поверхность с верхним левым углом в положении объекта (x, y), растянутой для того, чтобы занять площадь 200x200 пикселей, без смешивания, но частично прозрачной.

[Карточка темы](../Темы/Drawing.md#p-9e23a2ffd7a6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched_ext.htm)

## draw_surface_tiled

`draw_surface_tiled(id, x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет занимать поверхность и затем многократно бить ее по всей комнате, начиная с координат, которые вы даете в функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `x` | `Real` | Обязательный | Положение x места для рисования поверхности. |
| `y` | `Real` | Обязательный | Положение y, где можно нарисовать поверхность. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take a surface and then repeatedly tile it across the whole room, starting from the coordinates that you give in the function.

`id` — The unique ID value of the surface to draw.

`x` — The x position of where to draw the surface.

`y` — The y position of where to draw the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Это нарисует поверхность, индексированную в серфе, в собственном положении объекта x и y, в каждой точке комнаты.

[Карточка темы](../Темы/Drawing.md#p-d1cc555df106) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled.htm)

## draw_surface_tiled_ext

`draw_surface_tiled_ext(id, x, y, xscale, yscale, col, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет иметь поверхность, а затем несколько раз заклеивать ее по всей комнате, начиная с координат, которые вы даете в функции, и с каждой картошки в масштабе, цвет в смеси и с альфа, которую вы определяете (эти свойства аналогичны свойствам, используемым в draw_surface_ext()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Surface` | Обязательный | Уникальное идентификационное значение поверхности для рисования. |
| `x` | `Real` | Обязательный | Координаты x того, где рисовать поверхность. |
| `y` | `Real` | Обязательный | Координаты y, где рисовать поверхность. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование поверхности. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование поверхности. |
| `col` | `Constant.Color` | Обязательный | Цвет, с которым смешивается поверхность. |
| `alpha` | `Real` | Обязательный | Альфа поверхности. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will take a surface and then repeatedly tile it across the whole room, starting from the coordinates that you give in the function and with each tile scaled, colour blended and with the alpha that you define (these properties are the same as those used in draw_surface_ext()).

`id` — The unique ID value of the surface to draw.

`x` — The x coordinate of where to draw the surface.

`y` — The y coordinate of where to draw the surface.

`xscale` — The horizontal scaling of the surface.

`yscale` — The vertical scaling of the surface.

`col` — The colour with which to blend the surface.

`alpha` — The alpha of the surface.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Это нарисует поверхность, индексируемую в серфе в собственном положении объекта x и y, удвоит свой размер и утилизирует во всех направлениях комнаты, а также смешивается с красным цветом и частично прозрачным.

[Карточка темы](../Темы/Drawing.md#p-3492aa64f0d0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled_ext.htm)

## draw_text

`draw_text(x, y, string)` → `Undefined`

**Статус** — Pure=`false`.

Рисует текст в указанной точке, используя текущие шрифт, цвет и выравнивание. Числовое значение можно явно преобразовать в строку через string().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw any string at any position within the room (for drawing real numbers you should use the string() function to convert them into text).

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

</details>

**Особенности применения**

- Использовать функцию строки для преобразования реальных чисел в текст для рисования и + для комбинирования строк.

[Карточка темы](../Темы/Drawing.md#p-e88d699c40d3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text.htm)

## draw_text_color

`draw_text_color(x, y, string, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция будет рисовать текст таким же образом, как draw_text(), только сейчас вы можете выбрать цвета для раскраски текста, а также альфа-значение, и эти новые значения будут использованы вместо цвета основы рисунка и альфа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней правой части нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижнего левого текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw text in a similar way to draw_text(), only now you can choose the colors to use for coloring the text as well as the alpha value, and these new values will be used instead of the base drawing color and alpha.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`c1` — The color for the top left of the drawn text.

`c2` — The color for the top right of the drawn text.

`c3` — The color for the bottom right of the drawn text.

`c4` — The color for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Для цели HTML5 не имеется градиента смеси, если только не установлен веб-GL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все сочетания таким образом создают дублирующий шрифт, который затем хранится в кэше и используется, когда это необходимо, что далеко от оптимального и если вы используете несколько изменений цвета, то это замедляет ваши игры.

[Карточка темы](../Темы/Drawing.md#p-e7eeeae17f13) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_colour.htm)

## draw_text_colour

`draw_text_colour(x, y, string, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция будет рисовать текст таким же образом, как draw_text(), только сейчас вы можете выбрать цвета для окраски текста, а также альфа-значение, и эти новые значения будут использоваться вместо цвета базового рисунка и альфа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней части справа от нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижней части слева от нарисованного текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw text in a similar way to draw_text(), only now you can choose the colours to use for colouring the text as well as the alpha value, and these new values will be used instead of the base drawing colour and alpha.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`c1` — The colour for the top left of the drawn text.

`c2` — The colour for the top right of the drawn text.

`c3` — The colour for the bottom right of the drawn text.

`c4` — The colour for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Для цели HTML5 не имеется градиента смеси, если только не установлен веб-GL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все сочетания таким образом создают дублирующий шрифт, который затем хранится в кэше и используется, когда это необходимо, что далеко от оптимального и если вы используете несколько изменений цвета, то это замедляет ваши игры.

[Карточка темы](../Темы/Drawing.md#p-e7eeeae17f13) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_colour.htm)

## draw_text_ext

`draw_text_ext(x, y, string, sep, w)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует текст таким же образом, как draw_text(), только сейчас вы можете установить пространство между каждой строкой текста - если текст занимает более одной строчки - и ограничить ширину (в пикселях) строки на строку, так что если какая-либо строка превысит это значение, GameMaker автоматически разделит текст на следующую строку в ближайшем доступном белом пространстве (если текст не имеет белых пространств, то он перегружит это максимальное значение ширины).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста. |
| `w` | `Real` | Обязательный | Максимальная ширина в пикселях струн перед разрывом линии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw text in a similar way to draw_text(), only now you can set the space between each line of text - should the text occupy more than one line - and limit the width (in pixels) of the string per line so that should any line exceed this value, GameMaker will automatically split the text to the next line at the nearest available white-space (if the text has no white-spaces then it will overrun this maximum width value).

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`sep` — The distance in pixels between lines of text.

`w` — The maximum width in pixels of the string before a line break.

</details>

**Особенности применения**

- Любое белое пространство, установленное в начале строки (или в начале новой линии), не будет учитываться в направлении максимальной ширины и будет функционировать в качестве отрезка для линии.
- Значение -1 для аргумента о разделении линии будет по умолчанию отделять от высоты символа "М" выбранного шрифта.

[Карточка темы](../Темы/Drawing.md#p-a1735a0e20a8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext.htm)

## draw_text_ext_color

`draw_text_ext_color(x, y, string, sep, w, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_ext() и draw_text_color(), что позволяет вам определить градиентные цвета для текста, а также расстояние линии и максимальную ширину на линию вместе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста. |
| `w` | `Real` | Обязательный | Максимальная ширина в пикселях струн перед разрывом линии. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней правой части нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижнего левого текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_ext() and draw_text_color() functions, permitting you to define gradient colors for text as well as the line spacing and maximum width per line all together.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`sep` — The distance in pixels between lines of text.

`w` — The maximum width in pixels of the string before a line break.

`c1` — The color for the top left of the drawn text.

`c2` — The color for the top right of the drawn text.

`c3` — The color for the bottom right of the drawn text.

`c4` — The color for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- Примечание Смешивание градиента не доступно для цели HTML5, если только не установлен WebGL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все смешивание таким образом создает дублирующий шрифт, который затем хранится в кэше и используется, когда это требуется, что далеко от оптимального, и если вы используете несколько изменений цвета, то это замедляет ваши игры.

[Карточка темы](../Темы/Drawing.md#p-04e6805f0354) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_colour.htm)

## draw_text_ext_colour

`draw_text_ext_colour(x, y, string, sep, w, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_ext() и draw_text_colour(), что позволяет вам определить градиентные цвета для текста, а также расстояние линии и максимальную ширину на линию вместе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста. |
| `w` | `Real` | Обязательный | Максимальная ширина в пикселях струн перед разрывом линии. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней части справа от нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижней части слева от нарисованного текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_ext() and draw_text_colour() functions, permitting you to define gradient colours for text as well as the line spacing and maximum width per line all together.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`sep` — The distance in pixels between lines of text.

`w` — The maximum width in pixels of the string before a line break.

`c1` — The colour for the top left of the drawn text.

`c2` — The colour for the top right of the drawn text.

`c3` — The colour for the bottom right of the drawn text.

`c4` — The colour for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- Примечание Смешивание градиента не доступно для цели HTML5, если только не установлен WebGL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все смешивание таким образом создает дублирующий шрифт, который затем хранится в кэше и используется, когда это требуется, что далеко от оптимального, и если вы используете несколько изменений цвета, то это замедляет ваши игры.

[Карточка темы](../Темы/Drawing.md#p-04e6805f0354) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_colour.htm)

## draw_text_ext_transformed

`draw_text_ext_transformed(x, y, string, sep, w, xscale, yscale, angle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_ext() и draw_text_transformed(), что позволяет вам масштабировать и поворачивать текст, сохраняя определенное расстояние между линией и максимальную ширину на линию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста. |
| `w` | `Real` | Обязательный | Максимальная ширина в пикселях струн перед разрывом линии. |
| `xscale` | `Real` | Обязательный | Горизонтальный масштаб. |
| `yscale` | `Real` | Обязательный | Вертикальный масштаб. |
| `angle` | `Real` | Обязательный | Угол текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_ext() and draw_text_transformed() functions, permitting you to scale and rotate text while maintaining a specific line spacing and maximum width per line.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`sep` — The distance in pixels between lines of text.

`w` — The maximum width in pixels of the string before a line break.

`xscale` — The horizontal scale.

`yscale` — The vertical scale.

`angle` — The angle of the text.

</details>

[Карточка темы](../Темы/Drawing.md#p-6b368550ae96) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed.htm)

## draw_text_ext_transformed_color

`draw_text_ext_transformed_color(x, y, string, sep, w, xscale, yscale, angle, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция представляет собой сочетание базовой функции draw_text() с функцией draw_text_ext(), draw_text_transformed() и draw_text_color().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста. |
| `w` | `Real` | Обязательный | Максимальная ширина в пикселях струн перед разрывом линии. |
| `xscale` | `Real` | Обязательный | Горизонтальный масштаб. |
| `yscale` | `Real` | Обязательный | Вертикальный масштаб. |
| `angle` | `Real` | Обязательный | Угол текста. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней правой части нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижнего левого текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_ext(), draw_text_transformed() and draw_text_color() functions.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`sep` — The distance in pixels between lines of text.

`w` — The maximum width in pixels of the string before a line break.

`xscale` — The horizontal scale.

`yscale` — The vertical scale.

`angle` — The angle of the text.

`c1` — The color for the top left of the drawn text.

`c2` — The color for the top right of the drawn text.

`c3` — The color for the bottom right of the drawn text.

`c4` — The color for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Для цели HTML5 не имеется градиента смеси, если только не установлен веб-GL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все сочетания таким образом создают дублирующий шрифт, который затем хранится в кэше и используется, когда это необходимо, что далеко от оптимального и если вы используете несколько изменений цвета, то это замедляет ваши игры.
- Этот текст будет рисовать синим или темно-синим уклоном вниз, на месте (200 200 200) в комнате, поворачивая вверх ногами и на половине обычного размера шрифта.

[Карточка темы](../Темы/Drawing.md#p-61d4430f679e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed_colour.htm)

## draw_text_ext_transformed_colour

`draw_text_ext_transformed_colour(x, y, string, sep, w, xscale, yscale, angle, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция представляет собой сочетание базовой функции draw_text() с функцией draw_text_ext(), draw_text_transformed() и draw_text_colour().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `sep` | `Real` | Обязательный | Расстояние в пикселях между строк текста. |
| `w` | `Real` | Обязательный | Максимальная ширина в пикселях струн перед разрывом линии. |
| `xscale` | `Real` | Обязательный | Горизонтальный масштаб. |
| `yscale` | `Real` | Обязательный | Вертикальный масштаб. |
| `angle` | `Real` | Обязательный | Угол текста. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней части справа от нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижней части слева от нарисованного текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_ext(), draw_text_transformed() and draw_text_colour() functions.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`sep` — The distance in pixels between lines of text.

`w` — The maximum width in pixels of the string before a line break.

`xscale` — The horizontal scale.

`yscale` — The vertical scale.

`angle` — The angle of the text.

`c1` — The colour for the top left of the drawn text.

`c2` — The colour for the top right of the drawn text.

`c3` — The colour for the bottom right of the drawn text.

`c4` — The colour for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Для цели HTML5 не имеется градиента смеси, если только не установлен веб-GL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все сочетания таким образом создают дублирующий шрифт, который затем хранится в кэше и используется, когда это необходимо, что далеко от оптимального и если вы используете несколько изменений цвета, то это замедляет ваши игры.
- Этот текст будет рисовать синим или темно-синим уклоном вниз, на месте (200 200 200) в комнате, поворачивая вверх ногами и на половине обычного размера шрифта.

[Карточка темы](../Темы/Drawing.md#p-61d4430f679e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed_colour.htm)

## draw_text_transformed

`draw_text_transformed(x, y, string, xscale, yscale, angle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет рисовать текст таким же образом, как draw_text(), только сейчас вы можете выбрать масштаб вдоль горизонтальной или вертикальной оси (эффективно растянуть или сократить его) и также иметь GameMaker рисунок под углом (где 0 является нормальным и каждая градуса над 0 поворачивает текст против часовой стрелки).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `xscale` | `Real` | Обязательный | Горизонтальная шкала (по умолчанию 1). |
| `yscale` | `Real` | Обязательный | Вертикальная шкала (по умолчанию 1). |
| `angle` | `Real` | Обязательный | Угол текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw text in a similar way to draw_text(), only now you can choose to scale the text along the horizontal or vertical axis (effectively stretching or shrinking it) and also have GameMaker draw it at an angle (where 0 is normal and every degree over 0 rotates the text anti-clockwise).

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`xscale` — The horizontal scale (default 1).

`yscale` — The vertical scale(default 1).

`angle` — The angle of the text.

</details>

[Карточка темы](../Темы/Drawing.md#p-4c2969720032) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed.htm)

## draw_text_transformed_color

`draw_text_transformed_color(x, y, string, xscale, yscale, angle, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_transformed() и draw_text_color(), что позволяет вам масштабировать и поворачивать текст, а также раскрасить его с градиентным наполнением и изменить его альфа-значение, игнорируя исходные альфа и цветовые настройки для рисунка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `xscale` | `Real` | Обязательный | Горизонтальный масштаб. |
| `yscale` | `Real` | Обязательный | Вертикальный масштаб. |
| `angle` | `Real` | Обязательный | Угол текста. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней правой части нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижнего левого текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_transformed() and draw_text_color() functions, permitting you to scale and rotate text as well as color it with a gradient fill and change its alpha value, ignoring the base alpha and color settings for drawing.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`xscale` — The horizontal scale.

`yscale` — The vertical scale.

`angle` — The angle of the text.

`c1` — The color for the top left of the drawn text.

`c2` — The color for the top right of the drawn text.

`c3` — The color for the bottom right of the drawn text.

`c4` — The color for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- Примечание Смешивание градиента не доступно для цели HTML5, если только не установлен WebGL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все смешивание таким образом создает дублирующий шрифт, который затем хранится в кэше и используется, когда это требуется, что далеко от оптимального, и если вы используете несколько изменений цвета, то это замедляет ваши игры.

[Карточка темы](../Темы/Drawing.md#p-4fcfd9fe19f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed_colour.htm)

## draw_text_transformed_colour

`draw_text_transformed_colour(x, y, string, xscale, yscale, angle, c1, c2, c3, c4, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_transformed() и draw_text_colour(), что позволяет вам масштабировать и поворачивать текст, а также раскрасить его с градиентным наполнением и менять значение альфа, игнорируя исходные альфа и цветовые параметры рисунка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x нарисованной строки. |
| `y` | `Real` | Обязательный | Координаты y нарисованной строки. |
| `string` | `Any` | Обязательный | Строка, чтобы рисовать. |
| `xscale` | `Real` | Обязательный | Горизонтальный масштаб. |
| `yscale` | `Real` | Обязательный | Вертикальный масштаб. |
| `angle` | `Real` | Обязательный | Угол текста. |
| `c1` | `Constant.Color` | Обязательный | Цвет верха нарисованного текста. |
| `c2` | `Constant.Color` | Обязательный | Цвет верхнего справа от нарисованного текста. |
| `c3` | `Constant.Color` | Обязательный | Цвет нижней части справа от нарисованного текста. |
| `c4` | `Constant.Color` | Обязательный | Цвет нижней части слева от нарисованного текста. |
| `alpha` | `Real` | Обязательный | Альфа для текста. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is a combination of the base draw_text() function with the draw_text_transformed() and draw_text_colour() functions, permitting you to scale and rotate text as well as colour it with a gradient fill and change its alpha value, ignoring the base alpha and colour settings for drawing.

`x` — The x coordinate of the drawn string.

`y` — The y coordinate of the drawn string.

`string` — The string to draw.

`xscale` — The horizontal scale.

`yscale` — The vertical scale.

`angle` — The angle of the text.

`c1` — The colour for the top left of the drawn text.

`c2` — The colour for the top right of the drawn text.

`c3` — The colour for the bottom right of the drawn text.

`c4` — The colour for the bottom left of the drawn text.

`alpha` — The alpha for the text.

</details>

**Особенности применения**

- Примечание Смешивание градиента не доступно для цели HTML5, если только не установлен WebGL, хотя вы все еще можете установить смешанные цвета и смешать шрифт с первым цветом. Однако все смешивание таким образом создает дублирующий шрифт, который затем хранится в кэше и используется, когда это требуется, что далеко от оптимального, и если вы используете несколько изменений цвета, то это замедляет ваши игры.

[Карточка темы](../Темы/Drawing.md#p-4fcfd9fe19f0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed_colour.htm)

## draw_texture_flush

`draw_texture_flush()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить все текстуры из видео памяти, и затем они будут перезагружены при первом использовании.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove all textures from video memory, and they will then be reloaded on first use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на всех мишенях, страницы текстуры будут загружаться только по умолчанию, как это требуется, и вы можете использовать различные функции предварительной подготовки и смывки для спрайтных изображений (находимых здесь) для управления вещами, а также этой функцией.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.

[Карточка темы](../Темы/Drawing.md#p-217cda55f692) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/draw_texture_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/draw_texture_flush.htm)

## draw_tile

`draw_tile(tileset, tiledata, frame, x, y)` → `Real`

**Статус** — Pure=`false`.

С этой функцией можно нарисовать любую плитку из плитки, заполненной вращением, щелчками и зеркалами, установить раму (если она анимирована) и положение в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileset` | `Asset.GMTileSet` | Обязательный | Идентификатор набора плиток, который будет использоваться |
| `tiledata` | `Real` | Обязательный | Данные о плитках, которые следует использовать |
| `frame` | `Real` | Обязательный | Номер рамы для использования анимированной плитки (непо умолчанию 0 для неанамичной плитки) |
| `x` | `Real` | Обязательный | Положение x в помещении для рисования |
| `y` | `Real` | Обязательный | Положение y в комнате, чтобы рисовать в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw any given tile from a tile set - complete with rotations, flips and mirrors - setting the frame (if animated) and the position within the room.

`tileset` — The ID of the tile set to use

`tiledata` — The tile data to use

`frame` — The frame number for the animated tile to use (default 0 for non-animated tiles)

`x` — The x position within the room to draw at

`y` — The y position within the room to draw at

</details>

**Особенности применения**

- Для получения окончательных телительных данных вы бы побитым образом "или" эти константы с значением индекса плитки:

[Карточка темы](../Темы/Drawing.md#p-90094e413156) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tile.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tile.htm)

## draw_tilemap

`draw_tilemap(tilemap_element_id, x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для рисования данной картошки в любом месте комнаты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tilemap_element_id` | `Id.TileMapElement` | Обязательный | Уникальное идентификационное значение элемента плиточной карты для определения положения клетки y |
| `x` | `Real` | Обязательный | Положение x в помещении для рисования |
| `y` | `Real` | Обязательный | Положение y в комнате, чтобы рисовать в |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to draw a given tilemap anywhere in the room.

`tilemap_element_id` — The unique ID value of the tilemap element to get the cell y position of

`x` — The x position within the room to draw at

`y` — The y position within the room to draw at

</details>

[Карточка темы](../Темы/Drawing.md#p-91044e004f06) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tilemap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tilemap.htm)

## draw_triangle

`draw_triangle(x1, y1, x2, y2, x3, y3, outline)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать либо контур треугольника, либо заполненный треугольник.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого угла треугольника. |
| `y1` | `Real` | Обязательный | Координаты y первого угла треугольника. |
| `x2` | `Real` | Обязательный | Х координаты второго угла треугольника. |
| `y2` | `Real` | Обязательный | Координаты y второго угла треугольника. |
| `x3` | `Real` | Обязательный | Х координаты третьего угла треугольника. |
| `y3` | `Real` | Обязательный | Координаты y третьего угла треугольника. |
| `outline` | `Bool` | Обязательный | Заполнен ли треугольник (true) (false) или в виде одного очертания пикселя (true). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a triangle or a filled triangle.

`x1` — The x coordinate of the triangle's first corner.

`y1` — The y coordinate of the triangle's first corner.

`x2` — The x coordinate of the triangle's second corner.

`y2` — The y coordinate of the triangle's second corner.

`x3` — The x coordinate of the triangle's third corner.

`y3` — The y coordinate of the triangle's third corner.

`outline` — Whether the triangle is drawn filled (false) or as a one pixel wide outline (true).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует нарисованные аквамаринные изоски с правым треугольником, первый угол которого будет равен (50,50), второй — (200,50) и третий — (50 200).

[Карточка темы](../Темы/Drawing.md#p-a8f9520b0088) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle.htm)

## draw_triangle_color

`draw_triangle_color(x1, y1, x2, y2, x3, y3, col1, col2, col3, outline)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур треугольника, либо заполненный треугольник.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого угла треугольника. |
| `y1` | `Real` | Обязательный | Координаты y первого угла треугольника. |
| `x2` | `Real` | Обязательный | Х координаты второго угла треугольника. |
| `y2` | `Real` | Обязательный | Координаты y второго угла треугольника. |
| `x3` | `Real` | Обязательный | Х координаты третьего угла треугольника. |
| `y3` | `Real` | Обязательный | Координаты y третьего угла треугольника. |
| `col1` | `Constant.Color` | Обязательный | Цвет первого угла. |
| `col2` | `Constant.Color` | Обязательный | Цвет второго угла. |
| `col3` | `Constant.Color` | Обязательный | Цвет третьего угла. |
| `outline` | `Bool` | Обязательный | Является ли треугольник контуром (true) или заполнен (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a triangle or a filled triangle.

`x1` — The x coordinate of the triangle's first corner.

`y1` — The y coordinate of the triangle's first corner.

`x2` — The x coordinate of the triangle's second corner.

`y2` — The y coordinate of the triangle's second corner.

`x3` — The x coordinate of the triangle's third corner.

`y3` — The y coordinate of the triangle's third corner.

`col1` — The color of the first corner.

`col2` — The color of the second corner.

`col3` — The color of the third corner.

`outline` — Whether the triangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует набитый изоскил справа треугольник красным под прямым углом, синий на других двух углах.

[Карточка темы](../Темы/Drawing.md#p-7c34107f9409) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle_colour.htm)

## draw_triangle_colour

`draw_triangle_colour(x1, y1, x2, y2, x3, y3, col1, col2, col3, outline)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно нарисовать либо контур треугольника, либо заполненный треугольник. Если он заполнен, вы можете определить отдельные цвета для каждой точки угла, и если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому (цветные параметры будут превышать базовый цвет с функцией draw_set_colour()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Х координаты первого угла треугольника. |
| `y1` | `Real` | Обязательный | Координаты y первого угла треугольника. |
| `x2` | `Real` | Обязательный | Х координаты второго угла треугольника. |
| `y2` | `Real` | Обязательный | Координаты y второго угла треугольника. |
| `x3` | `Real` | Обязательный | Х координаты третьего угла треугольника. |
| `y3` | `Real` | Обязательный | Координаты y третьего угла треугольника. |
| `col1` | `Constant.Color` | Обязательный | Цвет первого угла. |
| `col2` | `Constant.Color` | Обязательный | Цвет второго угла. |
| `col3` | `Constant.Color` | Обязательный | Цвет третьего угла. |
| `outline` | `Bool` | Обязательный | Является ли треугольник контуром (true) или заполнен (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can draw either an outline of a triangle or a filled triangle. If it is filled you can define the individual colours for each corner point and if these colours are not the same, you will get a gradient effect from one to the other (the colour settings will override the base colour set with the function draw_set_colour()).

`x1` — The x coordinate of the triangle's first corner.

`y1` — The y coordinate of the triangle's first corner.

`x2` — The x coordinate of the triangle's second corner.

`y2` — The y coordinate of the triangle's second corner.

`x3` — The x coordinate of the triangle's third corner.

`y3` — The y coordinate of the triangle's third corner.

`col1` — The colour of the first corner.

`col2` — The colour of the second corner.

`col3` — The colour of the third corner.

`outline` — Whether the triangle is an outline (true) or filled in (false).

</details>

**Особенности применения**

- Если вы хотите нарисовать форму с помощью программы GPU, вы должны знать, что большинство программ GPU ожидают следующих входных данных: вершина, текстура, цвет. Однако при использовании этой функции передаются только данные о вершине и цвете, и поэтому программа GPU может ничего не рисовать (или рисовать что-то, но неправильно).
- Это нарисует набитый изоскил справа треугольник красным под прямым углом, синий на других двух углах.

[Карточка темы](../Темы/Drawing.md#p-7c34107f9409) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle_colour.htm)

## draw_vertex

`draw_vertex(x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет положение вершины для примитивного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты вершины. |
| `y` | `Real` | Обязательный | Координаты y вершины. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the position of a vertex for a primitive.

`x` — The x coordinate of the vertex.

`y` — The y coordinate of the vertex.

</details>

[Карточка темы](../Темы/Drawing.md#p-553a3621b5b1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex.htm)

## draw_vertex_color

`draw_vertex_color(x, y, col, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция определяет положение вершины для примитивного, с собственным цветом и альфа-установкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты вершины. |
| `y` | `Real` | Обязательный | Координаты y вершины. |
| `col` | `Constant.Color` | Обязательный | Цвет, который нарисует вершину. |
| `alpha` | `Real` | Обязательный | Альфа, чтобы нарисовать вершину с (0-1). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the position of a vertex for a primitive, with its own color and alpha setting.

`x` — The x coordinate of the vertex.

`y` — The y coordinate of the vertex.

`col` — The color to draw this vertex with.

`alpha` — The alpha to draw this vertex with (0-1).

</details>

[Карточка темы](../Темы/Drawing.md#p-492eb6170a87) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_colour.htm)

## draw_vertex_colour

`draw_vertex_colour(x, y, col, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция определяет положение вершины для примитивного, с собственным цветом и альфа-установкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты вершины. |
| `y` | `Real` | Обязательный | Координаты y вершины. |
| `col` | `Constant.Color` | Обязательный | Цвет, который нарисует вершину. |
| `alpha` | `Real` | Обязательный | Альфа, чтобы нарисовать вершину с (0-1). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the position of a vertex for a primitive, with its own colour and alpha setting.

`x` — The x coordinate of the vertex.

`y` — The y coordinate of the vertex.

`col` — The colour to draw this vertex with.

`alpha` — The alpha to draw this vertex with (0-1).

</details>

[Карточка темы](../Темы/Drawing.md#p-492eb6170a87) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_colour.htm)

## draw_vertex_texture

`draw_vertex_texture(x, y, xtex, ytex)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет положение текстурированного вершины для примитивного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты вершины. |
| `y` | `Real` | Обязательный | Координаты y вершины. |
| `xtex` | `Real` | Обязательный | Часть ширины текстуры. 0 соответствует левой стороне рисунка на странице текстуры. 1 соответствует правой стороне рисунка на странице текстуры. |
| `ytex` | `Real` | Обязательный | Часть высоты текстуры. 0 соответствует верхней стороне рисунка на странице текстуры. 1 соответствует нижней стороне рисунка на странице текстуры. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the position of a textured vertex for a primitive.

</details>

**Особенности применения**

- Для повторения текстура должна иметь мощность в два размера, т.е. 32x32, 128x128 и т.д.
- Вы также можете выбрать только часть текстуры на поверхности примитивного устройства, установив соответствующее положение xtex/ytex для отбора проб (эти координаты также известны как точки УФ).
- Нарисуя примитивный текстур, текстура смешивается с цветом, установленным на draw_set_colour.

[Карточка темы](../Темы/Drawing.md#p-6bdf3a2191eb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture.htm)

## draw_vertex_texture_color

`draw_vertex_texture_color(x, y, xtex, ytex, col, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция определяет положение текстурированного вершины для примитивного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты вершины. |
| `y` | `Real` | Обязательный | Координаты y вершины. |
| `xtex` | `Real` | Обязательный | Х координируется внутри текстуры. |
| `ytex` | `Real` | Обязательный | Координаты y в текстуре. |
| `col` | `Constant.Color` | Обязательный | Цвет, который следует смешивать с текстурой на этой вершине (-1 или c_white без смешивания). |
| `alpha` | `Real` | Обязательный | Альфа, чтобы нарисовать вершину с (0-1). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the position of a textured vertex for a primitive.

`x` — The x coordinate of the vertex.

`y` — The y coordinate of the vertex.

`xtex` — The x coordinate within the texture.

`ytex` — The y coordinate within the texture.

`col` — The color to blend with the texture at this vertex (-1 or c_white for no blending).

`alpha` — The alpha to draw this vertex with (0-1).

</details>

**Особенности применения**

- Для повторения текстура должна иметь мощность в два размера, т.е. 32x32, 128x128 и т.д.

[Карточка темы](../Темы/Drawing.md#p-9db86b3e8996) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture_colour.htm)

## draw_vertex_texture_colour

`draw_vertex_texture_colour(x, y, xtex, ytex, col, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция определяет положение текстурированного вершины для примитивного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты вершины. |
| `y` | `Real` | Обязательный | Координаты y вершины. |
| `xtex` | `Real` | Обязательный | Х координируется внутри текстуры. |
| `ytex` | `Real` | Обязательный | Координаты y в текстуре. |
| `col` | `Constant.Color` | Обязательный | Цвет, который следует смешивать с текстурой на этой вершине (-1 или c_white для отсутствия смеси). |
| `alpha` | `Real` | Обязательный | Альфа, чтобы нарисовать вершину с (0-1). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the position of a textured vertex for a primitive.

`x` — The x coordinate of the vertex.

`y` — The y coordinate of the vertex.

`xtex` — The x coordinate within the texture.

`ytex` — The y coordinate within the texture.

`col` — The colour to blend with the texture at this vertex (-1 or c_white for no blending).

`alpha` — The alpha to draw this vertex with (0-1).

</details>

**Особенности применения**

- Для повторения текстура должна иметь мощность в два размера, т.е. 32x32, 128x128 и т.д.

[Карточка темы](../Темы/Drawing.md#p-9db86b3e8996) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture_colour.htm)

## effect_clear

`effect_clear()` → `Undefined`

**Статус** — Pure=`false`.

Это позволит очистить все частицы, которые в настоящее время видны в зале, где используются функции effect_create_*.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This will clear all particles that are currently visible in the room which have been made using the effect_create_* functions.

</details>

**Особенности применения**

- Назвав это, мы очистим пространство от частиц, сделанных с функциями effect_create_*.

[Карточка темы](../Темы/Drawing.md#p-444b8a120160) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_clear.htm)

## effect_create_above

`effect_create_above(kind, x, y, size, colour)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

С помощью функции можно создать простой эффект, превыше всех случайных вариантов объекта вашей комнаты (он на самом деле создан на глубине -1500). Если эффект - это что-то иное, чем ef_rain или ef_snow, то вы можете определить положение x/y для создания эффекта, и размер может быть значением 0, 1 или 2, где 0 маленький, 1 средний и 2 большие.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `kind` | `Constant.EffectType` | Обязательный | Вид эффекта (используйте одну из перечисленных выше констант). |
| `x` | `Real` | Обязательный | x) в соответствующих случаях - расположение эффекта. |
| `y` | `Real` | Обязательный | В соответствующих случаях y - расположение эффекта. |
| `size` | `Real` | Обязательный | Размер эффекта. |
| `colour` | `Constant.Color` | Обязательный | Цвет эффекта. |

Подсказка имён компилятора — `effect_create_above(kind,x,y,size,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a simple effect above all instances of your room (it is actually created at a depth of -15000). If the effect is anything other than ef_rain or ef_snow then you can define an x/y position to create the effect, and the size can be a value of 0, 1, or 2, where 0 is small, 1 is medium and 2 is large.

`kind` — The kind of effect (use one of the constants listed above).

`x` — The x positioning of the effect if relevant.

`y` — The y positioning of the effect if relevant.

`size` — The size of the effect.

`colour` — The colour of the effect.

</details>

**Особенности применения**

- Для создания эффекта частиц на любой глубине или слое, вместо этого можно использовать effect_create_depth или effect_create_layer.
- Эффекты типов ef_rain и ef_snow не используют положение x/y (хотя вы должны предоставить их).
- Для различных видов частиц имеются следующие постоянные значения:

[Карточка темы](../Темы/Drawing.md#p-bffe859eaf12) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_above.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_above.htm)

## effect_create_below

`effect_create_below(kind, x, y, size, colour)` → `Undefined`

**Статус** — устаревшее объявление, Pure=`false`.

С помощью функции можно создать простой эффект под всеми предметными примерами вашей комнаты (он фактически создан на глубине 50). Если эффект не является чем-то иным, чем ef_rain или ef_snow, то вы можете определить положение x/y для создания эффекта, и размер может быть значением 0, 1 или 2, где 0 маленький, 1 средний и 2 большой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `kind` | `Constant.EffectType` | Обязательный | Вид эффекта (используйте одну из перечисленных выше констант). |
| `x` | `Real` | Обязательный | x) в соответствующих случаях - расположение эффекта. |
| `y` | `Real` | Обязательный | В соответствующих случаях y - расположение эффекта. |
| `size` | `Real` | Обязательный | Размер эффекта. |
| `colour` | `Constant.Color` | Обязательный | Цвет эффекта. |

Подсказка имён компилятора — `effect_create_below(kind,x,y,size,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a simple effect below all instances of your room (it is actually created at a depth of 50). If the effect is anything other than ef_rain or ef_snow then you can define an x/y position to create the effect, and the size can be a value of 0, 1, or 2, where 0 is small, 1 is medium and 2 is large.

`kind` — The kind of effect (use one of the constants listed above).

`x` — The x positioning of the effect if relevant.

`y` — The y positioning of the effect if relevant.

`size` — The size of the effect.

`colour` — The colour of the effect.

</details>

**Особенности применения**

- Для создания эффекта частиц на любой глубине или слое, вместо этого можно использовать effect_create_depth или effect_create_layer.
- Эффекты типов ef_rain и ef_snow не используют положение x/y (хотя вы должны предоставить их).
- Для различных видов частиц имеются следующие постоянные значения:

[Карточка темы](../Темы/Drawing.md#p-cd52f62687a1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_below.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_below.htm)

## effect_create_depth

`effect_create_depth(depth, kind, x, y, size, colour)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно создать простой эффект на заданной глубине. Если эффект не является чем-то иным, чем ef_rain или ef_snow, то вы можете определить положение x/y для создания эффекта, и размер может быть значением 0, 1 или 2, где 0 маленький, 1 средний и 2 большой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `depth` | `Real` | Обязательный | Глубина, чтобы отвести созданное действие. |
| `kind` | `Constant.EffectType` | Обязательный | Вид эффекта (используйте одну из перечисленных выше констант). |
| `x` | `Real` | Обязательный | x) в соответствующих случаях - расположение эффекта. |
| `y` | `Real` | Обязательный | В соответствующих случаях y - расположение эффекта. |
| `size` | `Real` | Обязательный | Размер эффекта. |
| `colour` | `Constant.Color` | Обязательный | Цвет эффекта. |

Подсказка имён компилятора — `effect_create_depth(depth,kind,x,y,size,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a simple effect at a specified depth. If the effect is anything other than ef_rain or ef_snow then you can define an x/y position to create the effect, and the size can be a value of 0, 1, or 2, where 0 is small, 1 is medium and 2 is large.

`depth` — The depth to assign the created effect to.

`kind` — The kind of effect (use one of the constants listed above).

`x` — The x positioning of the effect if relevant.

`y` — The y positioning of the effect if relevant.

`size` — The size of the effect.

`colour` — The colour of the effect.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эффекты типов ef_rain и ef_snow не используют положение x/y (хотя вы все еще должны предоставить их).
- Если вы попытаетесь нарисовать что-то на глубине, близкой к максимальной глубине и минимальной глубине, то их не следует набирать из-за неточностей, внесенных в расчеты.
- Вы обеспечиваете глубину и вид частиц, а также их положение, размер и цвет.
- Для различных видов частиц имеются следующие постоянные значения:

[Карточка темы](../Темы/Drawing.md#p-f2ec6cca7e5a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_depth.htm)

## effect_create_layer

`effect_create_layer(layer_id, kind, x, y, size, colour)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно создать простое воздействие на определенный слой. Если эффект не является чем-то иным, чем ef_rain или ef_snow, то вы можете определить положение x/y для создания эффекта, и размер может быть значением 0, 1 или 2, где 0 маленький, 1 средний и 2 большой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer_id` | `String,Id.Layer` | Обязательный | ID слоя (или название) для присвоения созданного эффекта. |
| `kind` | `Constant.EffectType` | Обязательный | Вид эффекта (используйте одну из перечисленных выше констант). |
| `x` | `Real` | Обязательный | x) в соответствующих случаях - расположение эффекта. |
| `y` | `Real` | Обязательный | В соответствующих случаях y - расположение эффекта. |
| `size` | `Real` | Обязательный | Размер эффекта. |
| `colour` | `Constant.Color` | Обязательный | Цвет эффекта. |

Подсказка имён компилятора — `effect_create_layer(layer_id_or_name,kind,x,y,size,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a simple effect on a specified layer. If the effect is anything other than ef_rain or ef_snow then you can define an x/y position to create the effect, and the size can be a value of 0, 1, or 2, where 0 is small, 1 is medium and 2 is large.

`layer_id` — The layer ID (or name) to assign the created effect to.

`kind` — The kind of effect (use one of the constants listed above).

`x` — The x positioning of the effect if relevant.

`y` — The y positioning of the effect if relevant.

`size` — The size of the effect.

`colour` — The colour of the effect.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эффекты типов ef_rain и ef_snow не используют положение x/y (хотя вы все еще должны предоставить их).
- Вы даете название слоя или идентификационный номер, и вид частиц, а также его положение, размер и цвет.
- Для различных видов частиц имеются следующие постоянные значения:

[Карточка темы](../Темы/Drawing.md#p-bac19403d71d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_layer.htm)

## gpu_get_alphatestenable

`gpu_get_alphatestenable()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включены ли альфа-тесты (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether alpha testing is enabled (returns true) or not (returns false).

</details>

[Карточка темы](../Темы/Drawing.md#p-837d4644f480) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestenable.htm)

## gpu_get_alphatestref

`gpu_get_alphatestref()` → `Real`

**Статус** — Pure=`true`.

Вы можете использовать эту функцию, чтобы найти текущее значение для ссылки на альфа-испытание (по умолчанию 0, но вы можете использовать gpu_set_alphatestref(), чтобы установить это значение на что-то другое, чем это).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to find the current value for the alpha test reference (default is 0, but you can use gpu_set_alphatestref() to set this value to something other than this).

</details>

[Карточка темы](../Темы/Drawing.md#p-ad7695bdcb9e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestref.htm)

## gpu_get_blendenable

`gpu_get_blendenable()` → `Bool`

**Статус** — Pure=`true`.

Функция служит для извлечения альфа-смешанного состояния. Если она возвращает true, то она включена, и если она возвращает false, она отключена. По умолчанию эта функция включена, и поэтому функция будет возвращена true.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the alpha blending state. If it returns true then alpha blending is enabled, and if it returns false it is disabled. By default this is on and so the function will return true.

</details>

[Карточка темы](../Темы/Drawing.md#p-d64ffe4d8464) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendenable.htm)

## gpu_get_blendequation

`gpu_get_blendequation()` → `Constant.BlendModeEquation`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения нынешнего уравнения смеси, используемого для рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current blend equation being used for drawing.

</details>

[Карточка темы](../Темы/Drawing.md#p-99d9b03efe38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendequation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendequation.htm)

## gpu_get_blendmode

`gpu_get_blendmode()` → `Constant.BlendMode`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего режима смеси, используемого для рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current blend mode being used for drawing.

</details>

**Особенности применения**

- Если режим смеси, который не может выражаться одной из вышеуказанных постоянных, был установлен с использованием gpu_set_blendmode_ext / gpu_set_blendmode_ext_sepalpha или был восстановлен с использованием gpu_pop_state функции возвращает -1.

[Карточка темы](../Темы/Drawing.md#p-bfcad6ba5f49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode.htm)

## gpu_get_blendmode_dest

`gpu_get_blendmode_dest()` → `Constant.BlendModeFactor`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего коэффициента расширенного режима смеси, используемого для рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current destination extended blend mode factor being used for drawing.

</details>

[Карточка темы](../Темы/Drawing.md#p-6c1dd3542b02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_dest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_dest.htm)

## gpu_get_blendmode_destalpha

`gpu_get_blendmode_destalpha()` → `Constant.BlendModeFactor`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего возрастающего коэффициента альфа-режима смеси.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current destination extended blend mode alpha factor.

</details>

[Карточка темы](../Темы/Drawing.md#p-7b000252ae78) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_destalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_destalpha.htm)

## gpu_get_blendmode_ext

`gpu_get_blendmode_ext()` → `Array[Constant.BlendModeFactor]`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего расширенного режима смеси, используемого для рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current extended blend mode being used for drawing.

</details>

**Особенности применения**

- Значения массива будут являться одной из следующих постоянных ("s" означает значение, взятое из источника, а "d" означает значение из пункта назначения):
- Обратите внимание, что вы можете изменить эти значения и передать полный массив функции gpu_set_blendmode_ext() в качестве единственного аргумента.

[Карточка темы](../Темы/Drawing.md#p-66f8d13857d8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext.htm)

## gpu_get_blendmode_ext_sepalpha

`gpu_get_blendmode_ext_sepalpha()` → `Array[Constant.BlendModeFactor]`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего режима расширенной смеси, используемого для рисования, путем разделения режимов смеси на две части - компонент РGB и альфа-компонент.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current extended blend mode being used for drawing, separating out the blend modes into two parts - the RGB component and the alpha component.

</details>

**Особенности применения**

- Значения массива будут являться одной из следующих постоянных ("s" означает значение, взятое из источника, а "d" означает значение из пункта назначения):
- При таком создании расширенных режимов смеси компоненты RGB будут отбираться из одного режима смеси, а компонент Alpha - из другого, так что, например, если вы используете bm_zero (0, 0, 0, 0) в качестве режима смеси RGB и bm_one в качестве режима альфа-смещений, вы получите составную смесь (0,0,0,1).
- Обратите внимание, что вы можете изменить эти значения непосредственно в массиве и передать полный массив функции в качестве единого аргумента (как показано в примере ниже).

[Карточка темы](../Темы/Drawing.md#p-848778656e09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext_sepalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext_sepalpha.htm)

## gpu_get_blendmode_src

`gpu_get_blendmode_src()` → `Constant.BlendModeFactor`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего коэффициента расширения режима смеси из источника, используемого для рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current source extended blend mode factor being used for drawing.

</details>

[Карточка темы](../Темы/Drawing.md#p-7f38e0712465) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_src.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_src.htm)

## gpu_get_blendmode_srcalpha

`gpu_get_blendmode_srcalpha()` → `Constant.BlendModeFactor`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения из текущего источника повышенного коэффициента альфа-режима смеси.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current source extended blend mode alpha factor.

</details>

[Карточка темы](../Темы/Drawing.md#p-6b449e13c7e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_srcalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_srcalpha.htm)

## gpu_get_colorwriteenable

`gpu_get_colorwriteenable()` → `Array[Bool]`

**Статус** — американское написание, Pure=`true`.

Функция служит для извлечения текущих значений, позволяющих записать цвет. Функция возвращает 4 элемента 1D массива с элементами, которые либо true (прикреплены), либо false (отключены) для каждого компонента RGBA. По умолчанию все цветовые записи установлены на true.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current color write-enable values. The function returns a 4 element 1D array with elements that are either true (enabled) or false (disabled) for each of the RGBA components. By default all color writing is set to true.

</details>

**Особенности применения**

- Функция возвращает 4 элемента 1D массив со следующими элементами, которые будут либо true (прикреплены), либо false (отключены).

[Карточка темы](../Темы/Drawing.md#p-b9c86e3c6030) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_colourwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_colourwriteenable.htm)

## gpu_get_colourwriteenable

`gpu_get_colourwriteenable()` → `Array[Bool]`

**Статус** — британское написание, Pure=`true`.

Эта функция может использоваться для извлечения текущих значений, позволяющих записать цвет.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current colour write-enable values.

</details>

**Особенности применения**

- Функция возвращает 4 элемента 1D массив со следующими элементами, которые будут либо true (прикреплены), либо false (отключены).

[Карточка темы](../Темы/Drawing.md#p-b9c86e3c6030) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_colourwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_colourwriteenable.htm)

## gpu_get_cullmode

`gpu_get_cullmode()` → `Constant.CullMode`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения режима откачки заднего лица.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the backface culling mode.

</details>

[Карточка темы](../Темы/Drawing.md#p-b7f52c9798a7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_cullmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_cullmode.htm)

## gpu_get_depth

`gpu_get_depth()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущую глубину (z координаты) для 2D функций чертежей. По умолчанию она будет равна глубине текущего слоя, но может быть изменена с помощью gpu_set_depth.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current depth (z coordinate) for 2D drawing functions. By default, it will be equal to the current layer's depth, but can be changed using gpu_set_depth.

</details>

**Особенности применения**

- По умолчанию, он будет равен глубине текущего слоя, но его можно изменить с помощью gpu_set_depth.

[Карточка темы](../Темы/Drawing.md#p-ab496ce3f67c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_depth.htm)

## gpu_get_fog

`gpu_get_fog()` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения параметров тумана.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the fog settings.

</details>

**Особенности применения**

- Обратите внимание, что вы можете изменить эти значения и передать полный массив функции gpu_set_fog() в качестве единственного аргумента.

[Карточка темы](../Темы/Drawing.md#p-6188cf2abb49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_fog.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_fog.htm)

## gpu_get_scissor

`gpu_get_scissor()` → `Struct`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущей области ножницы, возвращает struct, который содержит {x, y, w, h}.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current scissor region, returns a struct that contains {x, y, w, h}.

</details>

**Особенности применения**

- При использовании в Draw GUI случае функции ножницы GPU работают непосредственно на заднем буфере (т.е. окно игры), например, если ваш размер GUI 960x540, но ваше окно в игре 1920x1080, функции ножницы будут работать на дисплее 1920x1080. Это потому, что размер GUI на display_set_gui_size или display_set_gui_maximise используется только в Draw GUI событиях и слоях UI для масштабирования их содержимого, однако размер экрана остается таким же, как и функции ножницы.
- Это получает текущую область ножницы и хранит ее в местной переменной.

[Карточка темы](../Темы/Drawing.md#p-a0cf3db64612) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_scissor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_scissor.htm)

## gpu_get_sprite_cull

`gpu_get_sprite_cull()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включён ли спрайтный скальпель изображения (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether sprite culling is enabled (returns true) or not (returns false).

</details>

[Карточка темы](../Темы/Drawing.md#p-11841be2f52d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_sprite_cull.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_sprite_cull.htm)

## gpu_get_state

`gpu_get_state()` → `Id.DsMap`

**Статус** — Pure=`true`.

Эта функция получит текущее состояние GPU, возвращая его в качестве DS Карты. Затем ее можно манипулировать или даже сохранить, и вы можете вернуть эту карту в GPU с помощью функции gpu_set_state().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will get the current GPU state, returning it as a DS Map. This can then be manipulated or even saved, and you can return this map to the GPU using the function gpu_set_state().

</details>

**Особенности применения**

- Это можно манипулировать или даже сохранить, и вы можете вернуть эту карту в GPU с помощью функции gpu_set_state.

[Карточка темы](../Темы/Drawing.md#p-680153ea8a67) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_state.htm)

## gpu_get_stencil_depth_fail

`gpu_get_stencil_depth_fail()` → `Constant.StencilOp`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения результатов испытания конструкции, выполненной при прохождении испытания на ее глубину.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the stencil operation executed when the stencil test passes but the depth test fails.

</details>

[Карточка темы](../Темы/Drawing.md#p-a12d71bd2e1f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_depth_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_depth_fail.htm)

## gpu_get_stencil_enable

`gpu_get_stencil_enable()` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения информации о том, включен ли в настоящее время тест на строку (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve whether the stencil test is currently enabled (returns true) or not (returns false).

</details>

[Карточка темы](../Темы/Drawing.md#p-e9b6f054e675) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_enable.htm)

## gpu_get_stencil_fail

`gpu_get_stencil_fail()` → `Constant.StencilOp`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения результатов операции по строению, выполняемой в случае отказа испытания по строению.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the stencil operation executed when the stencil test fails.

</details>

[Карточка темы](../Темы/Drawing.md#p-32233186bb8c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_fail.htm)

## gpu_get_stencil_func

`gpu_get_stencil_func()` → `Constant.ZFunction`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущей функции испытания строк.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current stencil test function.

</details>

[Карточка темы](../Темы/Drawing.md#p-c9d93cb95af6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_func.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_func.htm)

## gpu_get_stencil_pass

`gpu_get_stencil_pass()` → `Constant.StencilOp`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения результатов операции по установке стенки, выполняемой при прохождении испытания как по стенке, так и по глубине.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the stencil operation executed when both stencil and depth test pass.

</details>

**Особенности применения**

- По умолчанию операция, выполняемая при прохождении испытания по строению, составляет stencilop_keep.

[Карточка темы](../Темы/Drawing.md#p-9e4baeb5f042) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_pass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_pass.htm)

## gpu_get_stencil_read_mask

`gpu_get_stencil_read_mask()` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текущего теста на считывание маскировочного значения.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current stencil test read mask value.

</details>

[Карточка темы](../Темы/Drawing.md#p-fa0166687f2a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_read_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_read_mask.htm)

## gpu_get_stencil_ref

`gpu_get_stencil_ref()` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения исходного значения, полученного в ходе испытания на текущую конструкцию.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current stencil test reference value.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Функция сопоставления, используемая для испытания конструкции, возвращается на gpu_get_stencil_func.
- В ходе испытания на удар по стенке используется следующее значение ref stensil:

[Карточка темы](../Темы/Drawing.md#p-4b06f6e31a41) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_ref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_ref.htm)

## gpu_get_stencil_write_mask

`gpu_get_stencil_write_mask()` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения текущего теста на сцену, писать маску.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current stencil test write mask value.

</details>

**Особенности применения**

- Маска стенки используется при записи значений в буфер стенки и определяет на каждый момент, можно ли ее написать или нет.
- Подробную информацию о том, как работать с значениями битмаски, см. в Bitwise Operations.

[Карточка темы](../Темы/Drawing.md#p-12c157aafb5c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_write_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_write_mask.htm)

## gpu_get_tex_max_aniso

`gpu_get_tex_max_aniso()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущий максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра. Возвращаемое значение будет варьироваться от 1 до 16.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current maximum level of anisotropy when using the tf_anisotropic filter mode. The returned value will range between 1 and 16.

</details>

[Карточка темы](../Темы/Drawing.md#p-098f7b5a8db9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso.htm)

## gpu_get_tex_max_aniso_ext

`gpu_get_tex_max_aniso_ext(sampler_index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущий максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра на пробоотборнике программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |

Подсказка имён компилятора — `gpu_get_tex_max_aniso_ext(sampler_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current maximum level of anisotropy when using the tf_anisotropic filter mode on a shader sampler.

`sampler_index` — The index of the shader sampler to get

</details>

[Карточка темы](../Темы/Drawing.md#p-8175835fed4f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso_ext.htm)

## gpu_get_tex_max_mip

`gpu_get_tex_max_mip()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить установленный в настоящее время максимальный уровень mipmap, который будет использоваться, где значение 0 является самым высоким разрешением, 1 - использовать первую mipmap, 2 - вторым и т.д.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the currently set maximum mipmap level which is to be used, where a value of 0 is the highest resolution, 1 is to use the first mipmap, 2 is the second, etc.

</details>

[Карточка темы](../Темы/Drawing.md#p-1a4c95a4e63a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip.htm)

## gpu_get_tex_max_mip_ext

`gpu_get_tex_max_mip_ext(sampler_index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить установленный в настоящее время максимальный уровень mipmap, который будет использоваться для данного образца программы GPU. Заметьте, что это может быть весьма полезным для предотвращения кровотечения артефактов при трансформации текстуры, например, установление границ страницы текстуры до 8px и затем установление максимального уровня mipmaps на 3 будет гарантировать, что у вас не будет проблем с кровотечением на больших расстояниях.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |

Подсказка имён компилятора — `gpu_get_tex_max_mip_ext(sampler_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the currently set maximum mipmap level which is to be used for a given shader sampler. Note that this can be quite useful for avoiding bleeding artifacts when rendering textures, for example, setting the texture page border to 8px and then setting the max mipmap level to 3 will ensure you don't get any bleeding problems at greater render distances.

`sampler_index` — The index of the shader sampler to get

</details>

[Карточка темы](../Темы/Drawing.md#p-611a60541c05) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip_ext.htm)

## gpu_get_tex_min_mip

`gpu_get_tex_min_mip()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить минимальный уровень mipmap, который используется в настоящее время, где значение 0 является самым высоким разрешением, 1 - использовать первый mipmap, 2 - второй и т.д.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the minimum mipmap level which is currently used, where a value of 0 is the highest resolution, 1 is to use the first mipmap, 2 is the second, etc.

</details>

[Карточка темы](../Темы/Drawing.md#p-cb5ad0669ea9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip.htm)

## gpu_get_tex_min_mip_ext

`gpu_get_tex_min_mip_ext(sampler_index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить минимальный уровень mipmap, который в настоящее время используется для данного образца программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |

Подсказка имён компилятора — `gpu_get_tex_min_mip_ext(sampler_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the minimum mipmap level which is currently used for a given shader sampler.

`sampler_index` — The index of the shader sampler to get

</details>

[Карточка темы](../Темы/Drawing.md#p-9d77d0007916) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip_ext.htm)

## gpu_get_tex_mip_bias

`gpu_get_tex_mip_bias()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить значение отклонения mipmap, где значение 0 равно нулю, 1 равно первому мипкарте, 2 равно второй мипкарте и т.д. Это контролирует скорость, при которой мип карта сменяется, и обычно делает оставленные текстуры размытыми, чем выше значение и чем больше значение "расстояние", которое рассматривается. Обратите внимание, что это может также вернуть отрицательные значения, в этом случае текстура будет более резко на большем расстоянии, чем меньшее значение.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the mipmap bias value, where a value of 0 equals no bias, 1 equals the first mipmap, 2 equals the second mipmap, etc. This controls the rate at which the mip map is swapped and will generally make rendered textures blurrier the higher the value and the greater the "distance" being viewed. Note that this can return negative values too, in which case rendered textures will be sharper over a greater distance the lower the value.

</details>

[Карточка темы](../Темы/Drawing.md#p-4faeae92346f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias.htm)

## gpu_get_tex_mip_bias_ext

`gpu_get_tex_mip_bias_ext(sampler_index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить значение mipmap для данного пробоотборника программы GPU. Обратите внимание, что это также может вернуть отрицательные значения, и в этом случае GPU текстура программ будет более резко на большем расстоянии, чем меньше значение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |

Подсказка имён компилятора — `gpu_get_tex_mip_bias_ext(sampler_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the mipmap bias value for a given shader sampler. Note that this can return negative values too, in which case shader textures will be sharper over a greater distance the lower the value.

`sampler_index` — The index of the shader sampler to get

</details>

[Карточка темы](../Темы/Drawing.md#p-45361222e324) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias_ext.htm)

## gpu_get_tex_mip_enable

`gpu_get_tex_mip_enable()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить, выключена ли мипмейп, включена ли для всего или включена только для групп текстур, выбранных в менеджере текстурной группы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get whether mipmapping is switched off, switched on for everything or switched on only for texture groups selected in the Texture Group Manager.

</details>

[Карточка темы](../Темы/Drawing.md#p-5a07b3038b07) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable.htm)

## gpu_get_tex_mip_enable_ext

`gpu_get_tex_mip_enable_ext(sampler_index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить, выключена ли мипмирование, включена ли для всего или включена только для текстурных групп, выбранных в менеджере текстурной группы на пробоотборнике программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |

Подсказка имён компилятора — `gpu_get_tex_mip_enable_ext(sampler_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get whether mipmapping is switched off, switched on for everything or switched on only for texture groups selected in the Texture Group Manager on a shader sampler.

`sampler_index` — The index of the shader sampler to get

</details>

[Карточка темы](../Темы/Drawing.md#p-02c51ccece12) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable_ext.htm)

## gpu_get_tex_mip_filter

`gpu_get_tex_mip_filter()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущий режим фильтра mip.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current mip filter mode.

</details>

[Карточка темы](../Темы/Drawing.md#p-6ab4a6e68fbf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter.htm)

## gpu_get_tex_mip_filter_ext

`gpu_get_tex_mip_filter_ext(sampler_index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущий режим фильтра mip для данного пробоотборника программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |

Подсказка имён компилятора — `gpu_get_tex_mip_filter_ext(sampler_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current mip filter mode for a given shader sampler.

`sampler_index` — The index of the shader sampler to get

</details>

[Карточка темы](../Темы/Drawing.md#p-cae6175cd882) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter_ext.htm)

## gpu_get_texfilter

`gpu_get_texfilter()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включена ли фильтрация текстуры (линейная интерполяция) (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture filtering (linear interpolation) is enabled (returns true) or not (returns false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: На цели HTML5 эта функция будет работать только с помощью ВебGL.

[Карточка темы](../Темы/Drawing.md#p-41599e6f2d22) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter.htm)

## gpu_get_texfilter_ext

`gpu_get_texfilter_ext(sampler_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включена ли интерполяция текстуры (линейная интерполяция) (возвращение true) или нет (возвращение false) для данной структуры образца программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Идентификатор образца из программы GPU. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture interpolation (linear interpolation) is enabled (returns true) or not (returns false) for a given shader sampler texture.

`sampler_id` — The sampler id from the shader.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: На цели HTML5 эта функция будет работать только с помощью ВебGL.

[Карточка темы](../Темы/Drawing.md#p-6b16bcbaca9b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter_ext.htm)

## gpu_get_texrepeat

`gpu_get_texrepeat()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включена ли текстура повторно (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture repeating is enabled (returns true) or not (returns false).

</details>

[Карточка темы](../Темы/Drawing.md#p-af7413669bab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat.htm)

## gpu_get_texrepeat_ext

`gpu_get_texrepeat_ext(sampler_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включено ли повторение текстуры (возвращается true) или нет (возвращается false) для данной модели GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Идентификатор образца из программы GPU. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture repeating is enabled (returns true) or not (returns false) for a given shader sampler texture.

`sampler_id` — The sampler id from the shader.

</details>

[Карточка темы](../Темы/Drawing.md#p-63456c899891) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat_ext.htm)

## gpu_get_zfunc

`gpu_get_zfunc()` → `Constant.ZFunction`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения режима сопоставления z.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the z comparison mode.

</details>

**Особенности применения**

- Возвращенное значение будет одним из следующих постоянных (по умолчанию значение составляет cmpfunc_lessequal):

[Карточка темы](../Темы/Drawing.md#p-5d48deb7da3f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zfunc.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zfunc.htm)

## gpu_get_ztestenable

`gpu_get_ztestenable()` → `Bool`

**Статус** — Pure=`true`.

Функция служит для извлечения того, включена ли z-тест (функция возвращает true) или нет (функция возвращает false). По умолчанию значение z-тест отключено, поэтому функция будет возвращена false.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve whether z-testing is enabled (the function returns true) or not (the function returns false). The default value is that z-testing is disabled, so the function will return false.

</details>

[Карточка темы](../Темы/Drawing.md#p-eb61e0df030b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_ztestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_ztestenable.htm)

## gpu_get_zwriteenable

`gpu_get_zwriteenable()` → `Bool`

**Статус** — Pure=`true`.

Функция служит для извлечения того, включена ли z-написание (функция возвращает true) или нет (функция возвращает false). По умолчанию значение z- написание включено, поэтому функция будет возвращена true.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve whether z-writing is enabled (the function returns true) or not (the function returns false). The default value is that z-writing is enabled, so the function will return true.

</details>

[Карточка темы](../Темы/Drawing.md#p-504de6cc03c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zwriteenable.htm)

## gpu_pop_state

`gpu_pop_state()` → `Undefined`

**Статус** — Pure=`false`.

Данная функция запускает предыдущее состояние GPU из стопки и применяет его. Дополнительную информацию см. в пункте gpu_push_state().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function pops the previous GPU state from the stack and applies it. See gpu_push_state() for more information.

</details>

[Карточка темы](../Темы/Drawing.md#p-88ca0af999bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_pop_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_pop_state.htm)

## gpu_push_state

`gpu_push_state()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нажать текущее состояние GPU на стопку, которая будет использоваться позже. Вы обычно используете это, если вы хотите "сохранить" текущее состояние GPU (такие вещи, как режим смеси, альфа-письменная запись, калибровка и т.д., все будут отталкиваться к стопке), затем нарисовать что-то с различными настройками, а затем перезагрузить GPU стопку до того, что было раньше (назвав gpu_pop_state()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can push the current GPU state onto a stack to be used later. You would generally use this if you want to "save" the current GPU state (things like blend mode, alpha writing, culling, etc., will all be pushed to the stack), then draw something with different settings, and then reset the GPU stack to what it was before (by calling gpu_pop_state()).

</details>

[Карточка темы](../Темы/Drawing.md#p-bd0083bdd99a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_push_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_push_state.htm)

## gpu_set_alphatestenable

`gpu_set_alphatestenable(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит или отключит альфа-тест для вашей игры (по умолчанию это отключено). Переключив альфа-тест на вы можете использовать спутнюю функцию gpu_set_alphatestref() для установки значения "отсечения", при котором все альфа-измерения будут установлены на 0.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить альфа-тест (true/false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will enable or disable alpha testing for your game (by default this is disabled). By switching alpha testing on you can then use the companion function gpu_set_alphatestref() to set the "cut-off" value at which all alpha values will be set to 0.

`enable` — Enable or disable alpha testing (true / false)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция может негативно сказаться на эффективности iOS и устройств &amp;quot; Андроид &amp;quot; .

[Карточка темы](../Темы/Drawing.md#p-b89755ace715) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestenable.htm)

## gpu_set_alphatestref

`gpu_set_alphatestref(val)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает исходное значение для альфа-испытания (когда оно включено с использованием gpu_set_alphatestenable()). Это порог светотеневой границы, при котором пиксели с альфа не будут отбираться.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `val` | `Real` | Обязательный | Устанавливает исходное значение для альфа-испытания от 0 до 255 (значение по умолчанию равно 0) |

Подсказка имён компилятора — `gpu_set_alphatestref(value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the reference value for the alpha testing (when it has been enabled using the gpu_set_alphatestenable()). This is the "cut-off" threshold at which pixels with alpha will not be drawn.

`val` — Sets the reference value for alpha testing from 0 to 255 (default value is 0)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Это продвинутая функция рисования, так что если вы не уверены, нужна она вам или нет, или не знаете точно, что она делает, вам, вероятно, лучше не использовать ее, поскольку она может серьезно исказить то, как нарисована ваша игра.
- В основном, если у вас установленное значение до 0 и включена линейная интерполяция (либо в игровых опциях, либо с использованием gpu_set_texfilter()), вы все еще можете получить визуальные ошибки на краях пересекающихся объектов.

[Карточка темы](../Темы/Drawing.md#p-b90fdbf3e49c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestref.htm)

## gpu_set_blendenable

`gpu_set_blendenable(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для вытяжки альфа-смещений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить значение альфа-смеси (true или false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to toggle alpha blending on and off.

`enable` — Enable or disable alpha blending value (true or false).

</details>

[Карточка темы](../Темы/Drawing.md#p-7825d9e2cc63) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendenable.htm)

## gpu_set_blendequation

`gpu_set_blendequation(equation)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить, как конечный пиксел рассчитывается по источнику и месту назначения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `equation` | `Constant.BlendModeEquation` | Обязательный | Используемое уравнение смеси |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change how the final pixel is calculated from the source and destination.

`equation` — The blend equation to use

</details>

**Особенности применения**

- Когда GameMaker нарисует пиксель, есть цвет источника (цвет пикселя, который мы собираемся рисовать) и цвет пункта назначения (цвет, который уже находится в пикселе, к которому мы рисуем), поэтому цвета источника и места назначения должны быть обработаны, чтобы создать конечное значение пикселя.
- После того как пиксели источника и назначения умножаются на определенные коэффициенты, эти два пикселя теперь должны быть смешаны друг с другом для получения конечной пиксельной величины.
- Для расчета вы можете выбрать между следующими уравнениями:

[Карточка темы](../Темы/Drawing.md#p-07edf939fb1e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation.htm)

## gpu_set_blendequation_sepalpha

`gpu_set_blendequation_sepalpha(equation, equation_alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция аналогична gpu_set_blendequation(), однако она позволяет установить два отдельных уравнения: первый используется для компонентов RGB источника и назначения, а второй используется для альфа-компонента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `equation` | `Constant.BlendModeEquation` | Обязательный | Используемое уравнение смеси |
| `equation_alpha` | `Constant.BlendModeEquation` | Обязательный | Использованное уравнение альфа-мекса |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is the same as gpu_set_blendequation(), however it allows you to set two separate equations: the first one is used for the RGB components of the source and destination, and the second one is used for the alpha component.

`equation` — The blend equation to use

`equation_alpha` — The alpha blend equation to use

</details>

**Особенности применения**

- Вы можете выбрать из следующих уравнений для каждого:
- Чтобы помочь вам получить больше всего из смешанных режимов и чтобы понять, как они работают и как они влияют на конечный образ, который притягивается к экрану, мы рекомендуем вам прочитать следующее руководство:
- Это меняет коэффициенты смешанного режима, а затем уравнение, нарисует круг и перезапускает как режим смеси, так и уравнение (переключая на обычный режим смеси), так что они не влияют на вещи, которые будут созданы после этого.

[Карточка темы](../Темы/Drawing.md#p-5d43cad302bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation_sepalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation_sepalpha.htm)

## gpu_set_blendmode

`gpu_set_blendmode(mode)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет установить режим смеси в одном из основных режимов смеси в GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `mode` | `Constant.BlendMode` | Обязательный | Используемый режим смешивания |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function permits you to set the blend mode to one of the basic blend modes in GameMaker.

`mode` — The blend mode to use

</details>

**Особенности применения**

- При нарисовании пикселя GameMaker есть цвет источника (цвет пикселя, который мы собираемся рисовать) и цвет назначения (цвет, который уже находится в пикселе, к которому мы рисуем), поэтому при определении нового цвета пикселя цвет источника и места назначения рассчитывается в соответствии с выбранным режимом смеси.
- Каждый элемент цветов хранится в качестве плавающего значения в точке между 0 и 1, и новый цвет рассчитывается путем умножения каждого компонента цвета источника на определенный коэффициент и умножения каждого компонента цвета места назначения на какой-либо другой фактор, а затем добавления результатов вместе по компоненту.
- Режим смеси может быть установлен на одну из следующих постоянных величин:

[Карточка темы](../Темы/Drawing.md#p-fd4fbe374ad0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode.htm)

## gpu_set_blendmode_ext

`gpu_set_blendmode_ext(src, dest)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет создать специальный режим смеси, установив различные компоненты, которые следует учитывать вместе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `src` | `Constant.BlendModeFactor` | Обязательный | Коэффициент смешанного источника. |
| `dest` | `Constant.BlendModeFactor` | Обязательный | Коэффициент смешанного режима назначения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function permits you to create a custom blend mode by setting the different component parts that should be factored together.

`src` — Source blend mode factor.

`dest` — Destination blend mode factor

</details>

**Особенности применения**

- ВАЖНИЙ HTML5 без доступа к веб-GL не сможет правильно отображать следующие режимы:
- При нарисовании пикселя GameMaker есть цвет источника (цвет пикселя, который мы собираемся рисовать) и цвет назначения (цвет, который уже находится в пикселе, к которому мы рисуем), поэтому при определении нового цвета пикселя цвет источника и места назначения рассчитывается в соответствии с выбранным режимом смеси.
- Каждый элемент цветов хранится в качестве плавающего значения в точке между 0 и 1, и новый цвет рассчитывается путем умножения каждого компонента цвета источника на определенный коэффициент и умножения каждого компонента цвета места назначения на какой-либо другой фактор и затем добавления результатов вместе по компоненту (или с использованием различных уравнений).
- Источник и пункт назначения имеют красный, зеленый, синий и альфа-компонент, и в нижеследующей таблице рассматривается RGBA источника (Rs, Gs, Bs, As), пока пункт назначения (Rd, Gd, Bd, Ad).

[Карточка темы](../Темы/Drawing.md#p-7f942a00bec6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext.htm)

## gpu_set_blendmode_ext_sepalpha

`gpu_set_blendmode_ext_sepalpha(src, dest, alphasrc, alphadest)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет установить различные компоненты, которые следует учитывать вместе для создания индивидуального режима смеси, выбрав различные коэффициенты режима смеси для компонентов RGB и альфа-компонента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `src` | `Constant.BlendModeFactor` | Обязательный | Коэффициент смешанного источника для RGB. |
| `dest` | `Constant.BlendModeFactor` | Обязательный | Коэффициент смешанного режима назначения для RGB. |
| `alphasrc` | `Constant.BlendModeFactor` | Обязательный | Коэффициент смешанного режима источника Alpha. |
| `alphadest` | `Constant.BlendModeFactor` | Обязательный | Коэффициент смешанного режима назначения Альфа. |

Подсказка имён компилятора — `gpu_set_blendmode_ext_sepalpha(src,dest,srcalpha,destalpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function permits you to set the different component parts that should be factored together to create a custom blend mode, selecting different blend mode factors for the RGB components and the alpha component.

`src` — Source blend mode factor for RGB.

`dest` — Destination blend mode factor for RGB.

`alphasrc` — Source blend mode factor Alpha.

`alphadest` — Destination blend mode factor Alpha.

</details>

**Особенности применения**

- ВАЖНИЙ HTML5 без ВебGL не сможет правильно отображать следующие режимы:
- При нарисовании пикселя GameMaker есть цвет источника (цвет пикселя, который мы собираемся рисовать) и цвет назначения (цвет, который уже находится в пикселе, к которому мы рисуем), поэтому при определении нового цвета пикселя цвет источника и места назначения рассчитывается в соответствии с выбранным режимом смеси.
- Каждый элемент цветов хранится в качестве плавающего значения в точке между 0 и 1, и новый цвет рассчитывается путем умножения каждого компонента цвета источника на определенный коэффициент и умножения каждого компонента цвета места назначения на какой-либо другой фактор и затем добавления результатов вместе по компоненту (или с использованием различных уравнений).
- С помощью функции можно установить различные компоненты, которые должны быть вместе учтены для создания индивидуального режима смеси, выбрав различные коэффициенты режима смеси для компонентов RGB и альфа-компонента.

[Карточка темы](../Темы/Drawing.md#p-ff5b77870a89) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext_sepalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext_sepalpha.htm)

## gpu_set_colorwriteenable

`gpu_set_colorwriteenable(red, [green], [blue], [alpha])` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно включить или отключить цветные каналы и альфа-канал для всего дальнейшего рисунка. По умолчанию значение для каждого из компонентов составляет true, и может быть представлено либо как четыре уникальных аргумента, либо как 4 элемента 1D массива.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `red` | `Bool,Array[Bool]` | Обязательный | Включить/отключить красный канал |
| `green` | `Bool` | Необязательный | Включить/отключить зеленый канал |
| `blue` | `Bool` | Необязательный | Включить/отключить синий канал |
| `alpha` | `Bool` | Необязательный | Включить/ выключить альфа-канал |

Подсказка имён компилятора — `gpu_set_colorwriteenable(red_or_array,green*,blue*,alpha*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can switch on or off the color channels and the alpha channel for all further drawing. The default value for each of the components is true, and can be supplied as either four unique arguments or as a 4 element 1D array.

`red` — Enable/disable the red channel

`green` — Enable/disable the green channel

`blue` — Enable/disable the blue channel

`alpha` — Enable/disable the alpha channel

</details>

**Особенности применения**

- По умолчанию значение для каждого из компонентов составляет true и может быть представлено либо в качестве четырех уникальных аргументов, либо в виде 4 элемента 1D массива со следующими элементами, которые будут либо true (присоединены), либо false (отключены):

[Карточка темы](../Темы/Drawing.md#p-e3fe9bdab1d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_colourwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_colourwriteenable.htm)

## gpu_set_colourwriteenable

`gpu_set_colourwriteenable(red, [green], [blue], [alpha])` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно включить или отключить цветные каналы и альфа-канал для всего дальнейшего рисунка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `red` | `Bool,Array[Bool]` | Обязательный | Включить/отключить красный канал |
| `green` | `Bool` | Необязательный | Включить/отключить зеленый канал |
| `blue` | `Bool` | Необязательный | Включить/отключить синий канал |
| `alpha` | `Bool` | Необязательный | Включить/ выключить альфа-канал |

Подсказка имён компилятора — `gpu_set_colourwriteenable(red_or_arry,green*,blue*,alpha*,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can switch on or off the colour channels and the alpha channel for all further drawing.

`red` — Enable/disable the red channel

`green` — Enable/disable the green channel

`blue` — Enable/disable the blue channel

`alpha` — Enable/disable the alpha channel

</details>

**Особенности применения**

- По умолчанию значение для каждого из компонентов составляет true и может быть представлено либо в качестве четырех уникальных аргументов, либо в виде 4 элемента 1D массива со следующими элементами, которые будут либо true (присоединены), либо false (отключены):

[Карточка темы](../Темы/Drawing.md#p-e3fe9bdab1d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_colourwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_colourwriteenable.htm)

## gpu_set_cullmode

`gpu_set_cullmode(cullmode)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки режима выемки заднего лица.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `cullmode` | `Constant.CullMode` | Обязательный | Режим куколирования |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the backface culling mode.

`cullmode` — The cull mode to use

</details>

**Особенности применения**

- Используемое значение режима кукол должно быть одной из следующих постоянных (по умолчанию значение составляет cull_noculling):

[Карточка темы](../Темы/Drawing.md#p-3f082a05eecf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_cullmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_cullmode.htm)

## gpu_set_depth

`gpu_set_depth(depth)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для изменения глубины (z координат) для 2D функций чертежей. По умолчанию будет использоваться глубина слоя. Обратите внимание, что GameMaker изменит глубину только после того, как он начнет рисовать новый слой, так что вы можете захотите восстановить первоначальное значение (с gpu_get_depth()) после того, как закончите рисовать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `depth` | `Real` | Обязательный | Новая глубина рисования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change the depth (z coordinate) for 2D drawing functions. By default, the layer's depth will be used. Note that GameMaker will only change the depth when it starts drawing a new layer, so you may want to restore the original value (from gpu_get_depth()) after you're done drawing.

`depth` — New drawing depth.

</details>

**Особенности применения**

- Эта функция не меняет глубину слоя, когда она называется в слое, начинайте скрипт (см. layer_script_begin). Если вам нужно изменить глубину конкретного слоя в слое, то вместо этого вы должны использовать layer_force_draw_depth.
- ПРИМЕЧАНИЕ GameMaker изменяет глубину, только когда она начинает рисовать новый слой, так что вы, возможно, захотите восстановить оригинальную глубину (сохранённую ранее от gpu_get_depth) после того, как закончите рисовать, поэтому любые последующие звонки не будут влиять на вашу глубину.
- Если вы попытаетесь нарисовать что-то на глубине, близкой к максимальной глубине и минимальной глубине, то их не следует набирать из-за неточностей, внесенных в расчеты.
- По умолчанию, GameMaker использует глубину слоя при рисовании плоской графики, но эта функция позволяет вам использовать собственную.

[Карточка темы](../Темы/Drawing.md#p-9a8d37bdcbfa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_depth.htm)

## gpu_set_fog

`gpu_set_fog(enableOrArray, [colour], [start], [end])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для обеспечения возможности или отключения чертежей в тумане.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enableOrArray` | `Bool, Array` | Обязательный | Разрешить или отключить туман OR пройти набор из 4 значений, которые содержат {приемлемые, цветные, стартовые, концы} (при возврате на gpu_get_fog) |
| `colour` | `Constant.Color` | Необязательный | Цвет тумана |
| `start` | `Real` | Необязательный | Расстояние, необходимое для начала применения тумана |
| `end` | `Real` | Необязательный | Расстояние, необходимое для прекращения тумана |

Подсказка имён компилятора — `gpu_set_fog(enable,col,start,end,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to enable or disable fog drawing.

`enableOrArray` — Enable or disable fog OR pass an array of 4 values that contains {enable,colour,start,end} (as returned by gpu_get_fog)

`colour` — The fog colour

`start` — The distance to start applying fog from

`end` — The distance to end the fog

</details>

**Особенности применения**

- Вы устанавливаете, включена ли она (true) или отключена (false), цвет, который туман должен использовать для смешивания, а также стартовое и конечное расстояние.
- Например, положение 0 ближе к камере, и с каждым увеличением оно отходит дальше.
- Функция может принимать четыре отдельных аргумента (указанных выше) или единый массив со следующей структурой (приведенный ниже пример кода показывает этот метод):

[Карточка темы](../Темы/Drawing.md#p-a0326fdecd67) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_fog.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_fog.htm)

## gpu_set_scissor

`gpu_set_scissor(xOrStruct, [y], [w], [h])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки области ножницы, которая будет отрезать все функции, вносимые в текущую передаточную цель, все координаты находятся в системе координат цели. ПРИМЕЧАНИЕ: Все значения используются как целые. ПРИМЕЧАНИЕ: Каждая поверхность и обзорный порт перенастраивают область текущего ножника (они не штабелированы).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xOrStruct` | `Real, Struct` | Обязательный | x cord or struct, содержащий {x, y, w, h} |
| `y` | `Real` | Необязательный | У курд |
| `w` | `Real` | Необязательный | ширина в дисплее целевых пикселей |
| `h` | `Real` | Необязательный | высота в добыче целевых пикселей |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a scissor region that will clip all rendering to the current render target, all coordinates are in render target coordinate system. NOTE: All values are used as integers. NOTE: Each surface and viewport will reset the current scissor region (they are not stacked).

`xOrStruct` — x coord OR a struct that contains {x, y, w, h}

`y` — y coord

`w` — width in render target pixels

`h` — height in render target pixels

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Изменение цели или обзорного портала поверхности позволит перенастроить область ножницы для охвата всей новой цели.
- При использовании в Draw GUI случае функции ножницы GPU работают непосредственно на заднем буфере (т.е. окно игры), например, если ваш размер GUI 960x540, но ваше окно в игре 1920x1080, функции ножницы будут работать на дисплее 1920x1080. Это потому, что размер GUI на display_set_gui_size или display_set_gui_maximise используется только в Draw GUI событиях и слоях UI для масштабирования их содержимого, однако размер экрана остается таким же, как и функции ножницы.
- Координаты округлены до целых и локальны до хронометра, т.е. (0, 0) - левый верхний угол поверхности, к которому вы рисуете.
- Это получает текущую область ножницы и хранит ее в местной переменной.

[Карточка темы](../Темы/Drawing.md#p-6d94dadcdef3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_scissor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_scissor.htm)

## gpu_set_sprite_cull

`gpu_set_sprite_cull(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит или отключит спрайтирование изображения для вашей игры (по умолчанию это включено). Переключив спрайтирование изображения, вы можете избежать любых проблем, например, когда спрайт изображения не будут нарисованы при использовании специальных программ GPU, которые изменяют положение изображения спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Введите или отключите выемку изображения (true/false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will enable or disable sprite culling for your game (by default this is enabled). By switching sprite culling off you can avoid any problems with for example sprites not being drawn when using custom shaders that alter the position the sprite is drawn at.

`enable` — Enable or disable sprite culling (true / false)

</details>

**Особенности применения**

- Вычислить спрайт изображения можно вручную, используя функции draw_sprite_*, в качестве элементов на уровне актива или как часть последовательности.
- ПРИМЕЧАНИЯ К ДЕЙСТВУЮЩЕМУ ИСПЫТАНИЮ, КАСАЮЩЕМУ СТРУКТУРА, И МИНИМАЛЬНОЙ матрицЕ
- При включении спринтные изображения проверяются по фрустуму на процессоре и сжимаются (т.е. удаляются), если они полностью снаружи.
- Карты щебня вырезаются иным образом, чем скрипчатые изображения: рисуют только плитки на картошке, которые падают в прямоугольник, определяемый пересечением границ комнаты и обзорным прямоугольником.

[Карточка темы](../Темы/Drawing.md#p-9aed8c9ba9a8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_sprite_cull.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_sprite_cull.htm)

## gpu_set_state

`gpu_set_state(ds_map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет устанавливать текущее состояние GPU с помощью переработанной DS карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ds_map` | `Id.DsMap` | Обязательный | Состояние GPU должно быть МГБ. |

Подсказка имён компилятора — `gpu_set_state(map)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the current GPU state using the passed-in DS Map.

`ds_map` — The GPU state to set as a DS Map.

</details>

**Особенности применения**

- Поставляемая карта может быть создана с помощью функции gpu_get_state.

[Карточка темы](../Темы/Drawing.md#p-9a7442d32441) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_state.htm)

## gpu_set_stencil_depth_fail

`gpu_set_stencil_depth_fail(stencil_op)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения режима работы стенки, взятой при проведении испытания на удар с использованием стенки, однако испытание на глубину не проводится.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stencil_op` | `Constant.StencilOp` | Обязательный | Операция была выполнена после прохождения испытания на стюардилу, однако испытание на глубину не было проведено. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil operation taken when the stencil test passes but the depth test fails.

`stencil_op` — The operation executed when the stencil test passes but the depth test fails.

</details>

[Карточка темы](../Темы/Drawing.md#p-5048694725a5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_depth_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_depth_fail.htm)

## gpu_set_stencil_enable

`gpu_set_stencil_enable(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для отключения или обеспечения возможности испытания конструкции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить испытание на строку (true или false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to disable or enable the stencil test.

`enable` — Enable or disable the stencil test (true or false).

</details>

**Особенности применения**

- Тест на стенку - это испытание, проведенное на каждом пикселе, который затронут текущей командой ничьего двигателя.
- В зависимости от результатов сопоставления испытание на строку либо проходит, либо не проходит.
- Подробную информацию см. в The Dept and Stensil Buffer.

[Карточка темы](../Темы/Drawing.md#p-156d7a3f0f0b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_enable.htm)

## gpu_set_stencil_fail

`gpu_set_stencil_fail(stencil_op)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки режима работы стенки, взятой из строя при выходе из строя испытания.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stencil_op` | `Constant.StencilOp` | Обязательный | Операция была проведена, когда тест на стэнсил не сработал. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil operation taken when the stencil test fails.

`stencil_op` — The operation executed when the stencil test fails.

</details>

**Особенности применения**

- По умолчанию при выходе из строя испытания по строению составляет stencilop_keep.

[Карточка темы](../Темы/Drawing.md#p-cd747e0c6e6f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_fail.htm)

## gpu_set_stencil_func

`gpu_set_stencil_func(cmp_func)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки функции испытания конструкции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `cmp_func` | `Constant.ZFunction` | Обязательный | Функция испытания стенциля. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil test function.

`cmp_func` — The stencil test function.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значение ref stensil может быть установлено на gpu_set_stencil_ref.
- По умолчанию cmpfunc_always, т.е. тест строения всегда проходит.
- Значение ref stensil сопоставляется со значением strencil следующим образом:

[Карточка темы](../Темы/Drawing.md#p-5ebc5d5241b3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_func.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_func.htm)

## gpu_set_stencil_pass

`gpu_set_stencil_pass(stencil_op)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения режима работы стенки, взятой из строя, и при проведении испытания на глубину.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stencil_op` | `Constant.StencilOp` | Обязательный | Операция была выполнена при прохождении испытания как по строению, так и по глубине. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil operation taken when both the stencil and the depth test pass.

`stencil_op` — The operation executed when both stencil and depth test pass.

</details>

**Особенности применения**

- По умолчанию при прохождении испытания по строению составляет stencilop_keep.

[Карточка темы](../Темы/Drawing.md#p-2b7c4dd51d99) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_pass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_pass.htm)

## gpu_set_stencil_read_mask

`gpu_set_stencil_read_mask(read_mask)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки считывающей маски для испытания стенки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `read_mask` | `Real` | Обязательный | Маска, которая позволяет или отключает считывание отдельных битов во время испытания. |

Подсказка имён компилятора — `gpu_set_stencil_read_mask(mask)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil test read mask.

`read_mask` — A mask that enables or disables reading of individual bits during stencil test.

</details>

[Карточка темы](../Темы/Drawing.md#p-077245b540f8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_read_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_read_mask.htm)

## gpu_set_stencil_ref

`gpu_set_stencil_ref(ref)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления контрольного значения, полученного при испытании на удар по стенке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ref` | `Real` | Обязательный | Исходное значение, используемое для испытания по сценарию в диапазоне 0-255 (включая). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil test reference value.

`ref` — The stencil test reference value in range 0 to 255 (inclusive).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Функция сопоставления может быть установлена на gpu_set_stencil_func.
- Значение ref stensil сопоставляется со значением strencil следующим образом:

[Карточка темы](../Темы/Drawing.md#p-e0f3b7058544) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_ref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_ref.htm)

## gpu_set_stencil_write_mask

`gpu_set_stencil_write_mask(write_mask)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки маски теста на строку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `write_mask` | `Real` | Обязательный | Маска, которая позволяет или отключает запись отдельных битов во время испытания |

Подсказка имён компилятора — `gpu_set_stencil_write_mask(mask)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the stencil test write mask.

`write_mask` — A mask that enables or disables writing of individual bits during stencil test

</details>

**Особенности применения**

- Маска стенки используется при записи значений в буфер стенки и определяет на каждый момент, можно ли ее написать или нет.
- Подробную информацию о том, как работать с значениями битмаски, см. в Bitwise Operations.

[Карточка темы](../Темы/Drawing.md#p-26d0a0d88906) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_write_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_write_mask.htm)

## gpu_set_tex_max_aniso

`gpu_set_tex_max_aniso(maxaniso)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить текущий максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра (более подробную информацию см. в пункте gpu_get_tex_mip_filter). Входное значение должно варьироваться от 1 до 16.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `maxaniso` | `Real` | Обязательный | Максимальный уровень анизотропного фильтрации (по умолчанию: 16) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the current maximum level of anisotropy when using the tf_anisotropic filter mode (see gpu_get_tex_mip_filter() for more information). The input value must range between 1 and 16.

`maxaniso` — The maximum level for anisotropic filtering (default: 16)

</details>

[Карточка темы](../Темы/Drawing.md#p-ceb5bd99bc68) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso.htm)

## gpu_set_tex_max_aniso_ext

`gpu_set_tex_max_aniso_ext(sampler_index, maxaniso)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра (более подробную информацию см. в пункте gpu_get_tex_mip_filter()) на пробоотборнике программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |
| `maxaniso` | `Real` | Обязательный | Максимальный анизотропный уровень, используемый для проверки (по умолчанию: 16). |

Подсказка имён компилятора — `gpu_set_tex_max_aniso_ext(sampler_id,maxaniso)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the maximum level of anisotropy when using the tf_anisotropic filter mode (see gpu_get_tex_mip_filter() for more information) on a shader sampler.

`sampler_index` — The index of the shader sampler to get

`maxaniso` — The maximum anisotropic level to use (default: 16).

</details>

[Карточка темы](../Темы/Drawing.md#p-6e545fec5107) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso_ext.htm)

## gpu_set_tex_max_mip

`gpu_set_tex_max_mip(maxmip)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить установленный в настоящее время максимальный уровень mipmap, который будет использоваться, где значение 0 является самым высоким разрешением, 1 - использовать первую карту, 2 - вторым и т.д.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `maxmip` | `Real` | Обязательный | Максимальный уровень mipmap (по умолчанию: 16) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the currently set maximum mipmap level which is to be used, where a value of 0 is the highest resolution, 1 is to use the first mipmap, 2 is the second, etc.

`maxmip` — The maximum mipmap level (default: 16)

</details>

[Карточка темы](../Темы/Drawing.md#p-879acf7bcec9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip.htm)

## gpu_set_tex_max_mip_ext

`gpu_set_tex_max_mip_ext(sampler_index, maxmip)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно получить установленный в настоящее время максимальный уровень mipmap, который будет использоваться для данного образца программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |
| `maxmip` | `Real` | Обязательный | Максимальное значение mipmap для использования (по умолчанию: 16) |

Подсказка имён компилятора — `gpu_set_tex_max_mip_ext(sampler_id,maxmip)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the currently set maximum mipmap level which is to be used for a given shader sampler.

`sampler_index` — The index of the shader sampler to get

`maxmip` — The maximum mipmap level value to use (default: 16)

</details>

[Карточка темы](../Темы/Drawing.md#p-4ef854e264cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip_ext.htm)

## gpu_set_tex_min_mip

`gpu_set_tex_min_mip(minmip)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить минимальный уровень mipmap, который используется в настоящее время, где значение 0 является самым высоким разрешением, 1 - использовать первый mipmap, 2 - второй и т.д.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `minmip` | `Real` | Обязательный | Минимальный уровень mipmap для использования |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the minimum mipmap level which is currently used, where a value of 0 is the highest resolution, 1 is to use the first mipmap, 2 is the second, etc.

`minmip` — The minimum mipmap level to use

</details>

[Карточка темы](../Темы/Drawing.md#p-30ff7976c11f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip.htm)

## gpu_set_tex_min_mip_ext

`gpu_set_tex_min_mip_ext(sampler_index, minmip)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить минимальный уровень mipmap, который в настоящее время используется для данного пробоотборника программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |
| `minmip` | `Real` | Обязательный | Минимальный уровень mipmap для использования |

Подсказка имён компилятора — `gpu_set_tex_min_mip_ext(sampler_id,minmip)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the minimum mipmap level which is currently used for a given shader sampler.

`sampler_index` — The index of the shader sampler to get

`minmip` — The minimum mipmap level to use

</details>

[Карточка темы](../Темы/Drawing.md#p-7057fc8060f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip_ext.htm)

## gpu_set_tex_mip_bias

`gpu_set_tex_mip_bias(bias)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение mipmap, где значение 0 равно нулю, 1 равняется первому mipmap, 2 равно второму mipmap и т.д.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bias` | `Real` | Обязательный | Значение отклонения mipmap (по умолчанию: 0) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the mipmap bias value, where a value of 0 equals no bias, 1 equals the first mipmap, 2 equals the second mipmap, etc.

`bias` — The mipmap bias value to use (default: 0)

</details>

[Карточка темы](../Темы/Drawing.md#p-4ac0e8d8bfc1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias.htm)

## gpu_set_tex_mip_bias_ext

`gpu_set_tex_mip_bias_ext(sampler_index, bias)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить значение mipmap для данного пробоотборника программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |
| `bias` | `Real` | Обязательный | Значение отклонения mipmap (по умолчанию: 0) |

Подсказка имён компилятора — `gpu_set_tex_mip_bias_ext(sampler_id,bias)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the mipmap bias value for a given shader sampler.

`sampler_index` — The index of the shader sampler to get

`bias` — The mipmap bias value to use (default: 0)

</details>

[Карточка темы](../Темы/Drawing.md#p-bae46bbe5f75) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias_ext.htm)

## gpu_set_tex_mip_enable

`gpu_set_tex_mip_enable(setting)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить, выключено ли микромафирование, включено ли для всего или включено только для групп текстур, выбранных в менеджере текстурной группы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `setting` | `Real` | Обязательный | Регулировка mipmap (константа, по умолчанию: mip_markedonly) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change whether mipmapping is switched off, switched on for everything, or switched on only for texture groups selected in the Texture Group Manager.

`setting` — The mipmap setting (a constant, default: mip_markedonly)

</details>

**Особенности применения**

- В случае использования шрифтов при нарисовании текста или в случае групп текстур, содержащих шрифты, могут возникнуть непредвиденные сбойы в текстовом переводе.

[Карточка темы](../Темы/Drawing.md#p-576c6717b591) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable.htm)

## gpu_set_tex_mip_enable_ext

`gpu_set_tex_mip_enable_ext(sampler_index, setting)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить, выключена ли мипмирование, включена ли для всего или включена только для текстурных групп, выбранных менеджером текстурной группы на пробоотборнике программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс выборки программы GPU для получения |
| `setting` | `Real` | Обязательный | Регулировка mipmap (константа, по умолчанию: mip_markedonly) |

Подсказка имён компилятора — `gpu_set_tex_mip_enable_ext(sampler_id,setting)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set whether mipmapping is switched off, switched on for everything or switched on only for texture groups selected in the Texture Group Manager on a shader sampler.

`sampler_index` — The index of the shader sampler to get

`setting` — The mipmap setting (a constant, default: mip_markedonly)

</details>

[Карточка темы](../Темы/Drawing.md#p-d8e0621e3a48) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable_ext.htm)

## gpu_set_tex_mip_filter

`gpu_set_tex_mip_filter(filter)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить текущий режим фильтра mip на один из трех типов поддерживаемых.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `filter` | `Real` | Обязательный | Используемый режим фильтра mip (константа, по умолчанию: tf_point). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the current mip filter mode to one of the three types supported.

`filter` — The mip filter mode to use (a constant, default: tf_point).

</details>

[Карточка темы](../Темы/Drawing.md#p-aa7b393687d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter.htm)

## gpu_set_tex_mip_filter_ext

`gpu_set_tex_mip_filter_ext(sampler_index, filter)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить режим фильтра mip для данного пробоотборника программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_index` | `Id.Uniform` | Обязательный | Индекс образца программы GPU. |
| `filter` | `Real` | Обязательный | Используемый режим фильтра mip (константа, по умолчанию: tf_point). |

Подсказка имён компилятора — `gpu_set_tex_mip_filter_ext(sampler_id,filter)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the mip filter mode for a given shader sampler.

`sampler_index` — The index of the shader sampler to get.

`filter` — The mip filter mode to use (a constant, default: tf_point).

</details>

[Карточка темы](../Темы/Drawing.md#p-d85244c2d3ba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter_ext.htm)

## gpu_set_texfilter

`gpu_set_texfilter(enable)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки фильтрации текстуры (линейной интерполяции) всех изображений, сделанных на экране игры. При включении (true) все текстуры (включая спринтные изображения) будут сглажены при нарисовании, что означает, что при масштабировании или движении при отсутствии соотношения 1:1 пикселя будет происходить "сглаживание" по различным пикселям, что может привести к размыванию изображений. Если это отключается (false), то изображения будут нарисованы на основе ближайшего пикселя при масштабировании или движении, что может привести к "блокированию" изображений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Запуск или отключение фильтрации текстуры (по умолчанию false, или значение, установленное в опциях игры) |

Подсказка имён компилятора — `gpu_set_texfilter(linear)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the texture filtering (linear interpolation) of all images drawn on the game screen. When enabled (true) all textures (includes sprites) will be smoothed when drawn, meaning that when scaled or moved if there is not a 1:1 pixel ratio then there will be a "smudging" across various pixels which may make images appear blurry. If this is disabled (false) then images will be drawn based on the nearest pixel when scaled or moving which may lead to "blocky" images.

`enable` — Whether to enable or disable texture filtering (default is false, or the value set in the Game Options)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта регулировка отменяет любую интерполяцию на стадии текстуры для программ GPU с использованием функции gpu_set_texfilter_ext().
- ПРИМЕЧАНИЕ: На цели HTML5 эта функция будет работать только с помощью ВебGL.

[Карточка темы](../Темы/Drawing.md#p-4b425cf88673) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter.htm)

## gpu_set_texfilter_ext

`gpu_set_texfilter_ext(sampler_id, enable)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки линейной интерполяции для одного пробоотборника "Slot" при использовании программ GPU в GameMaker. Когда она включена (true), текстура пробоотборника будет сглажена, и если она отключена (false), то изображения будут нарисованы на основе ближайшего пикселя. По умолчанию значение является значением, установленным в Global Game Operations для вашей игры, или значением, использующим функцию gpu_set_texfilter().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Идентификатор образца из программы GPU. |
| `enable` | `Bool` | Обязательный | Включить или отключить фильтр текстуры (true/false) |

Подсказка имён компилятора — `gpu_set_texfilter_ext(sampler_id,linear)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the linear interpolation for a single sampler "slot" when using Shaders in GameMaker. When this is enabled (true) the sampler texture will be smoothed and if this is disabled (false) then images will be drawn based on the nearest pixel. The default value is that set by the Global Game Options for your game, or that set using the function gpu_set_texfilter().

`sampler_id` — The sampler id from the shader.

`enable` — Enable or disable texture filtering (true / false)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: При вызове функции gpu_set_texfilter() эта регулировка будет отключена значением.
- ПРИМЕЧАНИЕ: На цели HTML5 эта функция будет работать только с помощью ВебGL.

[Карточка темы](../Темы/Drawing.md#p-11824dc8401c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter_ext.htm)

## gpu_set_texrepeat

`gpu_set_texrepeat(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для указания на GameMaker, должны ли текстуры повторяться (true) или нет (false) в случае использования моделей и примитивных устройств. При включении GPU будет рассматривать координаты ультрафиолетового излучения вне диапазона 0-1 как входящие в этот диапазон (например, 1.2, 2.2, 3.2 и т.д., все становятся 0,2), что вызывает повторение текстового изображения, вместо того чтобы зажимать их между 0 и 1 (без повторения).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить фильтр текстуры (true/false) |

Подсказка имён компилятора — `gpu_set_texrepeat(repeat)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to indicate to GameMaker whether textures should repeat (true) or not (false) when used with models and primitives. When enabled the GPU will treat UV coordinates outside of the 0 to 1 range as inside this range (e.g. 1.2, 2.2, 3.2, etc., all become 0.2) which causes texture images to repeat, instead of clamping them between 0 and 1 (no repetition).

`enable` — Enable or disable texture filtering (true / false)

</details>

**Особенности применения**

- Примечание: Изображения и фона всегда рисуются без повторения, так что, как только вы нарисуете спрайтное изображение или фон, это значение перезапускается до false. Это поведение по умолчанию не повлияет на параметры стадии текстуры (т.е. вызов функции будет, но внутренняя настройка не будет).
- ПРИМЕЧАНИЕ Эта регулировка переключит на любую стадию текстуры, установленную для программ GPU при использовании функции gpu_set_texrepeat_ext.
- Обычно ширина текстуры и высота составляют 0-1, но если вы указываете значение, превышающее 1 по умолчанию, остальное не наносится (вся текстура будет нарисована с "пустым" сечением, соответствующим процентной доле более 1, которая используется.

[Карточка темы](../Темы/Drawing.md#p-8f844f33e7ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat.htm)

## gpu_set_texrepeat_ext

`gpu_set_texrepeat_ext(sampler_id, enable)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения того, повторяет ли один образец "разборка" указанную текстуру при использовании программ GPU в GameMaker. Установка его на true повторит текстуру, если координаты uv находятся вне диапазона 0-1, тогда как настройка false не будет означать повторения. Заметьте, что для работы над одним спрайтом изображение нужно будет помещать как на "Separate Texture Page" в Sprite Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Идентификатор образца из программы GPU. |
| `enable` | `Bool` | Обязательный | Включить или отключить фильтр текстуры (true/false) |

Подсказка имён компилятора — `gpu_set_texrepeat_ext(sampler_id,repeat)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set whether a single sampler "slot" repeats the given texture when using Shaders in GameMaker. Setting it to true will repeat the texture if the uv coordinates are outside of the 0-1 range, while a setting of false will mean no repeating. Note that for this to work on a single sprite the sprite will need to be marked as being on a "Separate Texture Page" in the Sprite Editor.

`sampler_id` — The sampler id from the shader.

`enable` — Enable or disable texture filtering (true / false)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта регулировка будет отключена значением, установленным при вызове функции gpu_set_texrepeat().

[Карточка темы](../Темы/Drawing.md#p-da38e424e230) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat_ext.htm)

## gpu_set_zfunc

`gpu_set_zfunc(cmp_func)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения режима сопоставления z-буфера (более подробную информацию см. в пункте gpu_set_ztestenable().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `cmp_func` | `Constant.ZFunction` | Обязательный | Используемый режим сопоставления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the z-buffer testing comparison mode (see gpu_set_ztestenable() for more information).

`cmp_func` — The comparison mode to use

</details>

**Особенности применения**

- Имеющиеся для использования значения являются следующими константами (по умолчанию значение составляет cmpfunc_lessequal):

[Карточка темы](../Темы/Drawing.md#p-f5bd43faeeaf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zfunc.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zfunc.htm)

## gpu_set_ztestenable

`gpu_set_ztestenable(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для перетасовки z-буферных испытаний при включении или выключении. При включении результатов испытаний GPU на основе каждого пикселя, если исходный пиксель ближе к пикселю назначения, который определяет, нарисован ли он. Обратите внимание, что результаты сопоставления по умолчанию проверяются, если значение z пикселя меньше или равно (cmpfunc_lessequal), чем значение пикселя, на которое нарисован пиксель, но это можно изменить с помощью функции gpu_set_zfunc().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить испытание z-буфера (true или false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to toggle z-buffer testing on or off. When enabled the GPU tests on a per-pixel basis if the source pixel is closer than the destination pixel, which determines whether it is drawn. Note that the default comparison checks if the z value of a pixel is less or equal (cmpfunc_lessequal) than that of the pixel drawn to, but this can be changed using function gpu_set_zfunc().

`enable` — Enable or disable z-buffer testing (true or false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это поведение по умолчанию, но вы можете изменить это путем изменения типа сопоставления, используемого для испытания z-буфера (см. функцию gpu_set_zfunc).
- По сути, когда z-тест отменяется и у вас есть два объекта, рисущие в одно и то же пространство, оба объекта будут переданы независимо от того, будет ли один из них перегружать другой, что приведет к ненужному вводу команд.
- По умолчанию испытание z-буфера отменяется (false).

[Карточка темы](../Темы/Drawing.md#p-a1b03f797a01) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_ztestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_ztestenable.htm)

## gpu_set_zwriteenable

`gpu_set_zwriteenable(enable)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для вытяжки (true) и выключения (false) глубины с помощью z-буффера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Используемый режим сопоставления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to toggle on (true) and off (false) depth ordering using the z-buffer.

`enable` — The comparison mode to use

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Описание приводится для режима сопоставления по умолчанию z-тестирования, однако это положение может быть изменено.
- Когда объект вводится в GameMaker году, глубина генерированного пикселя (его координаты z) хранится в z-буффере, тогда, если на том же пикселе должен быть выставлен другой объект, то две глубины сравниваются (z-тест - см. gpu_set_ztestenable), а одна "ближайшая" к наблюдателю затем сохраняется на z-буфере, заменяя старую.
- Однако, это не всегда то, что вы хотите, и бывают моменты, когда вы можете хотеть что-то нарисовать над всем остальным, независимо от его значения z.

[Карточка темы](../Темы/Drawing.md#p-a6f5730d267e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zwriteenable.htm)

## make_color_hsv

`make_color_hsv(hue, sat, val)` → `Constant.Color`

**Статус** — американское написание, Pure=`true`.

Эта функция создает цвет, основанный на хью, насыщении и параметрах ценности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `hue` | `Real` | Обязательный | Цвет |
| `sat` | `Real` | Обязательный | Как насыщен цвет |
| `val` | `Real` | Обязательный | Как темно цвет |

Подсказка имён компилятора — `make_color_hsv(hue,saturation,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a color based on the hue, saturation and value components.

`hue` — The hue of the color

`sat` — How saturated the color is

`val` — How dark the color is

</details>

**Особенности применения**

- GameMaker предусматривает эту функцию (а также другие функции), с тем чтобы пользователь мог сделать свой собственный цвет.
- Сделать цвет HSV примером.

[Карточка темы](../Темы/Drawing.md#p-47b6bf76e44c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_hsv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_hsv.htm)

## make_color_rgb

`make_color_rgb(red, green, blue)` → `Constant.Color`

**Статус** — американское написание, Pure=`true`.

Эта функция создает цвет, основанный на красных, зеленых и синих компонентах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `red` | `Real` | Обязательный | Красный элемент цвета |
| `green` | `Real` | Обязательный | Зеленый компонент цвета |
| `blue` | `Real` | Обязательный | Синий элемент цвета |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a color based on the red, green and blue components.

`red` — The red component of the color

`green` — The green component of the color

`blue` — The blue component of the color

</details>

**Особенности применения**

- GameMaker предусматривает эту функцию (а также другие функции), с тем чтобы пользователь мог сделать свой собственный цвет.
- Сделать RGB цветным примером.

[Карточка темы](../Темы/Drawing.md#p-f5c4cd9a7b0a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_rgb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_rgb.htm)

## make_colour_hsv

`make_colour_hsv(hue, sat, val)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция создает цвет, основанный на хмельной, насыщенной и ценной компонентах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `hue` | `Real` | Обязательный | Цвет |
| `sat` | `Real` | Обязательный | Как насыщен цвет |
| `val` | `Real` | Обязательный | Как темно цвет |

Подсказка имён компилятора — `make_colour_hsv(hue,saturation,value)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a colour based on the hue, saturation and value components.

`hue` — The hue of the colour

`sat` — How saturated the colour is

`val` — How dark the colour is

</details>

**Особенности применения**

- GameMaker предусматривает эту функцию (а также другие функции), с тем чтобы пользователь мог сделать свой собственный цвет.
- Сделать цвет HSV примером.

[Карточка темы](../Темы/Drawing.md#p-47b6bf76e44c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_hsv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_hsv.htm)

## make_colour_rgb

`make_colour_rgb(red, green, blue)` → `Real`

**Статус** — британское написание, Pure=`true`.

Эта функция создает цвет, основанный на красных, зеленых и синих компонентах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `red` | `Real` | Обязательный | Красный элемент цвета |
| `green` | `Real` | Обязательный | Зеленый элемент цвета |
| `blue` | `Real` | Обязательный | Синий элемент цвета |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a colour based on the red, green and blue components.

`red` — The red component of the colour

`green` — The green component of the colour

`blue` — The blue component of the colour

</details>

**Особенности применения**

- GameMaker предусматривает эту функцию (а также другие функции), с тем чтобы пользователь мог сделать свой собственный цвет.
- Сделать RGB цветным примером.

[Карточка темы](../Темы/Drawing.md#p-f5c4cd9a7b0a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_rgb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_rgb.htm)

## merge_color

`merge_color(col1, col2, amount)` → `Constant.Color`

**Статус** — американское написание, Pure=`true`.

С помощью функции можно взять два цвета и затем объединить их вместе, чтобы создать новый цвет. Количество каждого из цветов компонентов может быть определено путем изменения аргумента "погрешность", где значение 0 возвратит первый цвет (col1), значение 1 возвратит второй цвет (col2), а значение между ними возвратит соответствующий набор. Например, значение 0,5 будет смешивать два цвета поровну.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col1` | `Constant.Color` | Обязательный | Первый цвет, который сливается |
| `col2` | `Constant.Color` | Обязательный | Второй цвет, который сливается |
| `amount` | `Real` | Обязательный | Как много из каждого цвета должно быть слито. Например, 0 возвратит соль 1, 1 возвратит соль 2 и 0,5 возвратит слияние обоих цветов одинаково. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can take two colors and then merge them together to make a new color. The amount of each of the component colors can be defined by changing the "amount" argument, where a value of 0 will return the first color (col1), a value of 1 will return the second color (col2) and a value in between will return the corresponding mix. For example, a value of 0.5 will mix the two colors equally.

`col1` — The first color to merge

`col2` — The second color to merge

`amount` — How much of each color should be merged. For example, 0 will return col1, 1 will return col2, and 0.5 would return a merge of both colors equally.

</details>

[Карточка темы](../Темы/Drawing.md#p-e833bff9c46d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/merge_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/merge_colour.htm)

## merge_colour

`merge_colour(col1, col2, amount)` → `Real`

**Статус** — британское написание, Pure=`true`.

С помощью функции можно взять два цвета и затем объединить их вместе, чтобы сделать новый цвет. Количество каждого из цветов компонентов может быть определено путем изменения аргумента "показатель", где значение 0 возвратит первый цвет (col1), значение 1 возвратит второй цвет (col2), а значение между ними возвратит соответствующий набор. Например, значение 0,5 будет смешивать два цвета в равной степени.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `col1` | `Constant.Color` | Обязательный | Первый цвет, который слился |
| `col2` | `Constant.Color` | Обязательный | Второй цвет, который сливается |
| `amount` | `Real` | Обязательный | Какова доля каждого цвета, который следует объединить. Например, 0 возвратит соль 1, 1 возвратит соль 2 и 0,5 возвратит слияние обоих цветов в равной степени |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can take two colours and then merge them together to make a new colour. The amount of each of the component colours can be defined by changing the "amount" argument, where a value of 0 will return the first colour (col1), a value of 1 will return the second colour (col2) and a value in between will return the corresponding mix. For example, a value of 0.5 will mix the two colours equally.

`col1` — The first colour to merge

`col2` — The second colour to merge

`amount` — How much of each colour should be merged. For example, 0 will return col1, 1 will return col2, and 0.5 would return a merge of both colours equally

</details>

[Карточка темы](../Темы/Drawing.md#p-e833bff9c46d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/merge_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/merge_colour.htm)

## part_emitter_burst

`part_emitter_burst(ps, ind, parttype, number)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет вам установить эмиттер для разрыва конкретного типа частиц и обычно используется в сигналах тревоги и уничтожает события, поскольку это не код, который создает количество частиц, указанных одновременно после распределения, формы и положения функции part_emitter_region(). Если вы хотите, чтобы частицы появились каждый шаг, вы должны использовать вместо этого функцию part_emitter_stream().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера, из которого должен взорваться. |
| `parttype` | `Id.ParticleType` | Обязательный | Индекс (тип) частиц, которые будут созданы. |
| `number` | `Real` | Обязательный | Количество частиц, которые нужно создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function allows you to set an emitter to burst a specific type of particle and is typically used in alarms and destroy events as it is a one off code that creates the number of particles specified all at once following the distribution, shape and position set by the function part_emitter_region(). Should you need the particles to appear every step, you should be using the function part_emitter_stream() instead.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter to burst from.

`parttype` — The index (type) of the particles to be created.

`number` — The number of particles to create.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если вам нужны частицы для каждого шага, вы должны использовать функцию part_emitter_stream вместо того, чтобы называть эту функцию каждой ступенькой.

[Карточка темы](../Темы/Drawing.md#p-611c5115b036) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_burst.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_burst.htm)

## part_emitter_clear

`part_emitter_clear(ps, ind)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить данный излучатель от конкретной системы частиц обратно в его состояние по умолчанию. Это также остановит любые частицы, которые поступают из из излучателя в то время, и если вы хотите снова использовать излучатель, вам нужно установить положение области и тип частиц с помощью функции part_emitter_region().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера очистить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear the given emitter from the specified particle system back to its default state. This will also stop any particles that are being streamed from the emitter at the time, and if you wish to use the emitter again you will need to set the region position and particle type using the part_emitter_region() function.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter to clear.

</details>

[Карточка темы](../Темы/Drawing.md#p-44238bddb891) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_clear.htm)

## part_emitter_create

`part_emitter_create(ps)` → `Id.ParticleEmitter`

**Статус** — Pure=`false`.

Эта функция должна использоваться для создания нового эмиттера и отнесения его к данной системе частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, которая создает эмиттер. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function must be used to create a new emitter and assign it to a given particle system. The emitter must be destroyed when no longer being used to prevent memory leaks

`ps` — The particle system to create the emitter in.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Идентификаторы эмиттера, возвращенные с помощью этой функции, повторно используются, например, если вы создадите три источника частиц, они будут иметь идентификаторы 0, 1 и 2. Если вы уничтожите второй излучатель (который получил идентификатор 1) с использованием part_emitter_destroy и затем создадит другой излучатель, то этот излучатель будет повторно использовать идентификатор 1.
- Функция возвращает идентификатор нового эмиссионного устройства, который должен храниться в переменной и использоваться во всех дополнительных функциях, содержащих ссылки на излучатель, а сам излучатель должен быть уничтожен, когда он больше не используется для предотвращения утечки памяти (это может быть достигнуто с использованием конкретных функций излучателя уничтожения (part_emitter_destroy/part_emitter_destroy_all) или путем разрушения всей системы частиц, к которой относится излучатель (part_system_destroy).
- Это создаст новый излучатель частиц в существующей системе частиц, хранящейся в Sname, и сохранит его идентификатор в переменной p_emit.

[Карточка темы](../Темы/Drawing.md#p-d2de76b2afbe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_create.htm)

## part_emitter_delay

`part_emitter_delay(ps, ind, delay_min, delay_max, delay_unit)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно настроить задержку эмиттера до того, как он разобьет первые частицы, когда он находится в режиме потока.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера. |
| `delay_min` | `Real` | Обязательный | Минимальная продолжительность задержки. |
| `delay_max` | `Real` | Обязательный | Максимальная продолжительность задержки. |
| `delay_unit` | `Constant.TimeSourceUnits` | Обязательный | Установки, в которых измеряется задержка. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can configure an emitter's delay before it bursts first particles when it is in a stream mode.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter.

`delay_min` — The minimum length of the delay.

`delay_max` — The maximum length of the delay.

`delay_unit` — The units that the delay is measured in.

</details>

**Особенности применения**

- Время отсчёта при отключении излучателя при помощи part_emitter_enable.
- Значение задержки выбирается как случайное значение в пределах от delay_min до delay_max.

[Карточка темы](../Темы/Drawing.md#p-4a73dd87da6c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_delay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_delay.htm)

## part_emitter_destroy

`part_emitter_destroy(ps, ind)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит удалить конкретный эмиттер из данной системы и удалить его из памяти (это также остановит любые частицы от образования данным эмиссиором, но не удаляет существующие из помещения). Эта функция должна быть всегда названа, когда данный эмиссионер больше не нужен для системы для предотвращения утечки и ошибок в памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, чтобы уничтожить эмиттер. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера, который должен уничтожить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove the specified emitter from the given system and clear it from memory (this will also stop any particles from being produced by the given emitter, but does NOT remove existing ones from the room). This function should always be called when the given emitter is no longer needed for the system to prevent memory leaks and errors.

`ps` — The particle system to destroy the emitter from.

`ind` — The index of the emitter to destroy.

</details>

**Особенности применения**

- Для уничтожения системы частиц, включая все существующие источники и частицы, в ней используется part_system_destroy.
- Это также остановит образование частиц данным излучателем.

[Карточка темы](../Темы/Drawing.md#p-1bb32d7a9a8a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy.htm)

## part_emitter_destroy_all

`part_emitter_destroy_all(ps)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит удалить все определенные излучатели из данной системы и удалить их из памяти (это также остановит любые частицы от образования данным излучателем, но не удалит существующие из помещения). Эта функция должна быть всегда названа, когда излучатели больше не нужны для системы для предотвращения утечки и ошибок в памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, чтобы уничтожить всех источников. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will remove all defined emitters from the given system and clear them from memory (this will also stop any particles from being produced by the given emitter, but does NOT remove existing ones from the room). This function should always be called when the emitters are no longer needed for the system to prevent memory leaks and errors.

`ps` — The particle system to destroy all emitters from.

</details>

**Особенности применения**

- Для уничтожения системы частиц, включая все существующие источники и частицы, в ней используется part_system_destroy.
- Это также остановит производство частиц из источников.

[Карточка темы](../Темы/Drawing.md#p-ced25b83998b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy_all.htm)

## part_emitter_enable

`part_emitter_enable(ps, ind, enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно включить или отключить излучатель частиц. Неактивные излучатели частиц не обновляются и не передаются, и они не создают новых частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера, предназначенный для установки или отключения. |
| `enable` | `Bool` | Обязательный | Включить (true) или отключить (false) излучатель частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable a particle emitter. Disabled particle emitters are not updated nor rendered and they do not spawn new particles.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter to enable or disable.

`enable` — Enable (true) or disable (false) the particle emitter.

</details>

**Особенности применения**

- Затем два излучателя "включаются" с использованием part_emitter_stream: каждый из них имеет конфигурацию для создания двух частиц на шаг.
- Наконец, поскольку они являются динамичными ресурсами, излучатели частиц, система и тип уничтожаются в ходе очистки.

[Карточка темы](../Темы/Drawing.md#p-5c4a07f75a77) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_enable.htm)

## part_emitter_exists

`part_emitter_exists(ps, ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли индексируемый в данной системе излучатель частиц. Обратите внимание, что если проверяемая переменная не является первоначальной переменной (что в противном случае излучатель частиц будет иметь свой индекс), это вызовет ошибку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц для проверки на выброс. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера, который нужно искать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if the given particle emitter indexed exists in the given system or not. Note that if the variable being checked is an uninitialised variable (that a particle emitter would otherwise have its index assigned to) this will throw an error.

`ps` — The particle system to check for an emitter.

`ind` — The index of the emitter to search for.

</details>

[Карточка темы](../Темы/Drawing.md#p-5c54aef5f9fe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_exists.htm)

## part_emitter_interval

`part_emitter_interval(ps, ind, interval_min, interval_max, interval_unit)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно настроить интервал между отдельными частицами, разрывающимися при режиме потока.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера. |
| `interval_min` | `Real` | Обязательный | Минимальная длина интервала. |
| `interval_max` | `Real` | Обязательный | Максимальная длина интервала. |
| `interval_unit` | `Constant.TimeSourceUnits` | Обязательный | Установки, в которых измеряется интервал. |

Подсказка имён компилятора — `part_emitter_interval(ps,ind,interval_min,interval_max,inerval_unit)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can configure the interval between individual particle bursts when an emitter is in a stream mode.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter.

`interval_min` — The minimum length of the interval.

`interval_max` — The maximum length of the interval.

`interval_unit` — The units that the interval is measured in.

</details>

**Особенности применения**

- Время отсчёта при отключении излучателя при помощи part_emitter_enable.
- Каждый раз, когда интервал размножается, т.е. после каждого разрыва, новое значение для интервала выбирается в качестве случайного значения от interval_min до interval_max.

[Карточка темы](../Темы/Drawing.md#p-561b75de34d8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_interval.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_interval.htm)

## part_emitter_region

`part_emitter_region(ps, ind, xmin, xmax, ymin, ymax, shape, distribution)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения положения эмиссии частиц в данном помещении.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Указатель измерительного устройства. |
| `xmin` | `Real` | Обязательный | Х координаты левой стороны региона. |
| `xmax` | `Real` | Обязательный | Х координаты правой стороны. |
| `ymin` | `Real` | Обязательный | Координаты y верхушки региона. |
| `ymax` | `Real` | Обязательный | Координаты y дно региона. |
| `shape` | `Constant.ParticleRegionShape` | Обязательный | Форма региона. |
| `distribution` | `Constant.ParticleDistribution` | Обязательный | Стиль распределения частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the position of a particle emitter within the current room.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter to set.

`xmin` — The x coordinate of the left side of the region.

`xmax` — The x coordinate of the right side.

`ymin` — The y coordinate of the top of the region.

`ymax` — The y coordinate of the bottom of the region.

`shape` — The shape of the region.

`distribution` — The distribution style of the particles.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вам нужен эмиттер для перемещения с объектом, вы должны будете использовать эту функцию в Step случае и обновлять положение эмиссии таким образом. Следует также отметить, что в тех случаях, когда вам не нужно создавать частицы в зоне или с конкретным распределением, часто легче использовать part_particles_create.
- Вы определяете граничную коробку зоны внутри системы и затем используете любую из рядов постоянных для определения конечной формы эмиттера в этом граничном ящике, а также распределения частиц в форме.
- Помимо форм распределения, вы можете также определить кривую распределения частиц, которые должны быть выброшены.

[Карточка темы](../Темы/Drawing.md#p-8f268d003b8b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_region.htm)

## part_emitter_relative

`part_emitter_relative(ps, ind, enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно предусмотреть относительное время для эмиттера, что означает, что количество частиц, которые он разрывает или струится, становится относительно его площади.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера. |
| `enable` | `Bool` | Обязательный | Включить (true) или отключить (false) относительный режим. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable relative mode for an emitter, which means that the number of particles it burst or streams becomes relative to its area.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter.

`enable` — Enable (true) or disable (false) relative mode.

</details>

[Карточка темы](../Темы/Drawing.md#p-05552ef27e3f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_relative.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_relative.htm)

## part_emitter_stream

`part_emitter_stream(ps, ind, parttype, number)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет вам установить эмиттер для потока конкретного типа частиц и обычно используется в создании события, поскольку это одиночество, которое устанавливает эмиссионатор для создания количества частиц, указанных на каждом этапе игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Система частиц, в которой находится излучатель. |
| `ind` | `Id.ParticleEmitter` | Обязательный | Индекс эмиттера, из которого должен взорваться. |
| `parttype` | `Id.ParticleType` | Обязательный | Индекс (тип) частиц, которые будут созданы. |
| `number` | `Real` | Обязательный | Количество частиц, которые могут создаваться на шаг. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function allows you to set an emitter to stream a specific type of particle and is typically used in the create event as it is a one-off code that sets the emitter to generate the number of particles specified every step of the game thereafter.

`ps` — The particle system that the emitter is in.

`ind` — The index of the emitter to burst from.

`parttype` — The index (type) of the particles to be created.

`number` — The number of particles to create per step.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если вам нужно, чтобы частицы появились одновременно, а не каждый шаг, вы должны использовать функцию part_emitter_burst.
- Эта функция обычно используется в Create событии, поскольку она является одноразовым кодом, который устанавливает эмиттер для получения количества частиц, указанных на каждом этапе игры.

[Карточка темы](../Темы/Drawing.md#p-181f185d92e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_stream.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_stream.htm)

## part_particles_burst

`part_particles_burst(ind, x, y, partsys)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет разрушать все частицы, определенные в активе системы частиц в любом положении в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |
| `x` | `Real` | Обязательный | Координаты x места разрыва частиц. |
| `y` | `Real` | Обязательный | Координаты y, где раздуть частицы. |
| `partsys` | `Asset.GMParticleSystem` | Обязательный | Система частиц взорвется. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function allows you to burst all particles defined in a particle system asset at any position in the room.

`ind` — The index of the particle system.

`x` — The x coordinate of where to burst the particles.

`y` — The y coordinate of where to burst the particles.

`partsys` — The particle system asset to burst.

</details>

**Особенности применения**

- Примечание Частицы не будут создаваться для каких-либо нетрудоспособных источников в активе системы частиц (который может быть неконтролируемым).
- Функция позволяет быстро добавить эффект частиц, который вы сделали в редакторе системы частиц в существующую систему частиц.
- Это как если бы вы добавили излучателей внутрь этой системы частиц к данной системе частиц и затем вызвали бы part_emitter_burst на всех.

[Карточка темы](../Темы/Drawing.md#p-7317187171c5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_burst.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_burst.htm)

## part_particles_clear

`part_particles_clear(ind)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно очистить все частицы, созданные системой в настоящее время из комнаты. Она не перезагрузит и не удаляет сами типы частиц, только их визуальное представление, и если у вас есть частицы, которые движутся из эмиттера, эти частицы исчезают, но начнут появляться снова после вызова этого кода.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear all the particles currently created by the system from the room. It does not reset or remove the particle types themselves, just their visual representation, and if you have any object streaming particles from an emitter, these particles disappear but will begin to appear again the next step after calling this code.

`ind` — The index of the particle system.

</details>

[Карточка темы](../Темы/Drawing.md#p-078da0742a83) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_clear.htm)

## part_particles_count

`part_particles_count(ind)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно проверить, есть ли в настоящее время частицы в комнате, и она также вернет их количество.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a particle system currently has any particles created in the room, and it will return the number of them too.

`ind` — The index of the particle system.

</details>

[Карточка темы](../Темы/Drawing.md#p-4902980e7518) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_count.htm)

## part_particles_create

`part_particles_create(ind, x, y, parttype, number)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция идеальна для тех эффектов, которые не требуют каких-либо функций, предлагаемых источниками частиц (например, для создания дыма от ракеты или простого взрывного эффекта), поскольку она позволяет быстро и легко создавать частицы в любом положении в комнате игры. Обратите внимание, что вы должны были создать систему частиц и тип частиц ранее для этой функции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |
| `x` | `Real` | Обязательный | Х координаты места создания частиц. |
| `y` | `Real` | Обязательный | У координирует, где создать частицы. |
| `parttype` | `Id.ParticleType` | Обязательный | Индекс (тип) частиц, которые будут созданы. |
| `number` | `Real` | Обязательный | Количество частиц, которые нужно создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is ideal for those effects that do not require any of the functionality offered by particle emitters (for example, to create smoke from a missile, or a simple explosion effect) as it permits you to quickly and easily create particles at any position in the game room. Note that you must have created the particle system and the particle type previously for this function to be used.

`ind` — The index of the particle system.

`x` — The x coordinate of where to create the particles.

`y` — The y coordinate of where to create the particles.

`parttype` — The index (type) of the particles to be created.

`number` — The number of particles to create.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы должны были создать систему частиц и тип частиц, ранее использовавшийся для этой функции.
- Идеально для тех эффектов, которые не требуют какой-либо функции, предлагаемой эмиттерами частиц (например, для образования дыма от ракеты или простого взрывного эффекта).

[Карточка темы](../Темы/Drawing.md#p-c21713ed3504) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create.htm)

## part_particles_create_color

`part_particles_create_color(ind, x, y, parttype, color, number)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция идеальна для тех эффектов, которые не требуют каких-либо функций, предлагаемых источниками частиц (например, для создания дыма от ракеты или простого взрывного эффекта), поскольку она позволяет быстро и легко создавать частицы в любом положении в комнате игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |
| `x` | `Real` | Обязательный | Х координаты места создания частиц. |
| `y` | `Real` | Обязательный | У координирует, где создать частицы. |
| `parttype` | `Id.ParticleType` | Обязательный | Индекс (тип) частиц, которые будут созданы. |
| `color` | `Constant.Color` | Обязательный | Цвет, смешанный для частиц. |
| `number` | `Real` | Обязательный | Количество частиц, которые нужно создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is ideal for those effects that do not require any of the functionality offered by particle emitters (for example, to create smoke from a missile, or a simple explosion effect) as it permits you to quickly and easily create particles at any position in the game room.

`ind` — The index of the particle system.

`x` — The x coordinate of where to create the particles.

`y` — The y coordinate of where to create the particles.

`parttype` — The index (type) of the particles to be created.

`color` — The color blending for the particles.

`number` — The number of particles to create.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы должны были создать систему частиц и тип частиц, ранее использовавшийся для этой функции.
- Идеально для тех эффектов, которые не требуют какой-либо функции, предлагаемой эмиттерами частиц (например, для образования дыма от ракеты или простого взрывного эффекта).
- Вы также можете раскрасить частицы "на мухах", когда они созданы с этой функцией, и этот цвет будет превышен предопределённого цвета частицы, но он не смешивает этот цвет на протяжении всего срока существования частицы.

[Карточка темы](../Темы/Drawing.md#p-25ac11ffc834) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create_colour.htm)

## part_particles_create_colour

`part_particles_create_colour(ind, x, y, parttype, colour, number)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция идеальна для тех эффектов, которые не требуют каких-либо функций, предлагаемых источниками частиц (например, для создания дыма от ракеты или простого взрывного эффекта), поскольку она позволяет быстро и легко создавать частицы в любом положении в комнате игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |
| `x` | `Real` | Обязательный | Х координаты места создания частиц. |
| `y` | `Real` | Обязательный | У координирует, где создать частицы. |
| `parttype` | `Id.ParticleType` | Обязательный | Индекс (тип) частиц, которые будут созданы. |
| `colour` | `Constant.Color` | Обязательный | Цвет, смешанный для частиц. |
| `number` | `Real` | Обязательный | Количество частиц, которые нужно создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is ideal for those effects that do not require any of the functionality offered by particle emitters (for example, to create smoke from a missile, or a simple explosion effect) as it permits you to quickly and easily create particles at any position in the game room.

`ind` — The index of the particle system.

`x` — The x coordinate of where to create the particles.

`y` — The y coordinate of where to create the particles.

`parttype` — The index (type) of the particles to be created.

`colour` — The colour blending for the particles.

`number` — The number of particles to create.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Вы должны были создать систему частиц и тип частиц, ранее использовавшийся для этой функции.
- Идеально для тех эффектов, которые не требуют какой-либо функции, предлагаемой эмиттерами частиц (например, для образования дыма от ракеты или простого взрывного эффекта).
- Вы также можете раскрасить частицы "на мухах", когда они созданы с этой функцией, и этот цвет будет превышен предопределённого цвета частицы, но он не смешивает этот цвет на протяжении всего срока существования частицы.

[Карточка темы](../Темы/Drawing.md#p-25ac11ffc834) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create_colour.htm)

## part_system_angle

`part_system_angle(ind, angle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для изменения вращения системы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц для изменения вращения. |
| `angle` | `Real` | Обязательный | Новое вращение системы частиц в градусах. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change the rotation of the particle system.

`ind` — The index of the particle system to change the rotation of.

`angle` — The new rotation of the particle system in degrees.

</details>

**Особенности применения**

- Это получает направление от положения объекта в направлении курсора мыши, и применяется это как угол системы частиц.

[Карточка темы](../Темы/Drawing.md#p-d6676838b342) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_angle.htm)

## part_system_automatic_draw

`part_system_automatic_draw(ind, automatic)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для отключения чертежей системы частиц, с тем чтобы не было видно никаких изменений, сделанных в системе (автоматически или иным образом).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц должен изменяться. |
| `automatic` | `Bool` | Обязательный | Независимо от того, на чём (правда) находится автоматический рисунок (ложное или нет). |

Подсказка имён компилятора — `part_system_automatic_draw(ind,draw)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to switch off the drawing of a particle system so that any updates done to the system (automatic or otherwise) will not be seen.

`ind` — The index of the particle system to change.

`automatic` — Whether automatic drawing is on (true) or not (false).

</details>

**Особенности применения**

- Если вы используете простые эффекты, созданные функциями effect_create_above или effect_create_below, то вы можете использовать значения 0 (для нижепоследствия) или 1 (для вышеизложенного эффекта) в качестве индекса системы частиц и таким образом изменить автоматические обновления для этих функций (это также будет работать для обновления для эффекта GML Visual частиц).
- Это чисто визуальный опцион, и при установке на false вы не сможете видеть частицы так, как они не нарисованы, но они все еще существуют и меняют положение, цвет и т.д., как обычно.

[Карточка темы](../Темы/Drawing.md#p-9488fcfb25b9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_draw.htm)

## part_system_automatic_update

`part_system_automatic_update(ind, automatic)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция контролирует, будет ли GameMaker обновлять систему частиц автоматически или нет, и обычно вам не нужно использовать эту функцию как стандартное значение true (автоматическое обновление включено) это то, что вы хотите сделать.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц должен изменяться. |
| `automatic` | `Bool` | Обязательный | Независимо от того, включается ли автоматические обновления (т.е. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function controls whether GameMaker should update the particle system automatically or not, and normally you would not need to use this function as the default value of true (automatic update is on) is what you wish to happen.

`ind` — The index of the particle system to change.

`automatic` — Whether automatic updating is on (true) or not (false).

</details>

**Особенности применения**

- Если вы используете простые эффекты, созданные функциями effect_create_above или effect_create_below, то вы можете использовать значения 0 (для нижепоследствия) или 1 (для вышеизложенного эффекта) в качестве индекса системы частиц и таким образом изменить автоматические обновления для этих функций (это также будет работать для обновления для эффекта GML Visual частиц).
- Обычно вам не нужно использовать эту функцию, поскольку значение по умолчанию true (автоматическое обновление включено) является тем, что вы хотите сделать.

[Карточка темы](../Темы/Drawing.md#p-ad6d3008e398) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_update.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_update.htm)

## part_system_clear

`part_system_clear(ind)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией индексированная система может быть очищена до состояния по умолчанию, удалена все излучатели и перенастроена глубина и положение (если они были изменены).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц должен быть очищен. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can clear the indexed system to its default state, removing all emitters and resetting the depth and position (if they had been changed).

`ind` — The index of the particle system to clear.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция очистит видимые частицы в системе частиц, но она не очищает свойства частиц и не удаляет их из памяти. Для этого вы должны использовать функции part_type_clear и part_type_destroy.
- Вы должны быть осторожны, используя эту функцию, как если бы у вас был какой-либо объектный случай установки или разрыва или любое другое действие с использованием эмиттера, связанного с этой системой, вы получите ошибку, если только вы не используете функцию part_emitter_exists для проверки.

[Карточка темы](../Темы/Drawing.md#p-549b3a7f1fe6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_clear.htm)

## part_system_color

`part_system_color(ind, color, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция может использоваться для изменения цвета и альфа-измещения системы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц для изменения цвета и альфа. |
| `color` | `Constant.Color` | Обязательный | Новый цвет, с которым смешивается система частиц. c_white - это обычное отображение. |
| `alpha` | `Real` | Обязательный | Новая альфа-система частиц (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change color and alpha with which the particle system is blended.

`ind` — The index of the particle system to change the color and alpha of.

`color` — The new color with which to blend the particle system. c_white is to display it normally.

`alpha` — The new alpha of the particle system (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- Это меняет цвет системы частиц на красный с альфа 0,5.

[Карточка темы](../Темы/Drawing.md#p-65eab78d3af4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_colour.htm)

## part_system_colour

`part_system_colour(ind, colour, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция может использоваться для изменения цвета и альфа-измещения, с которыми смешивается система частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц для изменения цвета и альфа. |
| `colour` | `Constant.Color` | Обязательный | Новый цвет, с которым смешивается система частиц. С_белый должен отображать его в обычном виде. |
| `alpha` | `Real` | Обязательный | Новая альфа-система частиц (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to change colour and alpha with which the particle system is blended.

`ind` — The index of the particle system to change the colour and alpha of.

`colour` — The new colour with which to blend the particle system. c_white is to display it normally.

`alpha` — The new alpha of the particle system (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- Это меняет цвет системы частиц на красный с альфа 0,5.

[Карточка темы](../Темы/Drawing.md#p-65eab78d3af4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_colour.htm)

## part_system_create

`part_system_create([partsys])` → `Id.ParticleSystem`

**Статус** — Pure=`false`.

Эта функция используется для создания новой системы частиц и возвращает уникальный индексный номер, который должен храниться и использоваться во всех дальнейших функциях, связанных с этой системой. Системе будет присвоен регулируемый слой и установлена глубина 0. Управляемые слои не доступны пользователю и используются только для внутреннего управления, когда используется глубина вместо слоев. Обычно вы используете функцию part_system_create_layer() вместо этой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `partsys` | `Asset.GMParticleSystem` | Необязательный | Материал системы частиц для создания объектного примера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a new particle system and will return a unique index number that should be stored and used in all further functions relating to that system. The system will be assigned a managed layer and will be set to have a depth of 0. Managed layers are not accessible to the user and used only for internal management when depth is used instead of layers. Normally you would use the function part_system_create_layer() instead of this one.

`partsys` — A particle system asset to create an instance of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Система частиц, созданная с помощью этой функции, должна быть очищена вручную с использованием part_system_destroy, если она больше не используется, в противном случае вы рискуете утечкой памяти, которая негативно скажется на вашей последней игре.
- По умолчанию, если вы не проходите факультативное поле зрения, система частиц начинается пустой, т.е. без выбросов.
- Системе частиц присваивается регулируемый слой, и ее глубина должна составлять 0.

[Карточка темы](../Темы/Drawing.md#p-4cbe320cc4b8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create.htm)

## part_system_create_layer

`part_system_create_layer(layer, persistent, [partsys])` → `Id.ParticleSystem`

**Статус** — Pure=`false`.

Эта функция создаст новую систему частиц на данном слое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `layer` | `Any` | Обязательный | Идентификационное значение слоя или струны для отнесения системы частиц к (может быть любым типом слоя) |
| `persistent` | `Bool` | Обязательный | Помещать систему частиц в качестве стойкой (включено до true) или нет (включено до false) |
| `partsys` | `Asset.GMParticleSystem` | Необязательный | Материал системы частиц для создания объектного примера. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new particle system on a given layer.

`layer` — The layer ID value or string to assign the particle system to (can be any layer type)

`persistent` — Flag the particle system as persistent (set to true) or not (set to false)

`partsys` — A particle system asset to create an instance of.

</details>

**Особенности применения**

- Система частиц, созданная с использованием этой функции, обозначенной как устойчивая, должна быть очищена вручную с использованием part_system_destroy, если она больше не используется, иначе вы рискуете утечкой памяти, которая негативно скажется на вашей последней игре.
- Вы даете уникальный идентификатор слоя, возвращенный функцией layer_create, или название слоя для использования в качестве строки, например "instance_layer", и затем указываете систему как стойкую или нет.
- В факультативном порядке вы можете предоставить систему частиц, созданную с помощью редактора системы частиц.
- Система, не обозначенная как стойкая, автоматически уничтожается в конце комнаты, в которой она была создана (это то же самое, что если бы вы назвали функцию part_system_destroy и уничтожили все излучатели, связанные с системой).

[Карточка темы](../Темы/Drawing.md#p-4041a69b75be) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create_layer.htm)

## part_system_depth

`part_system_depth(ind, depth)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить глубину тянуния для системы частиц, во многом так же, как вы можете установить глубину дисперсии различных слоев в комнате, где низкая глубина тянут означает, что она появится сверху всего, что нарисовано с более высокой глубиной, и высокая глубина растягивает ее ниже всего с меньшей глубиной червей.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц должен изменяться. |
| `depth` | `Real` | Обязательный | Глубина, на которой устанавливается система частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the draw depth for the particle system, much the same as you can set the render depth of different layers within the room, where a low draw depth means that it will appear on top of all things drawn with a higher depth, and a high draw depth placing it below everything with a lower draw depth.

`ind` — The index of the particle system to change.

`depth` — The depth at which to set the particle system.

</details>

**Особенности применения**

- Если вы попытаетесь нарисовать что-то на глубине, близкой к максимальной глубине и минимальной глубине, то их не следует набирать из-за неточностей, внесенных в расчеты.

[Карточка темы](../Темы/Drawing.md#p-2be0b8e65218) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_depth.htm)

## part_system_destroy

`part_system_destroy(ind)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно уничтожить определенную систему частиц и удалить ее из памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц, который нужно уничтожить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can destroy a given particle system and remove it from memory.

`ind` — The index of the particle system to destroy.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не уничтожает типы частиц, используемых системой частиц. Типы, созданные с part_type_create, должны быть уничтожены с использованием part_type_destroy.
- Эту функцию следует всегда вызывать, когда система больше не нужна, как в конце комнаты, или в Clean Up случае объекта, иначе вы могли бы получить частицы, появившиеся в более поздних комнатах и не имея возможности удалить их, а также утечку памяти, которая в конечном итоге разрушит вашу игру.

[Карточка темы](../Темы/Drawing.md#p-51a198e3cad8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_destroy.htm)

## part_system_draw_order

`part_system_draw_order(ind, oldtonew)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить порядок, в котором частицы в данной системе частиц отбираются при создании на экране, старом или новом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц должен изменяться. |
| `oldtonew` | `Bool` | Обязательный | Следует ли отбирать старые частицы за более новые (true) или наоборот (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the order in which particles in the given particle system are drawn when created on the screen, either old to new or new to old.

`ind` — The index of the particle system to change.

`oldtonew` — Whether old particles should be drawn behind newer ones (true) or vice versa (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При отборе частиц с использованием режима смеси присадок воздействие этой функции может не всегда быть очевидным.
- По умолчанию система использует старый &gt; новый взгляд (функция установлена на true), где старые частицы нарисованы на более высокой глубине, чем новые, и поэтому выглядят как "выгоняют" их новые частицы, но, установив эту функцию на false, вы можете изменить этот порядок и сделать новые частицы нарисованные выше, и таким образом выглядеть "поглощающие" более старые.
- Это создаст новую систему частиц с индексом ysystem, а затем установит частицы для нарисования более старых частиц.

[Карточка темы](../Темы/Drawing.md#p-23d4f1b664d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_draw_order.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_draw_order.htm)

## part_system_drawit

`part_system_drawit(ind)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует указанную систему частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Указатель системы частиц, который надлежит нарисовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws the given particle system.

`ind` — The index of the particle system to draw.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция учитывает любые изменения, применяемые к элементу слоя. См. элементы системы частиц.
- TIP вызывает эту функцию в любом из Draw событий, чтобы нарисовать систему частиц, когда захотите. Назовите ее в Draw конце, чтобы нарисовать частицы перед другими графиками или в одном из Draw GUI событий, чтобы нарисовать их на слое GUI.
- По умолчанию каждая система частиц, которую вы создаете, автоматически нарисуется на GameMaker.
- Если part_system_automatic_draw выключен, то эта функция показывает частицы, используемые в случае объекта Draw.

[Карточка темы](../Темы/Drawing.md#p-837ede458391) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_drawit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_drawit.htm)

## part_system_exists

`part_system_exists(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли в игре какая-либо индексированная система частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц, который необходимо проверить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if the given particle system indexed exists in the game or not.

`ind` — The index of the particle system to check for.

</details>

**Особенности применения**

- Следует отметить, что если проверяемая переменная является непервоначальной переменной (что в противном случае система частиц будет иметь свой индекс), то это вызовет ошибку.

[Карточка темы](../Темы/Drawing.md#p-16adbc1ba41d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_exists.htm)

## part_system_get_info

`part_system_get_info(partsys)` → `Struct`

**Статус** — Pure=`true`.

Эта функция используется для извлечения информации для данного примера объекта системы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `partsys` | `Id.ParticleSystem` | Обязательный | Система частиц, для которой должна быть получена информация. |

Подсказка имён компилятора — `part_system_get_info(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve information for the given particle system instance.

`partsys` — The particle system for which information should be retrieved.

</details>

[Карточка темы](../Темы/Drawing.md#p-31c0a2088747) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_info.htm)

## part_system_get_layer

`part_system_get_layer(ind)` → `Id.Layer`

**Статус** — Pure=`true`.

Эта функция позволяет получить идентификатор слоя для данной системы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Идентификатор системы частиц для получения идентификационного номера слоя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function retrieves the layer handle for the given particle system.

`ind` — The particle system ID value to get the layer ID of

</details>

**Особенности применения**

- Вы подаете идентификатор системы частиц (в ответ на функцию part_system_create_layer) и функция возвращает идентификатор слоя.

[Карточка темы](../Темы/Drawing.md#p-f924d58c0fd3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_layer.htm)

## part_system_global_space

`part_system_global_space(ind, enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для обеспечения глобальных космических частиц. При включении частицы сохраняют свое положение и направление при движении или вращении системы частиц. Это происходит по умолчанию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц. |
| `enable` | `Bool` | Обязательный | Включить (true) или отключить (false) глобальные космические частицы. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to enable global space particles. When enabled, particles keep their position and direction when the particle system is moved or rotated. This is by default disabled.

`ind` — The index of the particle system.

`enable` — Enable (true) or disable (false) global space particles.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы позволите установить глобальное пространство на системе частиц, в которой уже есть частицы внутри, то вы можете видеть, как эти частицы перепрыгивают в новые положения на экране, когда они переключаются от относительной к системе частиц к отсутствию комнаты.
- Когда глобальные космические частицы отключены (по умолчанию), положение частиц относительно положения системы частиц.
- Удобство глобального пространства позволяет вам перемещать систему частиц без перемещения частиц в ней.
- В приведенном выше примере отдельные частицы создаются в системе частиц в одном и том же положении, а сама система частиц перемещается в место нахождения корабля, каждую раму.

[Карточка темы](../Темы/Drawing.md#p-80213f6ab8e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_global_space.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_global_space.htm)

## part_system_layer

`part_system_layer(ps, layer)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для переключения системы частиц с ее нынешнего слоя на новый.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ps` | `Id.ParticleSystem` | Обязательный | Идентификатор системы частиц |
| `layer` | `Id.Layer,String` | Обязательный | Идентификатор нового слоя |

Подсказка имён компилятора — `part_system_layer(ind,layer)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to switch a particle system from its current layer to a new one.

`ps` — The particle system ID

`layer` — The new layer ID

</details>

**Особенности применения**

- Вы подаете идентификатор системы частиц (в ответ на функцию part_system_create_layer) и затем идентификатор слоя (в ответ на функцию layer_create или название слоя для использования в качестве строки, например "instance_layer", как определено в Room Editor), и система будет перенесена в новый слой.

[Карточка темы](../Темы/Drawing.md#p-1efd00aeffdb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_layer.htm)

## part_system_position

`part_system_position(ind, x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить исходное положение системы частиц относительно положения (0, 0) помещения, что означает, что все дополнительные функции частиц, относящиеся к этой системе, будут теперь отведены по отношению к новому положению.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Индекс системы частиц должен изменяться. |
| `x` | `Real` | Обязательный | Новая координата x системы частиц. |
| `y` | `Real` | Обязательный | Новая y координаты системы частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the base position for the particle system relative to the (0, 0) position of the room, meaning that all further particle functions relating to this system will now be drawn relative to the new position.

`ind` — The index of the particle system to change.

`x` — The new x coordinate of the particle system.

`y` — The new y coordinate of the particle system.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция изменит все в системе частиц, так что если вы имеете эмиссию в положении (100, 100) и затем установите положение системы частиц на (0, 100), то эмиттер будет нарисован на (100, 200). То же самое происходит, если вы переключите систему и создадите эмиссионтор, как если бы вы создали ее на (100, 100) он был нарисован на (100, 200).
- Следует иметь в виду, что установка положения с использованием этой функции касается соответствующего элемента слоя объекта системы частиц, если таковой имеется:

[Карточка темы](../Темы/Drawing.md#p-e2332c080b87) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_position.htm)

## part_system_update

`part_system_update(ind)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет способствовать продвижению данной системы частиц на один шаг в игровое время и может использоваться для моделирования поведения системы частиц при отключении системы автоматического обновления или ее можно использовать для продвижения системы частиц в конкретную точку в одном шаге.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleSystem` | Обязательный | Указатель системы частиц, подлежащий обновлению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will advance the given particle system one step in game time and can be used to simulate the particle system behaviour when automatic updating is off, or it can be used to advance a particle system to a specific point all in one step.

`ind` — The index of the particle system to update.

</details>

**Особенности применения**

- Например, если у вас есть система частиц для снега, и вы хотите, чтобы было видно, что снег падает прямо с того момента, как игрок входит в комнату, тогда вы, возможно, пожелаете продвинуть ваши снежные частицы на несколько секунд в Create случае объекта, так что, когда они впервые нарисованы, по всему экрану имеются частицы (код показывает это ниже).

[Карточка темы](../Темы/Drawing.md#p-9de8fbbcf92e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_update.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_update.htm)

## part_type_alpha1

`part_type_alpha1(ind, alpha1)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для установки типа частиц, имеющего одно альфа-значение (прозрачность) на общую продолжительность жизни каждой отдельной частицы, и она может составлять от 0 (прозрачный) до 1 (ораковый).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `alpha1` | `Real` | Обязательный | Альфа частицы. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set a particle type to have a single alpha value (transparency) for the total duration of the lifetime of each individual particle, and this can be from 0 (transparent) to 1 (opaque).

`ind` — The index of the particle type to change.

`alpha1` — The alpha of the particle.

</details>

[Карточка темы](../Темы/Drawing.md#p-62c256e7b6e0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha1.htm)

## part_type_alpha2

`part_type_alpha2(ind, alpha1, alpha2)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления градиента альфа (прозрачности) для каждой частицы данного типа. Первая альфа - это то, с чего начнутся все частицы, а вторая альфа - это то, на котором частица заканчивается, и плавное изменение градиента будет происходить для альфа в течение срока службы частицы с одного на другой. Это может быть от 0 (прозрачный) до 1 (орак).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `alpha1` | `Real` | Обязательный | Начинаю с альфа частицы. |
| `alpha2` | `Real` | Обязательный | Конец альфа частицы. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set an alpha value (transparency) gradient for each particle created of the given type. The first alpha is that which all particles will start with, and the second alpha is the one on with which the particle will end with, and a smooth gradient change will occur to the alpha over the particle's lifetime from one to the other. This can be from 0 (transparent) to 1 (opaque).

`ind` — The index of the particle type to change.

`alpha1` — The start alpha of the particle.

`alpha2` — The end alpha of the particle.

</details>

[Карточка темы](../Темы/Drawing.md#p-6a543cdd24dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha2.htm)

## part_type_alpha3

`part_type_alpha3(ind, alpha1, alpha2, alpha3)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установления градиента трех альфа (прозрачности) значений для каждой частицы, созданной данным типом. Первая альфа - это то, с которого начнутся все частицы, а вторая альфа - это тот, который будет смешиваться на половину срока его существования, а третья альфа - это тот, с которым частица закончится. Гладкое изменение градиента происходит через альфа в течение всего срока существования частицы от одного к другому.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `alpha1` | `Real` | Обязательный | Запуск альфа частицы. |
| `alpha2` | `Real` | Обязательный | Полу-двух точек альфа частицы. |
| `alpha3` | `Real` | Обязательный | Конец альфа частицы. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a three alpha (transparency) value gradient for each particle created of the given type. The first alpha is that which all particles will start with, and the second alpha is the one that will be blended to half way through its lifetime and the third alpha is the one with which the particle will end with. A smooth gradient change will occur through the alphas over the particle's lifetime from one to the other.

`ind` — The index of the particle type to change.

`alpha1` — The starting alpha of the particle.

`alpha2` — The halfway point alpha of the particle.

`alpha3` — The ending alpha of the particle.

</details>

[Карточка темы](../Темы/Drawing.md#p-061c02543e14) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha3.htm)

## part_type_blend

`part_type_blend(ind, additive)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно нарисовать ваши частицы в режиме смеси присадок (true) или нет (false). Смесь присадок - это специальный режим смеси, который добавляет значения яркости каждой частицы по мере их совпадения, так что светлые цвета постепенно становятся ярче (пока они не становятся белыми), а темные цвета становятся все более и более прозрачными при почти невидимом черном.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `additive` | `Bool` | Обязательный | Следует ли смешивать частицы добавок (true) или обычно (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can make your particles be drawn with an additive blend mode (true) or not (false). Additive blending is a special blend mode that adds the luminosity values of each particle as they overlap, so that light colours will gradually get brighter (until they appear white) as they overlap, and dark colours become more and more transparent with black being almost invisible.

`ind` — The index of the particle type to change.

`additive` — Whether the particles should be blended additively (true) or normally (false).

</details>

[Карточка темы](../Темы/Drawing.md#p-e819794c8335) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_blend.htm)

## part_type_clear

`part_type_clear(ind)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно "перезапустить" частицу, возвращая все значения для каждой функции, относящейся к частице (жизнь, цвет, альфа, направление и т.д.) к их стандартным значениям. Заметьте, что эта функция не удаляет какие-либо частицы, видимые в данный момент в помещении, из экрана, так как вы должны использовать part_particles_clear().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц очищается. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can "reset" a particle, returning all the values for each of the functions relating to the particle (life, colour, alpha, orientation, etc.) to their default values. Note that this function does not remove any particles currently visible in the room from the screen, for that you should be using part_particles_clear().

`ind` — The index of the particle type to clear.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не удаляет частиц, видимых в настоящее время в комнате, поскольку вы должны использовать part_particles_clear.

[Карточка темы](../Темы/Drawing.md#p-0d625655366d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_clear.htm)

## part_type_color1

`part_type_color1(ind, colour1)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция используется для определения типа частиц, который должен быть единым цветом на общую продолжительность срока службы каждой отдельной частицы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Единственный цвет, чтобы сделать тип частиц. |

Подсказка имён компилятора — `part_type_color1(ind,color1)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set a particle type to be a single color for the total duration of the lifetime of each individual particle.

`ind` — The index of the particle type to change.

`colour1` — The single color to make the particle type.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.

[Карточка темы](../Темы/Drawing.md#p-fb8cca6a31aa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour1.htm)

## part_type_color2

`part_type_color2(ind, colour1, colour2)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция может использоваться для установления двух цветовых градиентов для каждой частицы, созданной данным типом. Первый цвет - это то, с которого начнутся все частицы, а второй цвет - это тот, на котором частица заканчивается, и плавное изменение градиента в цвете за период существования частицы с одного цвета на другой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Цвет частицы начинается с. |
| `colour2` | `Constant.Color` | Обязательный | Цвет частицы заканчивается. |

Подсказка имён компилятора — `part_type_color2(ind,color1,color2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a two color gradient for each particle created of the given type. The first color is that which all particles will start with, and the second color is the one on which the particle will end with, and a smooth gradient change will occur to the color over the particle's lifetime from one color to the other.

`ind` — The index of the particle type to change.

`colour1` — The color the particle will start at.

`colour2` — The color the particle will end at.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.
- Первый цвет - это то, с чего начинаются все частицы, а второй цвет - это цвет, на котором заканчивается частица, и плавное изменение градиента в цвете в течение срока службы частицы с одного цвета на другой.

[Карточка темы](../Темы/Drawing.md#p-f190b26a9af7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour2.htm)

## part_type_color3

`part_type_color3(ind, colour1, colour2, colour3)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция может использоваться для определения градиента трех цветов для каждой частицы, созданной данным типом. Первый цвет - это то, с которого начнутся все частицы, а второй цвет - это тот, который будет смешан на половину всего срока его существования, а третий цвет - это тот, с которым частица закончится. Гладкое изменение градиента происходит через цвета в течение срока жизни частицы от одного цвета к другому.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Цвет частицы начинается с. |
| `colour2` | `Constant.Color` | Обязательный | Цвет частицы будет полжизни. |
| `colour3` | `Constant.Color` | Обязательный | Цвет частицы заканчивается. |

Подсказка имён компилятора — `part_type_color3(ind,color1,color2,color3)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a three color gradient for each particle created of the given type. The first color is that which all particles will start with, and the second color is the one that will be blended to half way through its lifetime and the third color is the one with which the particle will end with. A smooth gradient change will occur through the colors over the particle's lifetime from one color to the other.

`ind` — The index of the particle type to change.

`colour1` — The color the particle will start at.

`colour2` — The color the particle will be halfway through its lifespan.

`colour3` — The color the particle will end at.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.
- Первый цвет - это то, с чего начнутся все частицы, а второй - это тот, который будет смешиваться на половину всего срока его существования, а третий цвет - это тот, с которым частица закончится.

[Карточка темы](../Темы/Drawing.md#p-9f93a2e7d170) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour3.htm)

## part_type_color_hsv

`part_type_color_hsv(ind, hmin, hmax, smin, smax, vmin, vmax)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно установить оттенок, насыщение и диапазон значений для всех частиц данного типа. Таким образом, вы можете создать частицы одного и того же оттенка, но разного насыщения, или разных цветов, но одинаковое значение (люминесценность) и т.д. Все значения должны быть от 0 до 255.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `hmin` | `Real` | Обязательный | Минимум, который может быть частью конечной формы. |
| `hmax` | `Real` | Обязательный | Максимальная доля конечной цветовой составляющей может быть. |
| `smin` | `Real` | Обязательный | Минимум, которым может быть компонент насыщения конечной окраски. |
| `smax` | `Real` | Обязательный | Максимальная доля насыщения конечного цвета может быть. |
| `vmin` | `Real` | Обязательный | Минимум, который может быть компонентом конечной цветовой величины. |
| `vmax` | `Real` | Обязательный | Максимальная величина конечной цветовой составляющей может быть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set a hue, saturation and value range for all particles of the given type. In this way you can create particles of the same hue but different saturations, or of different hues but the same value (luminosity), etc. All values must be between 0 and 255.

`ind` — The index of the particle type to change.

`hmin` — The minimum the final color's hue component can be.

`hmax` — The maximum the final color's hue component can be.

`smin` — The minimum the final color's saturation component can be.

`smax` — The maximum the final color's saturation component can be.

`vmin` — The minimum the final color's value component can be.

`vmax` — The maximum the final color's value component can be.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.
- Вы предлагаете минимальное значение и максимальное значение для каждого из трех компонентов, и созданные частицы будут иметь случайный цвет, основанный на данном диапазоне параметров.

[Карточка темы](../Темы/Drawing.md#p-ad0e566050e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_hsv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_hsv.htm)

## part_type_color_mix

`part_type_color_mix(ind, colour1, colour2)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С этой функцией можно установить данный тип частиц как случайную смесь двух цветов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Первый цвет, который получит смесь. |
| `colour2` | `Constant.Color` | Обязательный | Второй цвет, который получит смесь. |

Подсказка имён компилятора — `part_type_color_mix(ind,color1,color2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the given particle type to be a random blend of two colors.

`ind` — The index of the particle type to change.

`colour1` — The first color the blend will take from.

`colour2` — The second color the blend will take from.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.

[Карточка темы](../Темы/Drawing.md#p-0c47d44d6b02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_mix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_mix.htm)

## part_type_color_rgb

`part_type_color_rgb(ind, rmin, rmax, gmin, gmax, bmin, bmax)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно установить смесь красных, зеленых и синих цветов для всех частиц данного типа. Все значения должны быть от 0 до 255.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `rmin` | `Real` | Обязательный | Минимум, который может быть красным компонентом окончательного цвета. |
| `rmax` | `Real` | Обязательный | Максимум красный компонент окончательного цвета может быть. |
| `gmin` | `Real` | Обязательный | Минимум зеленый компонент финального цвета может быть. |
| `gmax` | `Real` | Обязательный | Максимальная зеленая составляющая финального цвета может быть. |
| `bmin` | `Real` | Обязательный | Минимум, что может быть синим компонентом финального цвета. |
| `bmax` | `Real` | Обязательный | Максимум голубого компонента окончательного цвета может быть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the mix of red, green and blue colors for all particles created of the given type. All values must be between 0 and 255.

`ind` — The index of the particle type to change.

`rmin` — The minimum the final color's red component can be.

`rmax` — The maximum the final color's red component can be.

`gmin` — The minimum the final color's green component can be.

`gmax` — The maximum the final color's green component can be.

`bmin` — The minimum the final color's blue component can be.

`bmax` — The maximum the final color's blue component can be.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.
- Вы предлагаете минимальное значение и максимальное значение для каждого из трех компонентов, и созданные частицы будут иметь случайный цвет, основанный на данном диапазоне параметров.

[Карточка темы](../Темы/Drawing.md#p-f8127f9acd31) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_rgb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_rgb.htm)

## part_type_colour1

`part_type_colour1(ind, colour1)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция используется для установления типа частиц в качестве единого цвета на общую продолжительность срока службы каждой отдельной частицы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Единственный цвет, который может быть использован для создания типа частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set a particle type to be a single colour for the total duration of the lifetime of each individual particle.

`ind` — The index of the particle type to change.

`colour1` — The single colour to make the particle type.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.

[Карточка темы](../Темы/Drawing.md#p-fb8cca6a31aa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour1.htm)

## part_type_colour2

`part_type_colour2(ind, colour1, colour2)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция может использоваться для установления двух градиентов цвета для каждой частицы данного типа. Первый цвет - это то, с которого начнутся все частицы, а второй цвет - это тот, на котором будет кончаться частица, и плавное изменение градиента в цвете в течение срока службы частицы с одного цвета на другой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Цвет, с которого начинается частица. |
| `colour2` | `Constant.Color` | Обязательный | Цвет частицы заканчивается. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a two colour gradient for each particle created of the given type. The first colour is that which all particles will start with, and the second colour is the one on which the particle will end with, and a smooth gradient change will occur to the colour over the particle's lifetime from one colour to the other.

`ind` — The index of the particle type to change.

`colour1` — The colour the particle will start at.

`colour2` — The colour the particle will end at.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.

[Карточка темы](../Темы/Drawing.md#p-f190b26a9af7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour2.htm)

## part_type_colour3

`part_type_colour3(ind, colour1, colour2, colour3)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция может использоваться для определения трехцветного градиента для каждой частицы данного типа. Первый цвет - это то, с которого начнутся все частицы, а второй цвет - это тот, который будет смешиваться на полпути в течение всего срока его существования, а третий цвет - это тот, с которым частица заканчивается. Гладкое изменение градиента происходит через цвета в течение всего периода существования частиц с одного цвета на другой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Цвет, с которого начинается частица. |
| `colour2` | `Constant.Color` | Обязательный | Цвет частицы будет полжизни. |
| `colour3` | `Constant.Color` | Обязательный | Цвет частицы заканчивается. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a three colour gradient for each particle created of the given type. The first colour is that which all particles will start with, and the second colour is the one that will be blended to half way through its lifetime and the third colour is the one with which the particle will end with. A smooth gradient change will occur through the colours over the particle's lifetime from one colour to the other.

`ind` — The index of the particle type to change.

`colour1` — The colour the particle will start at.

`colour2` — The colour the particle will be halfway through its lifespan.

`colour3` — The colour the particle will end at.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.

[Карточка темы](../Темы/Drawing.md#p-9f93a2e7d170) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour3.htm)

## part_type_colour_hsv

`part_type_colour_hsv(ind, hmin, hmax, smin, smax, vmin, vmax)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно установить оттенок, насыщение и диапазон значений для всех частиц данного типа. Таким образом, вы можете создать частицы одного и того же оттенка, но разного насыщения, или разных цветов, но одинаковое значение (люминесценность) и т.д. Все значения должны быть от 0 до 255.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `hmin` | `Real` | Обязательный | Минимум, который может быть частью конечной цветности. |
| `hmax` | `Real` | Обязательный | Максимальная доля конечной цветовой составляющей может быть. |
| `smin` | `Real` | Обязательный | Минимальный компонент насыщения конечной окраски может быть. |
| `smax` | `Real` | Обязательный | Максимальная доля насыщения конечной окраски может быть. |
| `vmin` | `Real` | Обязательный | Минимальный компонент конечной окраски может быть. |
| `vmax` | `Real` | Обязательный | Максимальная величина конечной цветовой составляющей может быть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set a hue, saturation and value range for all particles of the given type. In this way you can create particles of the same hue but different saturations, or of different hues but the same value (luminosity), etc. All values must be between 0 and 255.

`ind` — The index of the particle type to change.

`hmin` — The minimum the final colour's hue component can be.

`hmax` — The maximum the final colour's hue component can be.

`smin` — The minimum the final colour's saturation component can be.

`smax` — The maximum the final colour's saturation component can be.

`vmin` — The minimum the final colour's value component can be.

`vmax` — The maximum the final colour's value component can be.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.
- Вы предлагаете минимальное значение и максимальное значение для каждого из трех компонентов, и созданные частицы будут иметь случайный цвет, основанный на данном диапазоне параметров.

[Карточка темы](../Темы/Drawing.md#p-ad0e566050e6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_hsv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_hsv.htm)

## part_type_colour_mix

`part_type_colour_mix(ind, colour1, colour2)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С этой функцией можно установить данный тип частиц как случайную смесь двух цветов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `colour1` | `Constant.Color` | Обязательный | Первый цвет, который получит смесь. |
| `colour2` | `Constant.Color` | Обязательный | Второй цвет, который получит смесь. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the given particle type to be a random blend of two colours.

`ind` — The index of the particle type to change.

`colour1` — The first colour the blend will take from.

`colour2` — The second colour the blend will take from.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.

[Карточка темы](../Темы/Drawing.md#p-0c47d44d6b02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_mix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_mix.htm)

## part_type_colour_rgb

`part_type_colour_rgb(ind, rmin, rmax, gmin, gmax, bmin, bmax)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно установить смесь красных, зеленых и синих цветов для всех частиц данного типа. Все значения должны быть от 0 до 255.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `rmin` | `Real` | Обязательный | Минимум, который может быть красным. |
| `rmax` | `Real` | Обязательный | Максимум красной составляющей окончательного цвета может быть. |
| `gmin` | `Real` | Обязательный | Минимум зеленого компонента окончательного цвета может быть. |
| `gmax` | `Real` | Обязательный | Максимальная зеленая составляющая окончательного цвета может быть. |
| `bmin` | `Real` | Обязательный | Минимум, что может быть синим компонентом окончательного цвета. |
| `bmax` | `Real` | Обязательный | Максимальная голубая часть может быть. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the mix of red, green and blue colours for all particles created of the given type. All values must be between 0 and 255.

`ind` — The index of the particle type to change.

`rmin` — The minimum the final colour's red component can be.

`rmax` — The maximum the final colour's red component can be.

`gmin` — The minimum the final colour's green component can be.

`gmax` — The maximum the final colour's green component can be.

`bmin` — The minimum the final colour's blue component can be.

`bmax` — The maximum the final colour's blue component can be.

</details>

**Особенности применения**

- Существующие частицы данного типа не затрагиваются.
- Вы предлагаете минимальное значение и максимальное значение для каждого из трех компонентов, и созданные частицы будут иметь случайный цвет, основанный на данном диапазоне параметров.

[Карточка темы](../Темы/Drawing.md#p-f8127f9acd31) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_rgb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_rgb.htm)

## part_type_create

`part_type_create()` → `Id.ParticleType`

**Статус** — Pure=`false`.

С этой функцией можно создать новый тип частиц, и обратные значения должны храниться в переменной для использования во всех последующих функциях частиц.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new particle type and the return value should be stored in a variable for use in all subsequent particle functions.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Тип частиц должен быть очищен вручную с использованием part_type_destroy, если он больше не используется, иначе вы рискуете утечкой памяти, которая негативно повлияет на вашу последнюю игру.
- Это создаст новый тип частиц, сохраняя свой индекс в переменной my_part.

[Карточка темы](../Темы/Drawing.md#p-154ed37f682c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_create.htm)

## part_type_death

`part_type_death(ind, death_number, death_type)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для того, чтобы ваша частица разрывалась еще раз в конце срока службы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `death_number` | `Real` | Обязательный | Количество новой частицы, создаваемой при смерти частиц. Если отрицательное значение, оно создаст частую вероятность (например, -3 означает, что оно создается каждые три или около шагов). |
| `death_type` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен быть создан. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to make your particle burst another type of particle at the end of its lifetime.

`ind` — The index of the particle type to change.

`death_number` — The quantity of the new particle to create at the particle death. If a negative value, it will instead create a fraction chance one is created (e.g. -3 would mean that one is created every 3 or so steps).

`death_type` — The index of the particle type to create.

</details>

**Особенности применения**

- ВРЕМЯ: Никогда не используйте тот же тип частиц, что и это вызывает бесконечный цикл и может разрушить игру за секунды! Также будьте очень осторожны, используя его, поскольку он может значительно увеличить количество частиц на экране в то время и вызвать заметное замедление ваших игр.

[Карточка темы](../Темы/Drawing.md#p-598def3d423d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_death.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_death.htm)

## part_type_destroy

`part_type_destroy(ind)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно удалить из игры указанный тип частиц. При использовании этой функции все частицы данного типа исчезают из комнаты и сама частица удаляется в форме памяти, поэтому эта функция должна использоваться только тогда, когда вы больше не нуждаетесь в частице.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен уничтожить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove the specified particle type from the game. When you use this function, all particles of the given type will disappear from the room and the particle itself is removed form memory, so this function should be used only when you no longer need the particle.

`ind` — The index of the particle type to destroy.

</details>

**Особенности применения**

- Когда вы используете эту функцию, все частицы данного типа исчезают из комнаты и сама частица удаляется из памяти, поэтому эта функция должна использоваться только тогда, когда вам больше не нужна частица.

[Карточка темы](../Темы/Drawing.md#p-ae039cd9c892) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_destroy.htm)

## part_type_direction

`part_type_direction(ind, dir_min, dir_max, dir_incr, dir_wiggle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения направления частицы при ее создании, а также может использоваться для увеличения или уменьшения направления частицы в течение всего срока ее существования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `dir_min` | `Real` | Обязательный | Минимальное направление, в котором частица может начинаться. |
| `dir_max` | `Real` | Обязательный | Максимальное направление, в котором частица может начинаться. |
| `dir_incr` | `Real` | Обязательный | Какова должна быть величина направления частиц на одну ступень. |
| `dir_wiggle` | `Real` | Обязательный | Сколько следует добавить или вычесть из направления частицы на ступеньку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to determine the direction of the particle when it is created and can also be used to make the particle increase or decrease its direction over its lifetime.

`ind` — The index of the particle type to change.

`dir_min` — The minimum direction the particle can start at.

`dir_max` — The maximum direction the particle can start at.

`dir_incr` — How much the particle direction should increase or decrease per step.

`dir_wiggle` — How much should randomly be added or subtracted from the particle's direction per step.

</details>

**Особенности применения**

- Параметры *_incr и *_wiggle этого типа частиц влияют на существующие частицы данного типа частиц.
- Вы можете также установить значение приращения, которое будет добавлять (если положительное число) или вычитать (если отрицательное число) количество градусов в направлении в течение всего срока его существования.
- Наконец, вы можете установить фактор "волшебства".

[Карточка темы](../Темы/Drawing.md#p-66e6cb11962d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_direction.htm)

## part_type_exists

`part_type_exists(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли индексированный тип частиц в игре. Обратите внимание, что если проверяемая переменная не является изначальной переменной (что в противном случае данный тип частиц будет иметь свой индекс), это вызовет ошибку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен проверяться. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if the given particle type indexed exists in the game or not. Note that if the variable being checked is an uninitialised variable (that a particle type would otherwise have its index assigned to) this will throw an error.

`ind` — The index of the particle type to check for.

</details>

[Карточка темы](../Темы/Drawing.md#p-4fb349907e36) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_exists.htm)

## part_type_gravity

`part_type_gravity(ind, grav_amount, grav_direction)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет гравитация, которая влияет на каждую частицу данного типа, создаваемого.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `grav_amount` | `Real` | Обязательный | Сила гравитации. |
| `grav_direction` | `Real` | Обязательный | Направление гравитации. |

Подсказка имён компилятора — `part_type_gravity(ind,grav_amount,grav_dir)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the gravity that is to affect each particle of the given type that is created.

`ind` — The index of the particle type to change.

`grav_amount` — Strength of the gravity.

`grav_direction` — The direction of the gravity.

</details>

**Особенности применения**

- Значение силы тяжести добавляется к скорости частиц на каждом шаге и обычно является небольшим значением, как 0,5, в то время как направление - это направление "пуля" и соответствует стандартному GameMaker направлению 0° направо, 90° вверх, 180° налево и 270° вниз.

[Карточка темы](../Темы/Drawing.md#p-e5bac7caa136) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_gravity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_gravity.htm)

## part_type_life

`part_type_life(ind, life_min, life_max)` → `Undefined`

**Статус** — Pure=`false`.

Это функция, которая регулирует продолжительность каждого отдельного частицы указанного типа на экране. Вы обеспечиваете минимальное и максимальное значение (в фазе), и каждая продолжительность жизни частиц будет случайным числом шагов в пределах указанного диапазона. Чтобы все частицы с одинаковым сроком службы, установить два значения одинаковых.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `life_min` | `Real` | Обязательный | Минимальная продолжительность жизни частиц. |
| `life_max` | `Real` | Обязательный | Максимальная продолжительность жизни частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This is the function that governs how long each individual particle of the indicated type remains on the screen. You provide a minimum and a maximum value (in steps)and each particle lifespan will be a random number of steps from within the specified range. To have all particles with the same lifetime, set the two values to be the same.

`ind` — The index of the particle type to change.

`life_min` — The minimum lifespan of the particles.

`life_max` — The maximum lifespan of the particles.

</details>

[Карточка темы](../Темы/Drawing.md#p-db50bd4a9f02) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_life.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_life.htm)

## part_type_orientation

`part_type_orientation(ind, ang_min, ang_max, ang_incr, ang_wiggle, ang_relative)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения ориентации изображения частиц при его создании и может также использоваться для увеличения или уменьшения ориентации частиц в течение их срока службы. Минимальные и максимальные значения ориентации по умолчанию при 0, но эти значения могут быть изменены для произвольной проекции ориентации в соответствии со стандартными GameMaker направлениями 0 градусов направо, 90 градусов вверх, 180 градусов налево и 270 градусов вниз. Если вы установите их с одинаковым значением, то все частицы будут созданы с одинаковой ориентацией.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `ang_min` | `Real` | Обязательный | Минимальный стартовый угол частиц. |
| `ang_max` | `Real` | Обязательный | Максимальный стартовый угол частиц. |
| `ang_incr` | `Real` | Обязательный | Увеличение (или уменьшение при отрицательном указании) угла в градусах на ступень. |
| `ang_wiggle` | `Real` | Обязательный | Количество угловых перегибов по часовой стрелке/в встречной стрелке на ступень. |
| `ang_relative` | `Bool` | Обязательный | Установить ли угол относительно направления движения частицы (true) или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to determine the orientation of the particle sprite when it is created and can also be used to make the particle orientation increase or decrease over its lifetime. The minimum and maximum orientation values default at 0 but these values can be changed to randomise the orientation following the standard GameMaker directions of 0 degrees being right, 90 degrees being up, 180 degrees being left and 270 degrees being down. If you set them to the same value the particles will all be created with the same orientation.

`ind` — The index of the particle type to change.

`ang_min` — The minimum starting angle of the particles.

`ang_max` — The maximum starting angle of the particles.

`ang_incr` — The increase (or decrease if set negative) of the angle in degrees per step.

`ang_wiggle` — The amount the angle wiggles clockwise/counterclockwise per step.

`ang_relative` — Whether to set its angle relative to the direction of the particle's motion (true) or not (false).

</details>

**Особенности применения**

- Параметры *_incr и *_wiggle этого типа частиц влияют на существующие частицы данного типа частиц.
- Вы можете также установить значение приращения, которое будет добавлять (если положительное число) или вычитать (если отрицательное число) количество градусов к ориентации в течение всего срока ее существования.
- Вы можете установить также коэффициент "взрыва", как и другие функции частиц.

[Карточка темы](../Темы/Drawing.md#p-c5fbac385c1a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_orientation.htm)

## part_type_scale

`part_type_scale(ind, xscale, yscale)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает горизонтальную и вертикальную шкалу частиц до любых других изменений размера. Эта функция работает над соотношением размера спрайта, так что значение 1 (по умолчанию значение) равно 1:1, что означает, что 0,5 будет вдвое и 2 раза.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование базовой частицы. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование базовой частицы. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the horizontal and vertical scale of the particle before any other size changes are made. This function works on the ratio of the sprite size, so a value of 1 (the default value) is a 1:1 ratio, meaning that 0.5 would be half and 2 double.

`ind` — The index of the particle type to change.

`xscale` — The horizontal scaling of the base particle.

`yscale` — The vertical scaling of the base particle.

</details>

[Карточка темы](../Темы/Drawing.md#p-ab5db77bd716) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_scale.htm)

## part_type_shape

`part_type_shape(ind, shape)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить форму спрайта изображения для типа частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Указатель типа частиц, который должен быть установлен. |
| `shape` | `Constant.ParticleShape` | Обязательный | Форма выбора. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the sprite shape to use for the particle type.

`ind` — The index of the particle type to set.

`shape` — The shape to choose.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Используйте part_type_sprite для использования обычного изображения вместо встроенной формы.
- ПРИМЕЧАНИЕ Эта функция может использоваться для изменения формы существующих частиц того или иного типа.
- Для формы частиц типа допускается наличие следующих постоянных значений:

[Карточка темы](../Темы/Drawing.md#p-77a4ab0fdb5e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_shape.htm)

## part_type_size

`part_type_size(ind, size_min, size_max, size_incr, size_wiggle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения размера частицы при ее создании, а также может использоваться для увеличения или уменьшения размера частиц в течение всего срока их существования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `size_min` | `Real` | Обязательный | Минимальный размер частицы может начинаться с. |
| `size_max` | `Real` | Обязательный | Максимальный размер частицы может начинаться с. |
| `size_incr` | `Real` | Обязательный | Какова должна быть величина увеличения или уменьшения частицы на ступеньку. |
| `size_wiggle` | `Real` | Обязательный | Сколько следует добавить или вычесть из размера частиц на шаг. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to determine the size of the particle when it is created and can also be used to make the particle increase or decrease in size over its lifetime.

`ind` — The index of the particle type to change.

`size_min` — The minimum size the particle can start at.

`size_max` — The maximum size the particle can start at.

`size_incr` — How much the particle should increase or decrease per step.

`size_wiggle` — How much should randomly be added or subtracted from the particles size per step.

</details>

**Особенности применения**

- Параметры *_incr и *_wiggle этого типа частиц влияют на существующие частицы данного типа частиц.
- Для изменения размера на оси x и y вы можете использовать вместо этого part_type_size_x и part_type_size_y.
- Вы также можете установить значение приращения, которое позволит увеличить изображение частиц (если положительное число) или уменьшить (если отрицательное число) на протяжении всего срока службы частицы, при этом указанное количество добавляется к размеру частиц каждой ступенькой.
- Наконец, вы можете установить фактор "волшебства".

[Карточка темы](../Темы/Drawing.md#p-cf30bb1f4134) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size.htm)

## part_type_size_x

`part_type_size_x(ind, size_min, size_max, size_incr, size_wiggle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для настройки размера частиц примерно так же, как part_type_size(), за исключением только оси x. Вы можете использовать функцию part_type_size_y(), чтобы настроить размер на оси y также отдельно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `size_min` | `Real` | Обязательный | Минимальный размер частицы может начинаться с оси х. |
| `size_max` | `Real` | Обязательный | Максимальный размер частицы может начинаться с оси х. |
| `size_incr` | `Real` | Обязательный | Какова должна быть доля частиц, увеличивающаяся или уменьшающаяся по оси x на ступеньку. |
| `size_wiggle` | `Real` | Обязательный | Сколько следует произвольно добавлять или вычитать из размера частиц на оси x на ступень. |

Подсказка имён компилятора — `part_type_size_x(ind,size_min_x,size_max_x,size_incr_x,size_wiggle_y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to configure particle size similarly to part_type_size(), except only for the x axis. You can use function part_type_size_y() to configure the size on the y axis separately as well.

`ind` — The index of the particle type to change.

`size_min` — The minimum size the particle can start at on the x axis.

`size_max` — The maximum size the particle can start at on the x axis.

`size_incr` — How much the particle should increase or decrease on the x axis per step.

`size_wiggle` — How much should randomly be added or subtracted from the particles size on the x axis per step.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если размер должен быть одинаковым на обеих осях, вместо этого использовать part_type_size.
- В Step году три частицы этого нового типа образуются в системе частиц ps в положении мыши с использованием part_particles_create.

[Карточка темы](../Темы/Drawing.md#p-fd4a08c03e72) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_x.htm)

## part_type_size_y

`part_type_size_y(ind, size_min, size_max, size_incr, size_wiggle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для настройки размера частиц примерно так же, как part_type_size(), за исключением оси y. Вы можете использовать функцию part_type_size_x() для настраивания размера также отдельно на оси х.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `size_min` | `Real` | Обязательный | Минимальный размер частицы может начинаться с оси y. |
| `size_max` | `Real` | Обязательный | Максимальный размер частицы может начинаться с оси y. |
| `size_incr` | `Real` | Обязательный | Какова должна быть доля частицы, увеличивающаяся или уменьшающаяся по оси y на одну ступень. |
| `size_wiggle` | `Real` | Обязательный | Сколько следует произвольно добавлять или вычитать из размера частиц на оси y на одну ступень. |

Подсказка имён компилятора — `part_type_size_y(ind,size_min_y,size_max_y,size_incr_y,size_wiggle_y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to configure particle size similarly to part_type_size(), except only for the y axis. You can use function part_type_size_x() to configure the size on the x axis separately as well.

`ind` — The index of the particle type to change.

`size_min` — The minimum size the particle can start at on the y axis.

`size_max` — The maximum size the particle can start at on the y axis.

`size_incr` — How much the particle should increase or decrease on the y axis per step.

`size_wiggle` — How much should randomly be added or subtracted from the particles size on the y axis per step.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если размер должен быть одинаковым на обеих осях, вместо этого использовать part_type_size.
- В Step году три частицы этого нового типа образуются в системе частиц ps в положении мыши с использованием part_particles_create.

[Карточка темы](../Темы/Drawing.md#p-2b499b3c1613) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_y.htm)

## part_type_speed

`part_type_speed(ind, speed_min, speed_max, speed_incr, speed_wiggle)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для определения скорости движения частицы при ее создании, а также может использоваться для увеличения или снижения скорости частиц в течение всего срока их существования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `speed_min` | `Real` | Обязательный | Минимальная скорость, с которой частица может начинаться. |
| `speed_max` | `Real` | Обязательный | Максимальная скорость, с которой может начинаться частица. |
| `speed_incr` | `Real` | Обязательный | Сколько следует увеличить или уменьшить скорость частиц на шаг. |
| `speed_wiggle` | `Real` | Обязательный | Сколько следует добавить или вычесть из скорости частицы на ступеньку. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to set the movement speed of the particle when it is created and can also be used to make the particle increase or decrease its speed over its lifetime.

`ind` — The index of the particle type to change.

`speed_min` — The minimum speed the particle can start at.

`speed_max` — The maximum speed the particle can start at.

`speed_incr` — How much the particle speed should increase or decrease per step.

`speed_wiggle` — How much should randomly be added or subtracted from the particle's speed per step.

</details>

**Особенности применения**

- Параметры *_incr и *_wiggle этого типа частиц влияют на существующие частицы данного типа частиц.
- Вы также можете установить значение приращения, которое будет обеспечивать ускорение (если положительное число) или замедление (если отрицательное число) в течение всего срока службы частиц, причем указанное количество прибавляется к скорости частиц каждый шаг.
- Наконец, вы можете установить фактор "волшебства".

[Карточка темы](../Темы/Drawing.md#p-5bb0a3735b7e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_speed.htm)

## part_type_sprite

`part_type_sprite(ind, sprite, animate, stretch, random)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки типа частиц для использования запатентованного спрайта из игровых активов. Вы можете выбрать случайную анимацию таким образом, что если спрайт не анимационен, то для создания спрайтного изображения будет выбран другой образ, или, если частица анимируется, она начнет анимацию в произвольной точке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для установки типа частиц. |
| `animate` | `Bool` | Обязательный | Следовать ли обычно анимации спрайта (true) или нет (false). |
| `stretch` | `Bool` | Обязательный | Растянуть ли анимацию спрайта, чтобы соответствовать продолжительности жизни частиц (настоящему) или нет (ложно). |
| `random` | `Bool` | Обязательный | Выбор случайного подвида (правда) или нет (ложно). |

Подсказка имён компилятора — `part_type_sprite(ind,sprite,animat,stretch,random)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a particle type to use a custom sprite from the game assets. You can choose a random sub-image so that if the sprite is not animated, a different image will be chosen at random to create the sprite, or if the particle is animated it will start the animation at a random point.

`ind` — The index of the particle type to change.

`sprite` — The index of the sprite to set the particle type to.

`animate` — Whether to follow the sprite's animation normally (true) or not (false).

`stretch` — Whether to stretch the sprite's animation to match the particle lifespan (true) or not (false).

`random` — Whether to choose a random sub-image (true) or not (false).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Используйте part_type_shape для использования одной из встроенных форм частиц.
- ПРИМЕЧАНИЕ Эта функция может использоваться для изменения изображения существующих частиц какого-либо типа.

[Карточка темы](../Темы/Drawing.md#p-0b014b583c31) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_sprite.htm)

## part_type_step

`part_type_step(ind, step_number, step_type)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для того, чтобы сделать ваш тип частиц потоком по одному типу до конца срока его существования. Отрицательное значение для числа шагов будет излучать частицу с вероятностью в "значении". Например, значение -3 будет иметь вероятность выделения частиц по каждому шагу.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `step_number` | `Real` | Обязательный | Количество новой частицы, создаваемой на шаг. |
| `step_type` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен быть создан. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to make your particle type stream another type each step until the end of its lifetime. A negative value for the step number will emit a particle with a one in "value" chance. For example, a value of -3 will have a 1:3 chance of emitting a particle each step.

`ind` — The index of the particle type to change.

`step_number` — The quantity of the new particle to create per step.

`step_type` — The index of the particle type to create.

</details>

**Особенности применения**

- ВРЕМЯ: Никогда не используйте тот же тип частиц, что и это вызывает бесконечный цикл и может разрушить игру за секунды! Также будьте очень осторожны, используя его, поскольку он может значительно увеличить количество частиц на экране в то время и вызвать заметное замедление ваших игр.

[Карточка темы](../Темы/Drawing.md#p-a94aea5b1e30) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_step.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_step.htm)

## part_type_subimage

`part_type_subimage(ind, subimg)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки типа частиц, с тем чтобы использовать выбранную анимацию (рамку) спрайтного изображения. Если спрайтное изображение частиц анимационно, то эта анимация будет использоваться в качестве стартовой основы анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.ParticleType` | Обязательный | Индекс типа частиц, который должен изменяться. |
| `subimg` | `Real` | Обязательный | Рама анимации (рамка) спрайтного изображения, которую нужно использовать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a particle type to use a custom sub-image (frame) of a sprite. If the particle's sprite is animated, then this sub-image will be used as the starting frame of the animation.

`ind` — The index of the particle type to change.

`subimg` — The sub-image (frame) of the sprite to use.

</details>

[Карточка темы](../Темы/Drawing.md#p-d57aacfddaf9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_subimage.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_subimage.htm)

## particle_add

`particle_add(info)` → `Asset.GMParticleSystem`

**Статус** — Pure=`false`.

С помощью функции можно создать новую систему частиц на основе информации struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `info` | `Struct` | Обязательный | Инфо struct для создания нового актива системы частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a new particle system assset from an info struct.

`info` — The info struct to create a new particle system asset from.

</details>

**Особенности применения**

- Вы можете либо вручную определить информацию struct со свойствами, которые вы хотите установить, либо получить ее из существующего актива или объекта, используя particle_get_info или part_system_get_info, внести изменения в нее и передать полученный struct с желаемыми изменениями этой функции.
- Активы, созданные с помощью этой функции, могут быть удалены из памяти с использованием particle_delete.
- Ниже приводится информация о системе данных, которую вы переходите на функцию:

[Карточка темы](../Темы/Drawing.md#p-0d7fa212f8ef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_add.htm)

## particle_delete

`particle_delete(ind)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить элемент системы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMParticleSystem` | Обязательный | Удалять значение системы частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete a particle system asset.

`ind` — The particle system asset to delete.

</details>

**Особенности применения**

- Данная функция может исключить как активы системы частиц, созданные в режиме эксплуатации с использованием particle_add, так и активы, созданные в рамках МОД.

[Карточка темы](../Темы/Drawing.md#p-522662f1f85e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_delete.htm)

## particle_exists

`particle_exists(ind)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, существует ли актив системы частиц с указанным индексом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMParticleSystem` | Обязательный | Индекс актива системы частиц для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see if a particle system asset with the given index exists or not.

`ind` — The index of the particle system asset to check for.

</details>

[Карточка темы](../Темы/Drawing.md#p-0be975e63739) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_exists.htm)

## particle_get_info

`particle_get_info(partsys)` → `Struct`

**Статус** — Pure=`true`.

Эта функция используется для извлечения информации о данном активе или объекте системы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `partsys` | `Asset.GMParticleSystem,Id.ParticleSystem` | Обязательный | Система частиц, для которой должна быть получена информация. |

Подсказка имён компилятора — `particle_get_info(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve information for the given particle system asset or instance.

`partsys` — The particle system for which information should be retrieved.

</details>

**Особенности применения**

- Возвращенный struct — это система информации о частицах, в которой содержится рентген эмиттеров информации о частицах.
- В упрощенном виде содержание struct, возвращенное этой функцией, выглядит примерно следующим образом:
- Следует отметить, что ключ излучателя может удерживать значение 0, если система частиц не имеет излучателей.

[Карточка темы](../Темы/Drawing.md#p-9a11832b0085) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_get_info.htm)

## surface_copy

`surface_copy(destination, x, y, source)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция берет изображение с одной поверхности и копирует его на другую в указанном местном положении внутри этой поверхности (где верхний левый угол поверхности назначения находится в положении 0). Если поверхность назначения уже имеет информацию, то она будет переписана копией, и функция никоим образом не изменит исходную поверхность.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.Surface` | Обязательный | Идентификатор поверхности, чтобы скопировать другую поверхность. |
| `x` | `Real` | Обязательный | Место, куда можно скопировать. |
| `y` | `Real` | Обязательный | Место, куда можно скопировать. |
| `source` | `Id.Surface` | Обязательный | Идентификационный номер поверхности, подлежащей копированию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes the image from one surface and copies it onto another one at the specified local position within that surface (where the (0, 0) position is the top left corner of the destination surface). If the destination surface already has information this will be overwritten by the copy, and the function does not change the source surface in any way.

`destination` — The ID of the surface to copy the other surface to.

`x` — The x position to copy to.

`y` — The y position to copy to.

`source` — The ID of surface to be copied.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.

[Карточка темы](../Темы/Drawing.md#p-7e72c9dc2c3f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy.htm)

## surface_copy_part

`surface_copy_part(destination, x, y, source, xs, ys, ws, hs)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция берет изображение с одной поверхности и копирует часть ее на другую в указанном местном положении в пределах этой поверхности (где верхним левым углом поверхности назначения является положение (0, 0). Вы можете указать место х и y для копирования, а также ширину и высоту участка. Обратите внимание, что это координаты, основанные на размерах поверхности, а не на положении, в котором поверхность зарисовывается в комнате. Если поверхность назначения уже имеет информацию, то она будет переписана копировальной копией и эта функция никоим образом не изменит исходную поверхность.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `destination` | `Id.Surface` | Обязательный | Идентификатор поверхности, чтобы скопировать другую поверхность. |
| `x` | `Real` | Обязательный | Место, куда можно скопировать. |
| `y` | `Real` | Обязательный | Место, куда можно скопировать. |
| `source` | `Id.Surface` | Обязательный | Идентификатор поверхности, которую необходимо копировать. |
| `xs` | `Real` | Обязательный | Местоположение x на исходной поверхности, чтобы скопировать. |
| `ys` | `Real` | Обязательный | У положение на исходной поверхности, чтобы скопировать. |
| `ws` | `Real` | Обязательный | Ширина поверхности источника, которую можно скопировать. |
| `hs` | `Real` | Обязательный | Высота участка в исходной поверхности, которую можно копировать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes the image from one surface and copies part of it onto another one at the specified local position within that surface (where the (0, 0) position is the top left corner of the destination surface). You can specify a local x and y position to copy from as well as the width and height of the section. Please note that these are coordinates based on the surface size and not on the position at which the surface is being drawn in the room. If the destination surface already has information this will be overwritten by the copy, and the function does not change the source surface in any way.

`destination` — The ID of the surface to copy the other surface to.

`x` — The x position to copy to.

`y` — The y position to copy to.

`source` — The ID of the surface to be copied.

`xs` — The x position in the source surface to copy from.

`ys` — The y position in the source surface to copy from.

`ws` — The width of the area in the source surface to copy from.

`hs` — The height of the area in the source surface to copy from.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.

[Карточка темы](../Темы/Drawing.md#p-6d1dda3015df) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy_part.htm)

## surface_create

`surface_create(w, h, [format])` → `Id.Surface`

**Статус** — Pure=`false`.

Создаёт поверхность заданных размеров и возвращает её идентификатор. Используйте её как цель рисования или как источник изображения. Пользовательская поверхность может быть потеряна при смене графического контекста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `w` | `Real` | Обязательный | Ширина поверхности, которую предстоит создать. |
| `h` | `Real` | Обязательный | Высота поверхности, которую предстоит создать. |
| `format` | `Constant.SurfaceFormatType` | Необязательный | Формат поверхности, которую предстоит создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new surface and returns it.

`w` — The width of the surface to be created.

`h` — The height of the surface to be created.

`format` — The format of the surface to be created.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Все поверхности настоятельно рекомендуется создавать с мощностью 2, например 16, 128, 512 или 1024 пикселей по размеру. Это не обязательно на некоторых платформах (например, Windows и MacOS), но оно, безусловно, повысит совместимость с этими целями, в то время как для HTML5 и устройств это очень важно, чтобы вы помните это или вы можете столкнуться с проблемами позже.
- Когда поверхность впервые создается, она может содержать "шум", так как в основном это просто область памяти, которая откладывается для этой цели (и эта память все еще может содержать информацию), так что вы можете захотите очистить поверхность перед использованием функции draw_clear_alpha.
- Если допускается автоматическое создание буфера глубины (по умолчанию), то для покрытия также создаются буферы глубины и буфера стенки.

[Карточка темы](../Темы/Drawing.md#p-f5d2120c3ce8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create.htm)

## surface_create_ext

`surface_create_ext(name, w, h)` → `Id.Surface`

**Статус** — Pure=`false`.

Эта функция позволяет прикрепить поверхность к холсту, который уже существует на вашей веб-странице, что означает, что вы можете эффективно разделить части вашей игры для нарисования в различных местах страницы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название холста, который связывает поверхность. |
| `w` | `Real` | Обязательный | Ширина поверхности, которую предстоит создать. |
| `h` | `Real` | Обязательный | Высота поверхности, которую предстоит создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function allows you to attach a surface to a canvas element that already exists in your web page, meaning that you can effectively split up portions of your game to be drawn at various different places within the page.

`name` — The name of the canvas element to link the surface to.

`w` — The width of the surface to be created.

`h` — The height of the surface to be created.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция может использоваться только в модуле HTML5.
- Для этого вы должны правильно определить элемент холста в странице *.html вашей игры с использованием правильных размеров и названий, которые соответствуют поверхностям, которые вы хотите создать.
- Пример многополосной структуры. Формат страницы может быть сложным, особенно если вы хотите, чтобы все элементы были правильно выстроены, но как только будет выполнена трудная задача создания макета, вы можете добавить этот файл html в качестве файла по умолчанию для игры с использованием HTML5 Tab of the Game Operations.
- Пример многолистного холста. И наконец, вы используете эту функцию для создания поверхностей, при этом название является таким же, как и название, используемое для холстовых элементов, и размер, соответствующий размеру этого холста.

[Карточка темы](../Темы/Drawing.md#p-79859c634dc2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create_ext.htm)

## surface_depth_disable

`surface_depth_disable(disable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция отключает автоматические системы создания буфера глубин для всех поверхностей, созданных после того, как они были отключены. Обычно все поверхности имеют буферы глубины, поэтому если вы нарисуете 3D объекты к ним, то они сортируются правильно по глубине, чтобы поддерживать функциональное равенство между выведением на поверхности и выключением на задний буфер. Обратите внимание, что для 2D игр они обычно не требуются.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `disable` | `Bool` | Обязательный | В случае установки на true глубинный буфер отключается для созданных поверхностей. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function disables the automatic depth buffer generation for all surfaces that are created after it has been disabled. Normally all surfaces have depth buffers so if you draw 3D objects to them then it'll sort them properly by depth in order to maintain functional parity between rendering to surfaces and rendering to the back buffer. Note that for 2D games they aren't generally required.

`disable` — If set to true the depth buffer will be disabled for created surfaces.

</details>

**Особенности применения**

- РАБОТАЮЩИЕ на глубине буфера фактически удваивают количество памяти, требуемое для поверхностей. Это может быть чрезмерным и ненужным накладным, особенно если ваша игра очень интенсивна.
- ПРИМЕЧАНИЕ Для надлежащей защиты глубины в 3D при рисовании на поверхность, не только если вы имеете буфер глубины, вы должны также иметь возможность z-письменное и z-тестирование. Смотрите функции gpu_set_zwriteenable и gpu_set_ztestenable больше информации.
- ПРИМЕЧАНИЕ, если ваша игра 100% 2D или вы знаете, что вам не нужен буфер глубины поверхности, то тогда будет просто позвонить этой функции один раз в начале игры, чтобы отключить буфер.
- Отключение этого отключит маски с клипированием в последовательности, поскольку эта функция использует буферный механизм.
- По умолчанию допускается наличие буфера глубины и стенки, т.е. буфера глубины и стенки автоматически создается для поверхностей.
- Для использования этой функции вы называете ее до создания поверхности, и затем вы можете снова ее использовать (если потребуется).
- В приведенном выше образе мы рисуем прямоугольник и треугольник с помощью буфера вершин в 3D.

[Карточка темы](../Темы/Drawing.md#p-cefae5a64cd1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_depth_disable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_depth_disable.htm)

## surface_exists

`surface_exists(surface_id)` → `Bool`

**Статус** — Pure=`true`.

Проверяет, доступна ли поверхность по переданному идентификатору. Проверка нужна в том числе после создания поверхности, поскольку потеря графического контекста может уничтожить её содержимое.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности для проверки. |

Подсказка имён компилятора — `surface_exists(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if a surface exists.

`surface_id` — The ID of the surface to check.

</details>

**Особенности применения**

- Эта функция имеет важное значение при работе с поверхностями в силу их летучести.

[Карточка темы](../Темы/Drawing.md#p-ad5c16a2938d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_exists.htm)

## surface_format_is_supported

`surface_format_is_supported([format])` → `Bool`

**Статус** — Pure=`true`.

Эта функция используется для проверки того, поддерживается ли указанный формат поверхности на нынешней платформе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `format` | `Constant.SurfaceFormatType` | Необязательный | Формат поверхности, подлежащий испытанию. |

Подсказка имён компилятора — `surface_format_is_supported(format)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to test whether the specified surface format is supported on the current platform.

`format` — The surface format to be tested.

</details>

**Особенности применения**

- Это проверяет, поддерживается ли формат surface_rgba32float на нынешней платформе, и в этом случае он создает поверхность с этим форматом.

[Карточка темы](../Темы/Drawing.md#p-98bbf7764945) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_format_is_supported.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_format_is_supported.htm)

## surface_free

`surface_free(surface_id)` → `Undefined`

**Статус** — Pure=`false`.

Освобождает память пользовательской поверхности. Сохранённый идентификатор после этого нельзя использовать как действующую цель рисования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности должен быть освобожден. |

Подсказка имён компилятора — `surface_free(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

When you are working with surfaces, you should always use this function whenever you are finished using them.

`surface_id` — The ID of the surface to be freed.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.

[Карточка темы](../Темы/Drawing.md#p-f3346bbc9615) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_free.htm)

## surface_get_depth_disable

`surface_get_depth_disable()` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет возможность автоматического создания буфера глубины для поверхностей.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks to see if the automatic depth buffer generation for surfaces is enabled.

</details>

**Особенности применения**

- Обычно все поверхности имеют буферы глубины, поэтому если вы нарисуете 3D объекты к ним, то они будут сортироваться правильно по глубине.

[Карточка темы](../Темы/Drawing.md#p-d4cfbc28c3db) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_depth_disable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_depth_disable.htm)

## surface_get_format

`surface_get_format(surface_id)` → `Constant.SurfaceFormatType`

**Статус** — Pure=`true`.

Эта функция возвращает формат данной поверхности. Все форматы перечислены в нашем руководстве.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности для получения формата |

Подсказка имён компилятора — `surface_get_format(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the format of the given surface. All formats are listed in our manual.

`surface_id` — The ID of the surface to get the format of

</details>

**Особенности применения**

- Это получает формат поверхности и проверяет, если он surface_rgba8unorm, что означает, что каждый пиксель имеет 4 канала (RGBA), а каждый канал имеет 8 бит (1 байт).
- Если формат совпадает, он создает буфер и пишет поверхность в этот буфер.

[Карточка темы](../Темы/Drawing.md#p-b21aa9e6fb4e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_format.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_format.htm)

## surface_get_height

`surface_get_height(surface_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция просто возвращает высоту в пикселях данной поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, чтобы получить высоту. |

Подсказка имён компилятора — `surface_get_height(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function simply returns the height, in pixels, of the given surface.

`surface_id` — The ID of the surface to get the height of.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Следует отметить, что если вы назовете это для проверки application_surface сразу же после изменения его размера с использованием surface_resize, то оно не вернет новое значение, поскольку изменение требует этапа или двух для полной обработки.

[Карточка темы](../Темы/Drawing.md#p-970f34af53a0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_height.htm)

## surface_get_target

`surface_get_target()` → `Id.Surface`

**Статус** — Pure=`true`.

Эта функция получает поверхность, которая в настоящее время установлена как цель рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the surface that's currently set as the drawing target.

</details>

**Особенности применения**

- Эта функция позволит вернуть идентификатор поверхности в качестве реального (количество), а не поверхностного идентификатора, что будет способствовать эффективности.
- Функция возвращает одну из следующих функций:

[Карточка темы](../Темы/Drawing.md#p-1b7354665bbf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target.htm)

## surface_get_target_depth

`surface_get_target_depth()` → `Id.Surface`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения идентификационного обозначения поверхности, глубина которой определяется как нынешняя.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the ID of the surface whose depth buffer is set as the current one.

</details>

**Особенности применения**

- Эта функция позволит вернуть идентификатор поверхности в качестве реального (количество), а не поверхностного идентификатора, что будет способствовать эффективности.

[Карточка темы](../Темы/Drawing.md#p-816a25741890) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_depth.htm)

## surface_get_target_ext

`surface_get_target_ext(index)` → `Id.Surface`

**Статус** — Pure=`true`.

Эта функция позволит получить идентификационный номер поверхности, присвоенный одному из четырех мишеней, которые могут быть установлены на поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Контрольный индекс (от 0 до 3). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will retrieve the surface ID assigned to one of the 4 render targets available to surfaces.

`index` — The render target index to check (from 0 to 3).

</details>

**Особенности применения**

- Эта функция позволит вернуть идентификатор поверхности в качестве реального (количество), а не поверхностного идентификатора, что будет способствовать эффективности.
- Вы даете индекс передатчика для проверки, и функция возвращается -1, если не назначена поверхность, или целое значение &gt;=0, представляющее установленную поверхность (как возвращено функциями surface_create / surface_create_ext).

[Карточка темы](../Темы/Drawing.md#p-3306023c40dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_ext.htm)

## surface_get_texture

`surface_get_texture(surface_id)` → `Pointer.Texture`

**Статус** — Pure=`true`.

Эта функция возвращает текстуру страницы текстуры поверхности. Это значение может быть использовано в других функциях рисования, в частности в общем 3D и некоторых из 2D-примитивных функций.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, чтобы получить текстуру. |

Подсказка имён компилятора — `surface_get_texture(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the texture for the surface's texture page. This value can then be used in other draw functions, particularly in general 3D and some of the 2D primitive functions.

`surface_id` — The ID of the surface to get the texture of.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Эта функция возвращает ID текстуры, используемой на поверхности, а не указывает на нее, как это имеет место в случае sprite_get_texture.

[Карточка темы](../Темы/Drawing.md#p-b69f6f89ec2b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture.htm)

## surface_get_texture_depth

`surface_get_texture_depth(surface_id)` → `Pointer.Texture`

**Статус** — Pure=`true`.

Эта функция возвращает глубину текстуры данной поверхности или -1, если глубина текстуры отсутствует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности для получения глубины буферной текстуры. |

Подсказка имён компилятора — `surface_get_texture_depth(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the depth texture of the given surface or -1 if no depth texture exists.

`surface_id` — The ID of the surface to get the depth buffer texture of.

</details>

**Особенности применения**

- Затем текстура может быть передана в texture_set_stage для использования в программах GPU.
- Значение глубины хранится на красном канале и может быть доступно в программе GPU следующим образом:
- Когда вы пишете в буфер глубины с спектральным проекцией, значения глубины, хранящиеся в текстуре, не будут линейными, и вам нужно преобразовать значения в линейные в программном режиме GPU, используя следующую функцию программы GPU:

[Карточка темы](../Темы/Drawing.md#p-a838d65803e7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture_depth.htm)

## surface_get_width

`surface_get_width(surface_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает ширину индексированной поверхности в пикселях.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, чтобы получить ширину. |

Подсказка имён компилятора — `surface_get_width(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the width, in pixels, of the indexed surface.

`surface_id` — The ID of the surface to get the width of.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Следует отметить, что если вы назовете это для проверки application_surface сразу же после изменения его размера с использованием surface_resize, то оно не вернет новое значение, поскольку изменение требует этапа или двух для полной обработки.

[Карточка темы](../Темы/Drawing.md#p-dd6403274400) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_width.htm)

## surface_getpixel

`surface_getpixel(surface_id, x, y)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения цвета конкретного пикселя с поверхности с использованием местных координат поверхности, где (0, 0) является верхним левым углом.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности. |
| `x` | `Real` | Обязательный | Положение x на поверхности, с которой можно получить пиксель. |
| `y` | `Real` | Обязательный | Положение y на поверхности, с которой можно получить пиксель. |

Подсказка имён компилятора — `surface_getpixel(id,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the colour of a specific pixel from a surface, using the local coordinates of the surface where (0, 0) is the top-left corner.

`surface_id` — The ID of the surface.

`x` — The x position on the surface from which to get the pixel.

`y` — The y position on the surface from which to get the pixel.

</details>

**Особенности применения**

- При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.
- Тип данных, возвращенных этой функцией, будет зависеть от формата данной поверхности:
- Это возвращает цвет пикселя в координаты (56, 78) поверхности, хранящейся в переменном серфе.

[Карточка темы](../Темы/Drawing.md#p-d35b40abcf01) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel.htm)

## surface_getpixel_ext

`surface_getpixel_ext(surface_id, x, y)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить полное значение ABGR 32 бита любой пикселя (ранее созданной) поверхности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, которую нужно использовать. |
| `x` | `Real` | Обязательный | Координаты x пикселя для проверки |
| `y` | `Real` | Обязательный | Координаты y пикселя для проверки |

Подсказка имён компилятора — `surface_getpixel_ext(id,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the full ABGR 32bit value of any pixel of a (previously created) surface.

`surface_id` — The ID of the surface to use.

`x` — The x coordinate of the pixel to check

`y` — The y coordinate of the pixel to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция будет иметь огромный удар по эффективности, и поэтому ее следует использовать только в случае крайней необходимости.
- Если поверхность использует плавучий формат точки, вместо него будет возвращен массив, аналогичный surface_getpixel().

[Карточка темы](../Темы/Drawing.md#p-094af3db59dd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel_ext.htm)

## surface_has_depth

`surface_has_depth(surface_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, имеет ли эта поверхность буфер глубины (и по отношению к нему буфер строения, поскольку для создания буферов стерженей также необходимо создать буферы глубины).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности для проверки. |

Подсказка имён компилятора — `surface_has_depth(id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether the given surface has a depth buffer (and by relation, a stencil buffer, as depth buffer creation needs to be enabled for stencil buffers to also be created).

`surface_id` — The ID of the surface to check.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы можете использовать surface_depth_disable для обеспечения/отключения независимо от того, созданы ли поверхности с буфером глубины или нет.

[Карточка темы](../Темы/Drawing.md#p-23a48b5e4052) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_has_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_has_depth.htm)

## surface_reset_target

`surface_reset_target()` → `Undefined`

**Статус** — Pure=`false`.

Завершает рисование в текущую назначенную поверхность и восстанавливает предыдущую цель.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function resets all further drawing from the current surface back to the previous draw target.

</details>

**Особенности применения**

- Если вы не установили передаточную цель с функцией surface_set_target, вызов этой функции приведет к смертельной ошибке.
- Предыдущей целью может быть другая поверхность (поверхность приложения, видимая поверхность, индивидуальная поверхность) или буфер дисплея в зависимости от того, где был сделан вызов к соответствующему surface_set_target.
- Обратите внимание, что для того, чтобы начать рисовать на поверхности, вы должны сначала назвать функцию surface_set_target, а затем вот эту после того, как вы закончили, для каждой поверхностной цели, которую вы установили, или же ничего не будет нарисовано на экране, так как все дальнейшие рисунки (даже в других случаях) будут сделаны на поверхности.

[Карточка темы](../Темы/Drawing.md#p-4b14a3ff3763) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_reset_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_reset_target.htm)

## surface_resize

`surface_resize(surface_id, w, h)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет переопределять поверхность до указанных размеров (в пикселях).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, который должен измениться. |
| `w` | `Real` | Обязательный | Ширина новой поверхности. |
| `h` | `Real` | Обязательный | Высота новой поверхности. |

Подсказка имён компилятора — `surface_resize(id,width,height)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will resize a surface to the given dimensions (in pixels).

`surface_id` — The ID of the surface to change.

`w` — The width of the new surface.

`h` — The height of the new surface.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы реанимируете поверхность приложения, то эти изменения не будут зарегистрированы до начала следующего рисунка, что означает, что вызов surface_get_width или surface_get_height функций в том же случае или на одном этапе возвращает предыдущие значения.
- surface_id — это поверхность, которую вы создали ранее, или application_surface, и функция будет переизмерять эту поверхность.

[Карточка темы](../Темы/Drawing.md#p-10dfe8e33383) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_resize.htm)

## surface_save

`surface_save(surface_id, fname)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция сохранит поверхность к диску с использованием имени данного файла или буфера. Поверхность должна быть сохранена как файл формата *.png.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, который будет установлен в качестве цели рисования. |
| `fname` | `String|Id.Buffer` | Обязательный | Название сохраненного файла изображения или буфера для записи данных PNG. |

Подсказка имён компилятора — `surface_save(id,fname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will save a surface to disc using the given filename, or to a buffer. The surface must be saved as a *.png format file.

`surface_id` — The ID of the surface to set as the drawing target.

`fname` — The name of the saved image file, or a buffer to write the PNG data to.

</details>

**Особенности применения**

- Эта функция будет работать только с поверхностями, использующими формат surface_rgba8unorm (по умолчанию).

[Карточка темы](../Темы/Drawing.md#p-bad9d33d49d2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save.htm)

## surface_save_part

`surface_save_part(surface_id, fname, x, y, width, height)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция сохранит часть поверхности к диску с использованием имени данного файла или буфера. Поверхность должна быть сохранена в виде файла формата *.png, и положение (x, y) должно указываться как локальные координаты поверхности с учетом того, что верхний левый угол поверхности всегда (0, 0).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, который будет установлен в качестве цели рисования. |
| `fname` | `String|Id.Buffer` | Обязательный | Название сохраненного файла изображения или буфера для записи данных PNG. |
| `x` | `Real` | Обязательный | Исходное положение x внутри поверхности. |
| `y` | `Real` | Обязательный | Начальное положение y внутри поверхности. |
| `width` | `Real` | Обязательный | Ширина части, чтобы сохранить. |
| `height` | `Real` | Обязательный | Высота части, чтобы спасти. |

Подсказка имён компилятора — `surface_save_part(id,fname,x,y,w,h)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will save a part of a surface to disc using the given filename, or to a buffer. The surface must be saved as a *.png format file, and the (x, y) position must be given as local coordinates to the surface, bearing in mind that the top-left corner of the surface is always (0, 0).

`surface_id` — The ID of the surface to set as the drawing target.

`fname` — The name of the saved image file, or a buffer to write the PNG data to.

`x` — The starting x position within the surface.

`y` — The starting y position within the surface.

`width` — The width of the part to save.

`height` — The height of the part to save.

</details>

**Особенности применения**

- Эта функция будет работать только с поверхностями, использующими формат surface_rgba8unorm (по умолчанию).
- Поверхность должна быть сохранена в виде файла формата *.png, и положение (x, y) должно указываться в качестве местных координат поверхности с учетом того, что верхний левый угол поверхности всегда (0, 0).

[Карточка темы](../Темы/Drawing.md#p-8b3a517b2040) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save_part.htm)

## surface_set_target

`surface_set_target(surface_id, [depth_id])` → `Bool`

**Статус** — Pure=`false`.

Направляет последующие команды рисования в указанную поверхность. Обычная последовательность использования — проверить поверхность, назначить её целью, выполнить рисование и вызвать surface_reset_target().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, который будет установлен в качестве цели рисования. |
| `depth_id` | `Id.Surface` | Необязательный | Идентификация поверхности, глубина которой будет использоваться в качестве буфера глубины. |

Подсказка имён компилятора — `surface_set_target(id)`, `surface_set_target(id,[depth_id])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets all further drawing to the target surface rather than the screen. In this way you can tell GameMaker to only draw specific things to the specified surface.

`surface_id` — The ID of the surface to set as the drawing target.

`depth_id` — The ID of the surface whose depth buffer to use as the current depth buffer.

</details>

**Особенности применения**

- Если вы не установили передаточную цель с функцией surface_set_target, вызов этой функции приведет к смертельной ошибке.
- По умолчанию используется буфер глубины поверхности объекта (если он имеет один).
- Вместо этого, вы должны перезапустить цель для каждой из поверхностей, которые вы установили, как вы должны использовать вводные и замыкающиеся скобки { } для кодовых блоков.

[Карточка темы](../Темы/Drawing.md#p-4bf5bb44835e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target.htm)

## surface_set_target_ext

`surface_set_target_ext(index, surface_id)` → `Bool`

**Статус** — Pure=`false`.

Эта функция предназначена для использования в программе GPU функции и устанавливает MRT (0 - 3) для местных программ GPU (DX9, DX11, OpenGL).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Использование индекса целевого показателя (от 0 до 3). |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности, которую нужно использовать. |

Подсказка имён компилятора — `surface_set_target_ext(index,id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is for use with the Shader Functions and sets the MRT (0 - 3) for native level shaders (DX9, DX11, OpenGL).

`index` — The render target index to use (from 0 to 3).

`surface_id` — The ID of the surface to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ MRT не поддерживается на HTML5.
- Если вы используете эту функцию для передачи индекса 0, функция устанавливает камеру по умолчанию как активную камеру.

[Карточка темы](../Темы/Drawing.md#p-703dd8842acc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target_ext.htm)

## texture_debug_messages

`texture_debug_messages(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для обеспечения возможности передачи или отключения сообщений об отладке текста.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить или отключить отладочные сообщения текстры |

Подсказка имён компилятора — `texture_debug_messages(debug_level)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to enable or disable texture debug messages.

`enable` — Enable or disable the texture debug messages

</details>

**Особенности применения**

- При включении (включено до true) дополнительная информация об использовании страницы текстуры будет направляться в окно вывода.

[Карточка темы](../Темы/Drawing.md#p-a162725e5f28) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_debug_messages.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_debug_messages.htm)

## texture_flush

`texture_flush(tex_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для "слива" страницы текстуры или группы страниц текстуры, т.е.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex_id` | `Any` | Обязательный | Идентификатор текстуры (целый) или идентификатор группы текстуры |

Подсказка имён компилятора — `texture_flush(tex_id_or_groupname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to "flush" a texture page or a group of texture pages, i.e.: remove them from VRAM when no longer required.

`tex_id` — The texture page ID (an integer) or a texture group ID

</details>

**Особенности применения**

- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.
- Вы подаете уникальный идентификатор страницы текстуры (как найден в массиве от texturegroup_get_textures) для стирания одной страницы, или вы можете указать название группы текстуры (определенное в редакторе группы Текстур), чтобы смыть все страницы текстуры в группе.

[Карточка темы](../Темы/Drawing.md#p-816006c6b02a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_flush.htm)

## texture_get_height

`texture_get_height(tex)` → `Real`

**Статус** — Pure=`true`.

Возвращает высоту текстуры с указанным идентификатором, который всегда является значением в диапазоне 0-1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `Pointer.Texture,Real` | Обязательный | Настройка на текстурную страницу |

Подсказка имён компилятора — `texture_get_height(texid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the height of the texture with the given id, which is always a value within the range 0 - 1.

`tex` — The texture page asset pointer to use

</details>

[Карточка темы](../Темы/Drawing.md#p-4cd1a1afcf2f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_height.htm)

## texture_get_texel_height

`texture_get_texel_height(tex)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает высоту одного текселя с страницы текстуры используемого актива изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `Pointer.Texture,Real` | Обязательный | Настройка на текстурную страницу |

Подсказка имён компилятора — `texture_get_texel_height(texture_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the height of a single texel from the texture page of the image asset used.

`tex` — The texture page asset pointer to use

</details>

**Особенности применения**

- Тексель, или элемент текстуры, является основной единицей пространства текстуры, используемого в компьютерной графике.

[Карточка темы](../Темы/Drawing.md#p-312ecc6dd36e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_height.htm)

## texture_get_texel_width

`texture_get_texel_width(tex)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает ширину одного текселя с страницы текстуры используемого актива изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `Pointer.Texture,Real` | Обязательный | Настройка на текстурную страницу |

Подсказка имён компилятора — `texture_get_texel_width(texture_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the width of a single texel from the texture page of the image asset used.

`tex` — The texture page asset pointer to use

</details>

**Особенности применения**

- Тексель, или элемент текстуры, является основной единицей пространства текстуры, используемого в компьютерной графике.

[Карточка темы](../Темы/Drawing.md#p-2e385df03dfb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_width.htm)

## texture_get_uvs

`texture_get_uvs(texid)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает 1D массив с 4 элементами, представляющими координаты УФ-изображение на странице текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `texid` | `Pointer.Texture,Real` | Обязательный | Иллюстрация, которая может получить текстуру от |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a 1D array with 4 elements representing the UV coordinates for the image on the texture page.

`texid` — The image asset to get the texture from

</details>

**Особенности применения**

- Затем это значение может быть использовано в других производных функциях, особенно в общем 3D и некоторых из 2D примитивных функций, а также в функции программы GPU.

[Карточка темы](../Темы/Drawing.md#p-dc246d237c61) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_uvs.htm)

## texture_get_width

`texture_get_width(tex)` → `Real`

**Статус** — Pure=`true`.

Возвращает ширину текстуры с указанным идентификатором, который всегда является значением в диапазоне 0-1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `Pointer.Texture,Real` | Обязательный | Настройка на текстурную страницу |

Подсказка имён компилятора — `texture_get_width(texid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns the width of the texture with the given id, which is always a value within the range 0 - 1.

`tex` — The texture page asset pointer to use

</details>

[Карточка темы](../Темы/Drawing.md#p-9e5eb64e6f82) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_width.htm)

## texture_global_scale

`texture_global_scale(pow2integer)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет контролировать масштабирование текстовых страниц в загрузке из файла WAD, который является частью вашей последней игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `pow2integer` | `Real` | Обязательный | Коэффициент шкалы для использования (1, без шкалы, 2, наполовину шкалы, 4 квартальной шкалы и т.д.) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function allows you to control the scaling of the texture pages on load from the WAD file that is part of your final game executable.

`pow2integer` — The scale factor to use (1, no scale, 2, half scale, 4, quarter scale, etc.)

</details>

**Особенности применения**

- Значение входа должно быть мощностью двух значений и работать таким образом, чтобы:
- Таким образом, вы можете лучше контролировать использование текстовой памяти на платформах с низкими проблемами памяти.
- Эта функция работает только для текстуров PNG.

[Карточка темы](../Темы/Drawing.md#p-e648fc5cf2a6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_global_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_global_scale.htm)

## texture_is_ready

`texture_is_ready(tex_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, не была ли разобрана и готова ли к использованию конкретная страница текстуры или же группа страниц текстры была распакована и готова к использованию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex_id` | `Any` | Обязательный | Идентификатор текстуры (целый) или идентификатор группы текстуры |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if a specific texture page has been unpacked and is ready for use, or if a group of texture pages have been unpacked and are ready for use.

`tex_id` — The texture page ID (an integer) or a texture group ID

</details>

**Особенности применения**

- Вы подаете уникальный идентификатор текстовой страницы (как найден в массиве от texturegroup_get_textures) или ID группы текстуры (как определено в редакторе текстурной группы), и функция возвращает true, если они были распакованы, или false иначе.

[Карточка темы](../Темы/Drawing.md#p-1ab1e3462e46) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_is_ready.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_is_ready.htm)

## texture_prefetch

`texture_prefetch(tex_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для "подготовки" страницы текстуры или группы страниц текстуры, т.е.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex_id` | `Any` | Обязательный | Идентификатор текстуры (целый) или идентификатор группы текстуры |

Подсказка имён компилятора — `texture_prefetch(tex_id_or_groupname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to "prefetch" a texture page or a group of texture pages, i.e.: load them into VRAM when required.

`tex_id` — The texture page ID (an integer) or a texture group ID

</details>

**Особенности применения**

- Существует хит по производительности, когда текстура загружается в текстурную память на большинстве устройств, поэтому рекомендуется звонить Note_Sprite_Prefetch_To_Avoid_Performance_Hit на любой требуемой графике в начале уровня, чтобы избежать любых лотков.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.
- Вы предлагаете уникальный идентификатор страницы текстуры (как он найден в массиве от texturegroup_get_textures) для предварительного оформления одной страницы, или вы можете указать название группы текстуры (как определено в редакторе группы Текстур) для предварительного оформления всех страниц текстуры в группе.

[Карточка темы](../Темы/Drawing.md#p-39a9a4cc3f76) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_prefetch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_prefetch.htm)

## texture_set_stage

`texture_set_stage(stage, tex)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция установит на данном этапе "разборку" текстуры, которая будет использоваться.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `stage` | `Id.Sampler` | Обязательный | Текстура "отрезок", которую нужно использовать. |
| `tex` | `Pointer.Texture,Real` | Обязательный | Текстура, которую нужно использовать. |

Подсказка имён компилятора — `texture_set_stage(sampled_id, texture_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the given stage "slot" a texture to be used.

`stage` — The texture "slot" to use.

`tex` — The texture to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция ничего не будет делать вне контекста программы GPU! Смотрите программы GPU для дополнительной информации.
- Количество доступных «лотов» на стадии будет зависеть от платформы, которую вы соберете, при этом максимум 8 будет доступно для Windows, Mac и Linux, но на нижних ступенях устройства Android (например) это число может быть меньше 2.

[Карточка темы](../Темы/Drawing.md#p-69581c3a0247) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_set_stage.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_set_stage.htm)

## texturegroup_add

`texturegroup_add(groupname, filename_or_buffer_or_array, struct_or_json)` → `Undefined`

**Статус** — Pure=`false`.

Добавить новую текстовую группу с именем "групповое имя", которая содержит либо один файл изображения, либо набор файлов изображения (файлы изображения являются любым из форматов, которые `sprite_add' могут быть приняты). Активы будут созданы на основе описания в struct (или json строки) в последнем параметре. Бафферы могут использоваться вместо файловых имён, любой буфер не должен удаляться до тех пор, пока текстургруппа не будет удалена, пользователь ответит за их удаление после этого.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы текстуры для добавления |
| `filename_or_buffer_or_array` | `String|Array` | Обязательный | Имя файла или буферная ссылка на файл изображения для использования или набор названий файлов или буферных ссылок для изображений |
| `struct_or_json` | `String|Struct` | Обязательный | описание того, каким образом активы (приватные изображения) должны создаваться из файлов изображения |

Подсказка имён компилятора — `texturegroup_add(groupname,filename_or_buffer_or_array_of_filenames_or_buffers,struct_of_asset_descriptions)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Add a new texturegroup with name `groupname` that contains either single image file or an array of image files (the image files are any of the formats that `sprite_add` can accept). Assets will be created based on the description in the struct (or json string) in the last parameter. Buffers can be used in place of filenames, any buffer used should NOT be deleted until the texturegroup is deleted, the user is responsibile for deleting them after that.

`groupname` — The name of the texture group to add

`filename_or_buffer_or_array` — filename or buffer reference for the image file to use or an array of filenames or buffer references for the images

`struct_or_json` — description of how assets (sprites) are to be created from the image files

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не поддерживается на HTML5.
- ВАЖНЕЙШИЙ СТРУКТУРА будет разгружена после создания и может быть загружена texturegroup_load или при первом нарисовании рисунка.
- ПРЯМЫЕ БЮФЕРЫ, используемые группой текстуры, не могут быть удалены, пока существует группа текстуры. Вам нужно удалить буферы вручную, и сначала удалить группу текстуры.
- Опция "Просмотр" в опции Графических игр для вашей цели откроет папку с просмотром текстовых страниц для вашей цели. Эта папка будет также содержать файл asset_layout_info.json с информацией JSON, который может быть передан в эту функцию как строки.
- Первый аргумент - это название группы Текстур, которая будет создана.
- Для второго аргумента вы можете пройти либо имя файла, буфер или массив, содержащий множество из них (этот массив может содержать смесь обоих).
- ), а также формат RAW, который может использоваться с поверхности.

[Карточка темы](../Темы/Drawing.md#p-48e66e516ae6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_add.htm)

## texturegroup_delete

`texturegroup_delete(groupname)` → `Bool`

**Статус** — Pure=`false`.

Удаляет текстурную группу с именем "группа", а удаляется только текстовые группы, созданные с texturegroup_add.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы текстуры для добавления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Deletes a texturegroup with name `groupname`, only texturegroups created with texturegroup_add can be deleted.

`groupname` — The name of the texture group to add

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не поддерживается на HTML5.
- Функция возвращает true, если текстурная группа была успешно удалена, в противном случае она возвращает false.
- После создания группы текстуры в Create событии (см. полный пример кода на странице texturegroup_add) эта функция используется для удаления одной и той же группы текстур в событии Разрушения.

[Карточка темы](../Темы/Drawing.md#p-7a5097eb38fb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_delete.htm)

## texturegroup_exists

`texturegroup_exists(groupname)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно увидеть, существует ли группа текстуры с указанным именем.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы текстуры для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can see whether a texture group with the specified name exists.

`groupname` — The name of the texture group to check

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвратит false для групп текстуры, определенных менеджером текстурных групп, которые содержат графики, которые не упоминаются в вашей игре. См. автоматически удалять неиспользованные активы при составлении в Game Operations.

[Карточка темы](../Темы/Drawing.md#p-4dc697a1edc8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_exists.htm)

## texturegroup_get_fonts

`texturegroup_get_fonts(tex)` → `Array[Asset.GMFont]`

**Статус** — Pure=`true`.

С помощью функции можно получить шрифтовый индекс каждого шрифта, присвоенного страницам текстур в данной группе текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `String` | Обязательный | Название группы текстуры для проверки |

Подсказка имён компилятора — `texturegroup_get_fonts(groupname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the font index of each of the fonts assigned to texture pages within the given texture group.

`tex` — The name of the texture group to check

</details>

**Особенности применения**

- Вы поставляете ID-струну текстуры (определяемую в редакторе группы Текстур), и функция возвращает массив 1D, где каждая запись содержит индекс шрифта для шрифта.

[Карточка темы](../Темы/Drawing.md#p-3f8dfb547b46) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_fonts.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_fonts.htm)

## texturegroup_get_names

`texturegroup_get_names()` → `Array[String]`

**Статус** — Pure=`true`.

С помощью функции можно получить имена всех текстовых групп, содержащихся в игре.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the names of all the texturegroups contained in the game.

</details>

**Особенности применения**

- Примечание Группа текстуры, в которую добавлена запасная текстура GameMaker, не может быть включена, так как они фильтруются составителем активов.

[Карточка темы](../Темы/Drawing.md#p-d7ce6aece379) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_names.htm)

## texturegroup_get_sprites

`texturegroup_get_sprites(tex)` → `Array[Asset.GMSprite]`

**Статус** — Pure=`true`.

С помощью функции можно получить индекс спрайта изображения каждого из спрайтных изображений, отнесенных к страницам текстуры в данной группе текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `String` | Обязательный | Название группы текстуры для проверки |

Подсказка имён компилятора — `texturegroup_get_sprites(groupname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the sprite index of each of the sprites assigned to texture pages within the given texture group.

`tex` — The name of the texture group to check

</details>

**Особенности применения**

- Вы поставляете ID-струну текстурной группы (определяемую в редакторе текстурной группы), и функция возвращает 1D массив, где каждая запись содержит индекс спрайта изображения для sprite.

[Карточка темы](../Темы/Drawing.md#p-beda41f39668) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_sprites.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_sprites.htm)

## texturegroup_get_status

`texturegroup_get_status(groupname)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить состояние нагрузки конкретной группы текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы текстуры для проверки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the load status of the specified texture group.

`groupname` — The name of the texture group to check

</details>

**Особенности применения**

- Информацию о его использовании см. в: Dynamic Textures
- Это получает статус группы текстуры "tg_UI", и если она разгружена, она загружает ее.

[Карточка темы](../Темы/Drawing.md#p-97b1b725687d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_status.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_status.htm)

## texturegroup_get_textures

`texturegroup_get_textures(tex_id)` → `Array[Id.Texture]`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения текстовых ID отдельных страниц, составляющих группу текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex_id` | `String` | Обязательный | Название группы текстуры для проверки |

Подсказка имён компилятора — `texturegroup_get_textures(groupname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the texture page IDs of the individual pages that make up a texture group.

`tex_id` — The name of the texture group to check

</details>

**Особенности применения**

- Вы поставляете ID группы текстуры (как определено в редакторе группы Текстур), и функция возвращает 1D массив, где каждая запись в массиве является ID одной текстуры.

[Карточка темы](../Темы/Drawing.md#p-12ea79c56353) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_textures.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_textures.htm)

## texturegroup_get_tilesets

`texturegroup_get_tilesets(tex)` → `Array[Asset.GMTileSet]`

**Статус** — Pure=`true`.

С помощью функции можно получить индекс плитки каждого из плиток, отведенных для текстовых страниц в данной группе текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tex` | `String` | Обязательный | Название группы текстуры для проверки |

Подсказка имён компилятора — `texturegroup_get_tilesets(groupname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the tileset index of each of the tilesets assigned to texture pages within the given texture group.

`tex` — The name of the texture group to check

</details>

**Особенности применения**

- Вы поставляете ID-струну текстурной группы (определяемую в редакторе текстурной группы), и функция возвращает 1D массив, где каждая запись содержит индекс плитки для объекта.

[Карточка темы](../Темы/Drawing.md#p-38a8c3175c2d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_tilesets.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_tilesets.htm)

## texturegroup_load

`texturegroup_load(groupname, [prefetch])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно загрузить все страницы для конкретной группы текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы текстуры для загрузки |
| `prefetch` | `Bool` | Необязательный | Следует ли загружать каждую текстуру в группу в память GPU (по умолчанию до true) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can load all the pages for the specified texture group.

`groupname` — The name of the texture group to load

`prefetch` — Whether each texture in the group should be loaded into GPU memory (defaults to true)

</details>

**Особенности применения**

- По умолчанию, он также разогревает и выводит группу в VRAM.
- Если текстурная группа была успешно загружена, функция возвращает 0, а в противном случае она возвращается -1.
- Информацию о его использовании см. в: Dynamic Textures

[Карточка темы](../Темы/Drawing.md#p-4af11e93217b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_load.htm)

## texturegroup_set_mode

`texturegroup_set_mode(explicit, [debug], [default_sprite])` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно настроить порядок обработки группы текстур, а также установить параметры отладки

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `explicit` | `Bool` | Обязательный | Если false, то указывается, что страницы текстуры загружаются автоматически, если из неразгруженной группы текстуры выдаётся изображение спрайта. |
| `debug` | `Bool` | Необязательный | Если true, то можно увидеть отладку. |
| `default_sprite` | `Asset.GMSprite` | Необязательный | Указывает изображение по умолчанию, которое используется для рисования, когда группа текстуры не была загружена |

Подсказка имён компилятора — `texturegroup_set_mode(explicit,debug,default_sprite)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can configure how texture group loading is handled as well as set debug options

`explicit` — If false, indicates that texture pages are automatically loaded if a sprite is rendered from an unloaded texture group

`debug` — If true, enables a debug view

`default_sprite` — Specifies default sprite which is used for drawing when a texture group hasn't been loaded

</details>

**Особенности применения**

- Это позволит использовать эксплицитный режим, отключить отладку и установить spr_fallback в качестве запасного изображения для разгруженных текстуров.

[Карточка темы](../Темы/Drawing.md#p-52aff7a3be19) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_set_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_set_mode.htm)

## texturegroup_unload

`texturegroup_unload(groupname)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно разгрузить все страницы в заданной группе текстуры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `groupname` | `String` | Обязательный | Название группы текстуры для разгрузки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can unload all pages in the specified texture group.

`groupname` — The name of the texture group to unload

</details>

**Особенности применения**

- Невозможно разгрузить по умолчанию (нединамическую) группу текстуры.
- Информацию о его использовании см. в: Dynamic Textures
- Это разгрузит динамическую текстурную группу с именем "tg_UI".

[Карточка темы](../Темы/Drawing.md#p-92576e3564ee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_unload.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_unload.htm)

## vertex_argb

`vertex_argb(buffer, argb)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция установит значения ARGB для вершины, которая в настоящее время определяется для примитивного обычая.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `argb` | `Real` | Обязательный | Значение ARGB на задачу. |

Подсказка имён компилятора — `vertex_argb(vbuff,argb)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the ARGB values for the vertex currently being defined for the custom primitive.

`buffer` — The buffer to write the information to.

`argb` — The ARGB value to set.

</details>

**Особенности применения**

- Вы поставляете буфер вершин, чтобы записать данные, а также красные, зеленые, синие и альфа-значения, которые вы хотите использовать в качестве единого 32-битного неподписываемого целого - альфа-образец в самых высоких 8 битах, затем красный образец, зеленый образец и, наконец, синий образец в самых низких 8 битах.

[Карточка темы](../Темы/Drawing.md#p-5bca79fb7c7f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_argb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_argb.htm)

## vertex_begin

`vertex_begin(buffer, format)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция начинает определение примитивного обычая.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухты, которые должны быть написаны. |
| `format` | `Id.VertexFormat` | Обязательный | Вертексный формат. |

Подсказка имён компилятора — `vertex_begin(vbuff,format)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function starts the definition of a custom primitive.

`buffer` — The buffer to be written to.

`format` — The vertex format to use.

</details>

**Особенности применения**

- Вы назначаете буфер вершин для записи примитивного формата, а верхний формат для использования (ранее определено с использованием функций формата вершины).

[Карточка темы](../Темы/Drawing.md#p-0880093db1c8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_begin.htm)

## vertex_buffer_exists

`vertex_buffer_exists(buffer)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, существует ли данный буфер в памяти или нет. Если он существует, функция возвращается true, а в противном случае он возвращает false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Индекс буфера для проверки. |

Подсказка имён компилятора — `vertex_buffer_exists(vbuff)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check whether the given buffer exists in memory or not. If it does, the function will return true, otherwise it will return false.

`buffer` — The index of the buffer to check.

</details>

[Карточка темы](../Темы/Drawing.md#p-63cf3a7070ae) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_buffer_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_buffer_exists.htm)

## vertex_color

`vertex_color(buffer, color, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Если ваш определённый формат вершины берет цветовое значение, вы можете использовать эту функцию, чтобы добавить эти данные к вершине, определяемой для текущего примитивного. Функция нуждается в буфере для хранения данных и будет принимать либо цветовую константу, либо гексическое значение (используя стандартный формат GameMaker BGR, например: $0000 для синего), а также альфа-значение от 0 (прозрачное) до 1 (полностью непрозрачное).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `color` | `Constant.Color` | Обязательный | Цвет для этой вершины (может быть постоянным или же гексовым значением). |
| `alpha` | `Real` | Обязательный | Значение альфа для вершины (от 0 до 1). |

Подсказка имён компилятора — `vertex_color(vbuff,color,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

If your defined vertex format takes a color value you can use this function to add that data to the vertex being defined for the current primitive. The function needs a buffer to store the data in and will take either a color constant, or a hex value (using the standard GameMaker format of BGR, e.g.: $FF0000 for blue) as well as an alpha value from 0 (transparent) to 1 (fully opaque).

`buffer` — The buffer to write the information to.

`color` — The color for this vertex (can be a constant or a hex value).

`alpha` — The alpha value for the vertex (from 0 to 1).

</details>

**Особенности применения**

- Функция нуждается в буфере для хранения данных и будет принимать либо цветовую константу, либо гексическое значение (используя стандартный формат GameMaker BGR, например: $0000 для синего), а также альфа-значение от 0 (прозрачное) до 1 (полностью непрозрачное).

[Карточка темы](../Темы/Drawing.md#p-cd3832b10c09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_colour.htm)

## vertex_colour

`vertex_colour(buffer, colour, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Если ваш определенный формат вершины берет цветовое значение, вы можете использовать эту функцию, чтобы добавить эти данные к вершине, которая определяется для текущего примитивного.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `colour` | `Constant.Color` | Обязательный | Цвет для этой вершины (может быть постоянным или же гексовым значением). |
| `alpha` | `Real` | Обязательный | Значение альфа для вершины (от 0 до 1). |

Подсказка имён компилятора — `vertex_colour(vbuff,colour,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

If your defined vertex format takes a colour value you can use this function to add that data to the vertex being defined for the current primitive.

`buffer` — The buffer to write the information to.

`colour` — The colour for this vertex (can be a constant or a hex value).

`alpha` — The alpha value for the vertex (from 0 to 1).

</details>

**Особенности применения**

- Функция нуждается в буфере для хранения данных и будет принимать либо цветовую константу, либо гексическое значение (используя стандартный формат GameMaker BGR, например: $0000 для синего), а также альфа-значение от 0 (прозрачное) до 1 (полностью непрозрачное).

[Карточка темы](../Темы/Drawing.md#p-cd3832b10c09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_colour.htm)

## vertex_create_buffer

`vertex_create_buffer()` → `Id.VertexBuffer`

**Статус** — Pure=`false`.

Эта функция создает новый буфер вершин. Это специальный буфер роста, созданный в GameMaker году, который предварительно формируется для использования при создании примитивов (например, для использования с программами GPU).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new vertex buffer. This is a special grow buffer created by GameMaker which is pre-formatted for use when building primitives (for use with shaders, for example).

</details>

**Особенности применения**

- Функция возвращает идентификатор буферу, который затем следует использовать во всех дальнейших звонках к нему.
- При использовании буфера вершин, созданного с этой функцией, вы просто позвоните vertex_begin, чтобы начать присваивать ему данные вершины, чтобы начать определять ваш заказ примитив, который затем будет храниться в буфере, готовом для передачи программе GPU.

[Карточка темы](../Темы/Drawing.md#p-b7293b448fc3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer.htm)

## vertex_create_buffer_ext

`vertex_create_buffer_ext(size)` → `Id.VertexBuffer`

**Статус** — Pure=`false`.

Эта функция создает новый буфер вершин и устанавливает его первоначальный размер в байтах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `size` | `Real` | Обязательный | Первоначальный размер буфера (в байтах). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new vertex buffer and sets its initial size in bytes.

`size` — The initial size of the buffer (in bytes).

</details>

**Особенности применения**

- Это специальный буфер роста, созданный в GameMaker году, который предварительно формируется для использования при создании примитивных примесей для использования с программами GPU.

[Карточка темы](../Темы/Drawing.md#p-e41e44f2ca25) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_ext.htm)

## vertex_create_buffer_from_buffer

`vertex_create_buffer_from_buffer(buffer, format)` → `Id.VertexBuffer`

**Статус** — Pure=`false`.

Как и в случае функции vertex_create_buffer(), эта функция создаст новый буфер вершин, но только сейчас данные вершины, которые она хранит, копируются из обычного буфера, который указан как источник.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Ѕазу для создания буфера вершин. |
| `format` | `Id.VertexFormat` | Обязательный | Примитивный формат вершины. |

Подсказка имён компилятора — `vertex_create_buffer_from_buffer(src_buffer,format)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

As with the function vertex_create_buffer(), this function will create a new vertex buffer, only now the vertex data it stores is copied from the regular buffer that is specified as the source.

`buffer` — The buffer to create the vertex buffer from.

`format` — The primitive vertex format to use.

</details>

**Особенности применения**

- Данные в исходном буфере должны быть предварительно оформлены в соответствии с форматом вершины для создания примитивов для использования с (например) программами GPU.

[Карточка темы](../Темы/Drawing.md#p-7d1e452eba77) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer.htm)

## vertex_create_buffer_from_buffer_ext

`vertex_create_buffer_from_buffer_ext(buffer, format, src_offset, vert_num)` → `Id.VertexBuffer`

**Статус** — Pure=`false`.

Как и в случае функции vertex_create_buffer(), эта функция создаст новый буфер вершин, только сейчас данные вершины, которые она хранит, копируются из обычного буфера, который указан как источник. Обратите внимание, что если число вершин не совпадает с числом копируемых, то вы можете получить поврежденные данные вершины.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | Ѕазу для создания буфера вершин. |
| `format` | `Id.VertexFormat` | Обязательный | Примитивный формат вершины. |
| `src_offset` | `Real` | Обязательный | Смещение в буфере источника, которое можно скопировать. |
| `vert_num` | `Real` | Обязательный | Количество вершин, которые должны быть в буфере. |

Подсказка имён компилятора — `vertex_create_buffer_from_buffer_ext(src_buffer,format,src_offset,num_vertices)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

As with the function vertex_create_buffer(), this function will create a new vertex buffer, only now the vertex data it stores is copied from the regular buffer that is specified as the source. Note that if the number of vertices does not match those being copied you may get corrupted vertex data.

`buffer` — The buffer to create the vertex buffer from.

`format` — The primitive vertex format to use.

`src_offset` — The offset within the the source buffer to copy from.

`vert_num` — The number of vertices the buffer should have.

</details>

**Особенности применения**

- УЧАТЬСЯ, если число вершин не совпадает с числом копируемых, вы можете получить поврежденные данные вершины.
- Данные в исходном буфере должны быть предварительно оформлены в соответствии с форматом вершины для создания примитивов для (например) программ GPU, и вы также можете предоставить компенсацию в исходном буфере для копирования и количество вершин, которые должен иметь окончательный буфер.

[Карточка темы](../Темы/Drawing.md#p-3a092910f0ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer_ext.htm)

## vertex_delete_buffer

`vertex_delete_buffer(buffer)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для удаления ранее созданного буфера вершин (см. vertex_create_buffer()) из системной памяти.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕутер, который нужно удалить. |

Подсказка имён компилятора — `vertex_delete_buffer(vbuff)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to remove a previously created vertex buffer (see vertex_create_buffer()) from system memory.

`buffer` — The buffer to be removed.

</details>

[Карточка темы](../Темы/Drawing.md#p-5dc50fcbadc6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_delete_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_delete_buffer.htm)

## vertex_end

`vertex_end(buffer)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией вы заканчиваете строительство примитивного обычая.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухты, чтобы закончить писать. |

Подсказка имён компилятора — `vertex_end(vbuff)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you end the building of the custom primitive.

`buffer` — The buffer to end writing to.

</details>

**Особенности применения**

- Как только вы назовете эту команду, примитив может быть использован в функции vertex_submit для использования в программе GPU или вы можете заморозить буфер (сделать буфер используемых вершин только считываемых и гораздо быстрее) используя vertex_freeze.

[Карточка темы](../Темы/Drawing.md#p-eb95b168b4ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_end.htm)

## vertex_float1

`vertex_float1(buffer, float)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавит значение плавающей точки к данным вершины. Вертекс должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `float` | `Real` | Обязательный | Входное значение. |

Подсказка имён компилятора — `vertex_float1(vbuff,f1)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add a floating point value to the vertex data. The vertex must have been formatted correctly to accept this using the vertex_format_add_custom() function.

`buffer` — The buffer to write the information to.

`float` — The input value.

</details>

**Особенности применения**

- Базис вершин должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom.

[Карточка темы](../Темы/Drawing.md#p-43f62eb8def3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float1.htm)

## vertex_float2

`vertex_float2(buffer, float, float)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавляет два значения плавучих точек к данным вершины. Вертекс должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `float` | `Real` | Обязательный | Первое входное значение. |
| `float` | `Real` | Обязательный | Второе входное значение. |

Подсказка имён компилятора — `vertex_float2(vbuff,f1,f2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add two floating point values to the vertex data. The vertex must have been formatted correctly to accept this using the vertex_format_add_custom() function.

`buffer` — The buffer to write the information to.

`float` — The first input value.

`float` — The second input value.

</details>

**Особенности применения**

- Базис вершин должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom.

[Карточка темы](../Темы/Drawing.md#p-538e507cad75) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float2.htm)

## vertex_float3

`vertex_float3(buffer, float, float, float)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавляет три значения плавучих точек к данным вершины. Вертекс должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `float` | `Real` | Обязательный | Первое входное значение. |
| `float` | `Real` | Обязательный | Второе входное значение. |
| `float` | `Real` | Обязательный | Третье входное значение. |

Подсказка имён компилятора — `vertex_float3(vbuff,f1,f2,f3)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add three floating point values to the vertex data. The vertex must have been formatted correctly to accept this using the vertex_format_add_custom() function.

`buffer` — The buffer to write the information to.

`float` — The first input value.

`float` — The second input value.

`float` — The third input value.

</details>

**Особенности применения**

- Базис вершин должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom.

[Карточка темы](../Темы/Drawing.md#p-3f773ab92480) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float3.htm)

## vertex_float4

`vertex_float4(buffer, float, float, float, float)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция добавляет четыре значения плавучих точек к данным вершины. Вертекс должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `float` | `Real` | Обязательный | Первое входное значение. |
| `float` | `Real` | Обязательный | Второе входное значение. |
| `float` | `Real` | Обязательный | Третье входное значение. |
| `float` | `Real` | Обязательный | Четвертое входное значение. |

Подсказка имён компилятора — `vertex_float4(vbuff,f1,f2,f3,f4)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add four floating point values to the vertex data. The vertex must have been formatted correctly to accept this using the vertex_format_add_custom() function.

`buffer` — The buffer to write the information to.

`float` — The first input value.

`float` — The second input value.

`float` — The third input value.

`float` — The fourth input value.

</details>

**Особенности применения**

- Базис вершин должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom.

[Карточка темы](../Темы/Drawing.md#p-84a4d1ca8c62) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float4.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float4.htm)

## vertex_format_add_color

`vertex_format_add_color()` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция добавляет цветовой атрибут RGBA к созданному формату вершины.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function adds an RGBA color attribute to the new vertex format being created.

</details>

**Особенности применения**

- Принадлежность хранится как четыре байта в буфере вершин и превращается в вецевую (плавучие).

[Карточка темы](../Темы/Drawing.md#p-09c12cab5662) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_colour.htm)

## vertex_format_add_colour

`vertex_format_add_colour()` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Скажи GameMaker принять цветные данные как часть нового формата вершины, который создается.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Tell GameMaker to accept colour data as part of the new vertex format being created.

</details>

**Особенности применения**

- Принадлежность хранится как четыре байта в буфере вершин и превращается в вецевую (плавучие).

[Карточка темы](../Темы/Drawing.md#p-09c12cab5662) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_colour.htm)

## vertex_format_add_custom

`vertex_format_add_custom(type, usage)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет использовать тип данных для конкретного формата вершины в рамках нового формата вершины.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.VertexType` | Обязательный | Тип данных, который будет храниться в этих традиционных вершинах. |
| `usage` | `Constant.VertexUsage` | Обязательный | Использование данных. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function permits you to use a custom data type for specific vertex format attributes as part of the new vertex format being created.

`type` — The data type that this custom vertex data will hold.

`usage` — The use that the data will get.

</details>

**Особенности применения**

- На Windows, Xbox, PS4 и PS5 ubyte4 тип данных работает только при использовании местного типа программы GPU (HLSL/PSL) и говорит, что вход уинт4 в программу GPU.
- Имеющиеся значения для использования определяются константой данных, которую вы выбираете, и перечислены ниже:
- Необходимо также определить использование этих констант, с тем чтобы эти значения могли быть "связаны" должным образом в рамках создаваемой программы GPU.
- При использовании таких форматов, как эти, нужно отметить некоторые важные вещи:

[Карточка темы](../Темы/Drawing.md#p-f4a2a75440c4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_custom.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_custom.htm)

## vertex_format_add_normal

`vertex_format_add_normal()` → `Undefined`

**Статус** — Pure=`false`.

Скажи GameMaker принять нормальные поверхностные данные (nx, ny и n) в качестве части нового формата вершины.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Tell GameMaker to accept surface normal data (nx, ny and nz) as part of the new vertex format being created.

</details>

[Карточка темы](../Темы/Drawing.md#p-c637851291a6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_normal.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_normal.htm)

## vertex_format_add_position

`vertex_format_add_position()` → `Undefined`

**Статус** — Pure=`false`.

Скажи GameMaker, чтобы принял 2D данные о положении (x и y) как часть нового формата вершины, который создается.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Tell GameMaker to accept 2D positional data (x and y) as part of the new vertex format being created.

</details>

[Карточка темы](../Темы/Drawing.md#p-04b5c34b0e69) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position.htm)

## vertex_format_add_position_3d

`vertex_format_add_position_3d()` → `Undefined`

**Статус** — Pure=`false`.

Скажи GameMaker, чтобы принял 3D данные о положении (x, y и z) как часть нового формата вершины, который создается.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Tell GameMaker to accept 3D positional data (x, y and z) as part of the new vertex format being created.

</details>

[Карточка темы](../Темы/Drawing.md#p-ef497b6c59ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position_3d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position_3d.htm)

## vertex_format_add_texcoord

`vertex_format_add_texcoord()` → `Undefined`

**Статус** — Pure=`false`.

Скажи GameMaker принять данные о месте текстуры (u и v) в качестве части нового формата вершины, который создается.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Tell GameMaker to accept texture position data (u and v) as part of the new vertex format being created.

</details>

[Карточка темы](../Темы/Drawing.md#p-29f48d9347d0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_texcoord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_texcoord.htm)

## vertex_format_begin

`vertex_format_begin()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция начинается с определения нового формата вершины.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function starts the definition of a new vertex format.

</details>

**Особенности применения**

- Прежде чем вы сможете определить ваш новый формат вершины, вы должны сказать GameMaker, что вы делаете это, используя эту функцию.

[Карточка темы](../Темы/Drawing.md#p-aef38f6b6507) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_begin.htm)

## vertex_format_delete

`vertex_format_delete(format_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет указанный формат вершины и должна быть названа, когда вы закончите с использованием любого созданного формата вершины.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `format_id` | `Id.VertexFormat` | Обязательный | Формат вершины для удаления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function deletes the given vertex format and must be called whenever you are finished using any created vertex formats.

</details>

**Особенности применения**

- Вы предоставляете формат вершины (в ответ на функцию vertex_format_end), и эта функция освободит связанную с ней память.

[Карточка темы](../Темы/Drawing.md#p-5df639449ec3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_delete.htm)

## vertex_format_end

`vertex_format_end()` → `Id.VertexFormat`

**Статус** — Pure=`false`.

Эта функция заканчивает формат вершины, который был начат с vertex_format_begin() и возвращает его.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function ends the vertex format that was started with vertex_format_begin() and returns it.

</details>

[Карточка темы](../Темы/Drawing.md#p-43a47e4581ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_end.htm)

## vertex_format_exists

`vertex_format_exists(format_id)` → `Bool`

**Статус** — Pure=`false`.

Эта функция проверяет, существует ли данный формат вершины в памяти или нет. Если это так, функция вернется true, а в противном случае она возвратит false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `format_id` | `Id.VertexFormat` | Обязательный | Значение, которое нужно проверить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check whether the given vertex format exists in memory or not. If it does, the function will return true, otherwise it will return false.

</details>

[Карточка темы](../Темы/Drawing.md#p-2b9d111cfb6f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_exists.htm)

## vertex_format_get_info

`vertex_format_get_info(format_id)` → `Struct.VertexFormatInfo`

**Статус** — Pure=`true`.

Эта функция используется для извлечения информации для данного формата вершины.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `format_id` | `Id.VertexFormat` | Обязательный | b) формат вершины, по которому должна быть получена информация. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve information for the given vertex format.

`format_id` — The vertex format for which information should be retrieved.

</details>

[Карточка темы](../Темы/Drawing.md#p-0dac9c08e93b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_get_info.htm)

## vertex_freeze

`vertex_freeze(buffer)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для "заморозки" буфера вершин. Этот буфер становится только считываемым, что означает, что если вам нужно изменить его, вы должны удалить весь буфер и воссоздать его. Замороженный буфер может быть представлен программе GPU быстрее обычного, динамического буфера и рекомендуется для тех эффектов, которые требуют неизменяющегося обычая примитивна на протяжении уровня или игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухгалтер замерзает. |

Подсказка имён компилятора — `vertex_freeze(vbuff)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to "freeze" a vertex buffer. This buffer becomes read-only, meaning that if you need to change it, you would have to delete the whole buffer and re-create it. A frozen buffer can be submitted to the shader faster than a normal, dynamic buffer and is recommended for those effects that require an unchanging custom primitive for the duration of a level or the game.

`buffer` — The buffer to freeze.

</details>

**Особенности применения**

- Замерзший буфер вершин хранится в VRAM и становится только считываемым, что означает, что если вам нужно изменить его, вам придется удалить весь буфер и воссоздать его.
- Функция возвращает 0 при успешном заморозке указанного буфера вершин, однако если она не сработала по какой-либо причине, она возвращается -1.

[Карточка темы](../Темы/Drawing.md#p-e418243324bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_freeze.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_freeze.htm)

## vertex_get_buffer_size

`vertex_get_buffer_size(buffer)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает размер данного буфера вершин в байтах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы получить размер. |

Подсказка имён компилятора — `vertex_get_buffer_size(vbuff)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the size of the given vertex buffer in bytes.

`buffer` — The buffer to get the size of.

</details>

[Карточка темы](../Темы/Drawing.md#p-fb84e713c709) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_buffer_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_buffer_size.htm)

## vertex_get_number

`vertex_get_number(buffer)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает количество вершин, определенное в данном буфере вершин.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Проверим буфер вершин. |

Подсказка имён компилятора — `vertex_get_number(vbuff)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the number of vertices defined in the given vertex buffer.

`buffer` — The vertex buffer to check.

</details>

[Карточка темы](../Темы/Drawing.md#p-4b5b5ad16742) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_number.htm)

## vertex_normal

`vertex_normal(buffer, nx, ny, nz)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет добавлять нормальные поверхностные данные к вершине, которая в настоящее время определяется для примитивного параметра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `nx` | `Real` | Обязательный | x элемент поверхности в норме. |
| `ny` | `Real` | Обязательный | У элемент поверхности нормальный. |
| `nz` | `Real` | Обязательный | z компонент поверхности в норме. |

Подсказка имён компилятора — `vertex_normal(vbuff,nx,ny,nz)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add surface normal data to the vertex currently being defined for the custom primitive.

`buffer` — The buffer to write the information to.

`nx` — The x component of the surface normal.

`ny` — The y component of the surface normal.

`nz` — The z component of the surface normal.

</details>

**Особенности применения**

- Вы поставляете буфер вершин, чтобы записать данные, а также компоненты x, y и z в норме.

[Карточка темы](../Темы/Drawing.md#p-32f8accc1e2b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_normal.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_normal.htm)

## vertex_position

`vertex_position(buffer, x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет добавлять 2D данные о положении в вершину, которая в настоящее время определяется для примитивного обычая.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `x` | `Real` | Обязательный | Положение x. |
| `y` | `Real` | Обязательный | У. |

Подсказка имён компилятора — `vertex_position(vbuff,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add 2D position data to the vertex currently being defined for the custom primitive.

`buffer` — The buffer to write the information to.

`x` — The x position.

`y` — The y position.

</details>

**Особенности применения**

- Вы поставляете буфер вершин, чтобы записать данные, а также компоненты x и y позиции вершины.

[Карточка темы](../Темы/Drawing.md#p-36016e815beb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position.htm)

## vertex_position_3d

`vertex_position_3d(buffer, x, y, z)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет добавлять 3D данные о положении в вершину, которая в настоящее время определяется для примитивного обычая.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `x` | `Real` | Обязательный | Положение x. |
| `y` | `Real` | Обязательный | У. |
| `z` | `Real` | Обязательный | Положение z. |

Подсказка имён компилятора — `vertex_position_3d(vbuff,x,y,z)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add 3D position data to the vertex currently being defined for the custom primitive.

`buffer` — The buffer to write the information to.

`x` — The x position.

`y` — The y position.

`z` — The z position.

</details>

**Особенности применения**

- Вы поставляете буфер вершин, чтобы записать данные, а также компоненты x, y и z позиции вершины.

[Карточка темы](../Темы/Drawing.md#p-fc4e74d3b87b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position_3d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position_3d.htm)

## vertex_submit

`vertex_submit(buffer, primitive, texture)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы передать содержимое буфера вершин на графический трубопровод.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухты для использования. |
| `primitive` | `Constant.PrimitiveType` | Обязательный | Примитивный базовый тип. |
| `texture` | `Pointer.Texture,Real` | Обязательный | Текстура, которую следует использовать (или -1 для отсутствия текстуры). |

Подсказка имён компилятора — `vertex_submit(vbuff,prim,texture)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to submit the contents of a vertex buffer to the graphics pipeline.

`buffer` — The buffer to use.

`primitive` — The primitive base type.

`texture` — The texture to use (or -1 for no texture).

</details>

**Особенности применения**

- При использовании поверхности в качестве текстуры (возврата на surface_get_texture) вы должны убедиться, что сама поверхность существует (surface_exists).
- Вы поставляете буфер вершин, базовый примитивный тип (см. константы ниже) и текстуру для использования.
- Визуальный пример различных примитивов оснований см. ниже:

[Карточка темы](../Темы/Drawing.md#p-26b5dc843d0e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit.htm)

## vertex_submit_ext

`vertex_submit_ext(buffer, primitive, texture, offset, number)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция представляет ряд вершин в данном буфере вершин на графический трубопровод для рисования.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухты для использования. |
| `primitive` | `Constant.PrimitiveType` | Обязательный | Примитивный базовый тип. |
| `texture` | `Pointer.Texture,Real` | Обязательный | Текстура, которую следует использовать (или -1 для отсутствия текстуры). |
| `offset` | `Real` | Обязательный | Индекс первой вершины, которая будет представлена. Должно быть положительное число. |
| `number` | `Real` | Обязательный | Количество вершин, которые следует представить. Используйте -1 для представления всех вершин после вычета. |

Подсказка имён компилятора — `vertex_submit_ext(vbuff,prim,texture,offset,num)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function submits a range of vertices in the given vertex buffer to the graphics pipeline for drawing.

`buffer` — The buffer to use.

`primitive` — The primitive base type.

`texture` — The texture to use (or -1 for no texture).

`offset` — The index of the first vertex to submit. Must be a positive number.

`number` — Number of vertices to submit. Use -1 to submit all vertices after given offset.

</details>

**Особенности применения**

- При использовании поверхности в качестве текстуры (возврата на surface_get_texture) вы должны убедиться, что сама поверхность существует (surface_exists).
- Диапазон представляет собой компенсацию и число вершин, которые должны быть представлены.
- Приведенный выше код заполняет буфер вершин 100 случайными точками, а затем постепенно набирает больше очков с использованием значения встроенной переменной current_time.

[Карточка темы](../Темы/Drawing.md#p-8fc97a8f1979) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit_ext.htm)

## vertex_texcoord

`vertex_texcoord(buffer, u, v)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет устанавливать координаты текстуры для использования для вершины, которая в настоящее время определяется для примитивного параметра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `u` | `Real` | Обязательный | Первая координата текстуры (0-1). |
| `v` | `Real` | Обязательный | Вторая координата текстуры (0-1). |

Подсказка имён компилятора — `vertex_texcoord(vbuff,u,v)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the texture coordinates to use for the vertex currently being defined for the custom primitive.

`buffer` — The buffer to write the information to.

`u` — The first texture coordinate to use (0 - 1).

`v` — The second texture coordinate to use (0 - 1).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Для получения диапазона ультрафиолетового излучения конкретного актива на странице текстуры вы можете использовать sprite_get_uvs, font_get_uvs и tileset_get_uvs.
- Вы поставляете буфер вершин, чтобы записать данные, а также позицию ультрафиолетового излучения на странице текстуры.

[Карточка темы](../Темы/Drawing.md#p-f15c91ce1846) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_texcoord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_texcoord.htm)

## vertex_ubyte4

`vertex_ubyte4(buffer, byte, byte, byte, byte)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет включать в данные вершины четыре неподписываемых значения byte (0-255).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.VertexBuffer` | Обязательный | Ѕухта, чтобы записать информацию. |
| `byte` | `Real` | Обязательный | Первое входное значение. |
| `byte` | `Real` | Обязательный | Второе входное значение. |
| `byte` | `Real` | Обязательный | Третье входное значение. |
| `byte` | `Real` | Обязательный | Четвертое входное значение. |

Подсказка имён компилятора — `vertex_ubyte4(vbuff,b1,b2,b3,b4)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will add four unsigned byte values (0 - 255) to the vertex data.

`buffer` — The buffer to write the information to.

`byte` — The first input value.

`byte` — The second input value.

`byte` — The third input value.

`byte` — The fourth input value.

</details>

**Особенности применения**

- На Windows, Xbox, PS4 и PS5 ubyte4 тип данных работает только при использовании местного типа программы GPU (HLSL/PSL) и говорит, что вход уинт4 в программу GPU.
- Базис вершин должен быть правильно оформлен, чтобы принять это с помощью функции vertex_format_add_custom.

[Карточка темы](../Темы/Drawing.md#p-dd9ab6b77e82) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_ubyte4.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_ubyte4.htm)

## vertex_update_buffer_from_buffer

`vertex_update_buffer_from_buffer(dest_vbuff, dest_offset, src_buffer, [src_offset], [src_size])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция обновляет содержимое буфера вершин с использованием данных из обычного буфера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dest_vbuff` | `Id.VertexBuffer` | Обязательный | К буферу вершин для копирования. |
| `dest_offset` | `Real` | Обязательный | Смещение (в байтах) в буфере вершин для копирования. |
| `src_buffer` | `Id.Buffer` | Обязательный | Ѕухта для копирования данных. |
| `src_offset` | `Real` | Необязательный | Зачет (в байтах) в буфере для копирования. |
| `src_size` | `Real` | Необязательный | Размер (в байтах) данных, подлежащих копированию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function updates contents of a vertex buffer using data from a regular buffer. The vertex buffer must not be frozen!

`dest_vbuff` — The vertex buffer to copy to.

`dest_offset` — The offset (in bytes) within the vertex buffer to copy to.

`src_buffer` — The buffer to copy data from.

`src_offset` — The offset (in bytes) within the buffer to copy from.

`src_size` — The size (in bytes) of data to be copied.

</details>

**Особенности применения**

- ВАЖНЕЙШИЙ ВАЖНИЙ АНАЛИЗ Вы не можете пройти замороженный буфер вершин в качестве буфера назначения.

[Карточка темы](../Темы/Drawing.md#p-cc598a455f65) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_buffer.htm)

## vertex_update_buffer_from_vertex

`vertex_update_buffer_from_vertex(dest_vbuff, dest_vert, src_vbuff, [src_vert], [src_vert_num])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция обновляет содержимое буфера вершин с использованием содержимого другого буфера вершин. буферы вершин не должны быть заморожены!

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dest_vbuff` | `Id.VertexBuffer` | Обязательный | К буферу назначения вершин для копирования. |
| `dest_vert` | `Real` | Обязательный | Индекс первой вершины в буфере назначения вершин для копирования. |
| `src_vbuff` | `Id.VertexBuffer` | Обязательный | Исходный буфер вершин для копирования вершин. |
| `src_vert` | `Real` | Необязательный | Индекс первой вершины, копируемой из буфера источника вершин. |
| `src_vert_num` | `Real` | Необязательный | Номер вершин для копирования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function updates contents of a vertex buffer using contents of another vertex buffer. The vertex buffers must not be frozen!

`dest_vbuff` — The destination vertex buffer to copy to.

`dest_vert` — The index of the first vertex within the destination vertex buffer to copy to.

`src_vbuff` — The source vertex buffer to copy vertices from.

`src_vert` — The index of the first vertex to copy from the source vertex buffer.

`src_vert_num` — The number of vertices to copy.

</details>

**Особенности применения**

- ВАЖНЕЙШИЙ ВИД: Вы не можете пропустить замороженные буфера вершин в эту функцию.
- Во-первых, в Create году был создан и сохранен в переменной vertex_format формат вершины, идентичный формату Passfound Vertex.

[Карточка темы](../Темы/Drawing.md#p-b2da8f612a6c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_vertex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_vertex.htm)

## video_close

`video_close()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для закрытия видео файла и высвобождения любой связанной с ним памяти.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to close the video file and free up any memory associated with it.

</details>

[Карточка темы](../Темы/Drawing.md#p-4311627ca053) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_close.htm)

## video_draw

`video_draw()` → `Array[Real]`

**Статус** — Pure=`false`.

Эта функция будет нарисовать выбранное видео на поверхности, которые затем будут использованы для нарисования видео.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw the currently selected video to surfaces which will then be used to draw the video.

</details>

**Особенности применения**

- Функция также возвращает данные о состоянии видеоматериала, которые распространяются ниже.
- Убедитесь, что звонок будет сделан только после вызова video_open(), но до звонка video_close() в противном случае он ничего не сделает (поскольку видео не будет загружено).
- Функция возвращает массив, первый элемент которого ([0]) будет реальным значением.

[Карточка темы](../Темы/Drawing.md#p-1ef2d4fedf5f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_draw.htm)

## video_enable_loop

`video_enable_loop(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволит или отключит петлю.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Установить петлю или отключить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will enable or disable the loop.

`enable` — Set loop enable or disable.

</details>

[Карточка темы](../Темы/Drawing.md#p-4cb6e4bf8fbd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_enable_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_enable_loop.htm)

## video_get_duration

`video_get_duration()` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит продолжительность видео в миллисекунды.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the duration of video in milliseconds.

</details>

**Особенности применения**

- В этом примере video_get_duration() используется в условиях, позволяющих проверить, меньше ли новое положение по сравнению с возвращенным сроком.

[Карточка темы](../Темы/Drawing.md#p-ff23e9f4594f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_duration.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_duration.htm)

## video_get_format

`video_get_format()` → `Constant.VideoFormat`

**Статус** — Pure=`true`.

Эта функция позволит вернуть формат поверхности.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the format of the surface.

</details>

**Особенности применения**

- Поскольку методы рисования видео RGBA и YUV отличаются, обратный показатель от этой функции может использоваться для запуска различных кодов на основе формата игрового видео.

[Карточка темы](../Темы/Drawing.md#p-5d3601eb489d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_format.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_format.htm)

## video_get_position

`video_get_position()` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит положение видео в миллисекунды.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the position of video in milliseconds.

</details>

**Особенности применения**

- В этом примере, video_get_position() используется для изменения положения видео, которое играет.

[Карточка темы](../Темы/Drawing.md#p-7056d23d88cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_position.htm)

## video_get_status

`video_get_status()` → `Constant.VideoStatus`

**Статус** — Pure=`true`.

Эта функция повторит статус видео.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the status of the video.

</details>

[Карточка темы](../Темы/Drawing.md#p-3ca159dce79e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_status.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_status.htm)

## video_get_volume

`video_get_volume()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает объем видео в величину 0-1.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the volume of the video as a value between 0 and 1.

</details>

[Карточка темы](../Темы/Drawing.md#p-b5a42ec52344) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_volume.htm)

## video_is_looping

`video_is_looping()` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если включена петля.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if loop is enabled.

</details>

[Карточка темы](../Темы/Drawing.md#p-4f6947b67a86) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_is_looping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_is_looping.htm)

## video_open

`video_open(path)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно открыть видео с указанного пути или url.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `path` | `String` | Обязательный | Назначь путь или отвернись к видео. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can open a video from the specified path or url.

`path` — Set the path or url to the video.

</details>

**Особенности применения**

- Поскольку вы можете загружать только одно видео за раз, эта функция загружает указанное видео в единственное доступное "видео слот", которое затем манипулируется другими видеофункциями.
- При прохождении ограниченного объекта для показа видео-съемки на GX.games вы также можете использовать микрофон звука.
- Есть асинхронные звонки, связанные с видеоплейком.

[Карточка темы](../Темы/Drawing.md#p-79f6a64095cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_open.htm)

## video_pause

`video_pause()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция задержит видео.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will pause the video.

</details>

[Карточка темы](../Темы/Drawing.md#p-d8e2cc2117da) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_pause.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_pause.htm)

## video_resume

`video_resume()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция возобновит видео.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will resume the video.

</details>

[Карточка темы](../Темы/Drawing.md#p-a31d4e2f8da2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_resume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_resume.htm)

## video_seek_to

`video_seek_to(milliseconds)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция переместит положение видео в миллисекунды.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `milliseconds` | `Real` | Обязательный | Установите позицию за миллисекунды. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will move the position of the video in milliseconds.

`milliseconds` — Set the position in milliseconds.

</details>

**Особенности применения**

- Эта функция работает лучше, когда видео задерживается, и расстояние от текущей позиции до новой позиции поиска не слишком мало.
- В этом примере video_seek_to() используется для поиска видео на новую позицию.

[Карточка темы](../Темы/Drawing.md#p-ab791dd6b61d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_seek_to.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_seek_to.htm)

## video_set_volume

`video_set_volume(volume)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет определять объем для любого видео, которое вы играете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `volume` | `Real` | Обязательный | Объем представляет собой линейное значение от 0 до 1. |

Подсказка имён компилятора — `video_set_volume(vol)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the volume for any video that you play.

`volume` — The volume is a linear value from 0 to 1.

</details>

**Особенности применения**

- Убедитесь, что звонок будет сделан только после вызова video_open(), но до звонка video_close() в противном случае он ничего не сделает (поскольку видео не будет загружено).
- На некоторых платформах эта функция будет работать только после того, как видео будет полностью загружено, поэтому используйте Async Callbacks, чтобы выяснить, когда видео готово, а затем изменить громкость.

[Карточка темы](../Темы/Drawing.md#p-f28b96ee8a75) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_set_volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_set_volume.htm)
