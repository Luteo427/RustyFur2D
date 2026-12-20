# Drawing

[Все разделы](../Темы.md)

<a id="p-589051413e5e"></a>

## Basic Forms

У GameMaker есть целая коллекция функций, доступных для рисования различных форм и форм. Эти функции должны использоваться только в Draw событиях объекта (вы можете использовать их в другом месте, но вы ничего не увидите!) и создавать чисто графические эффекты, что означает, что они не порождают столкновений, поскольку они могут быть сделаны только с помощью спринтного изображения или маски обнаружения столкновения, которая была отнесена к объекту.

Разделы страницы — Function Reference.

ВАЖНЕЙШИЕ стойки, точки и формы всегда нарисованы в 1:1 с разрешением экрана, независимо от того, в каком событии они нарисованы.

Эти функции разобьют комплект вершины и увеличат число переключателей текстуры в вашей игре, так что наличие нескольких звонков на любой из них в одном рисунке может привести к проблемам с производительностью.

ПРИМЕЧАНИЕ Эти функции являются медленным вызовом и предоставляются только в качестве основных инструментов чертежей.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/Basic_Forms.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/Basic_Forms.htm)

<a id="p-9fbaad6c1899"></a>

## draw_arrow

Эта функция будет нарисовать стрелку из точки (x1, y1) в точку (x2, y2). Стебель стрелки нарисуется вдоль этих точек, а фактически стрелка нарисуется в конце, где размер стрелочного головки определяется аргументом "размер" и рассчитывается как часть стержня, с тем чтобы конечная точка всегда соответствовала положению, определенному x2, y2.

[Сигнатура и параметры draw_arrow](../API/Drawing.md#draw_arrow)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_arrow.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_arrow.htm)

<a id="p-8432cf379e73"></a>

## draw_button

Эта функция будет рисовать очень простой прямоугольный "пупок" с использованием выбранного в настоящее время цвета рисунка и альфа, где аргумент вверх определяет, как выглядит эффект изогнутого края, как показано на изображении ниже:

[Сигнатура и параметры draw_button](../API/Drawing.md#draw_button)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_button.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_button.htm)

<a id="p-cb2c0a05a668"></a>

## draw_circle

С помощью функции можно нарисовать либо контур окружности, либо заполненный круг. Вы можете определить, насколько точен рисунок с функцией draw_set_circle_precision().

[Сигнатура и параметры draw_circle](../API/Drawing.md#draw_circle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle.htm)

<a id="p-8b7ec27a212f"></a>

## draw_circle_colour

С помощью функции можно нарисовать либо контур окружности, либо заполненный круг, и если он заполнен, вы сможете определить внутренние и внешние цвета заполнения. Если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому, а цветовые параметры переместят базовый цвет с функцией draw_set_colour().

[Сигнатура и параметры draw_circle_colour](../API/Drawing.md#draw_circle_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_circle_colour.htm)

<a id="p-9b3784de731a"></a>

## draw_ellipse

С помощью функции можно нарисовать либо контур эллипса, либо заполненный эллипс, определив прямоугольную область, в которой будет создана эллипса для привязки. Вы можете определить, насколько точен рисунок с функцией draw_set_circle_precision().

[Сигнатура и параметры draw_ellipse](../API/Drawing.md#draw_ellipse)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse.htm)

<a id="p-813c3d44cfc7"></a>

## draw_ellipse_colour

С помощью функции можно нарисовать либо контур эллипса, либо заполненный эллипс, определив прямоугольную зону, которая затем будет создана для приведения эллипса. Если она заполнена, вы сможете определить внутренние и внешние цвета заполнения.

[Сигнатура и параметры draw_ellipse_colour](../API/Drawing.md#draw_ellipse_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_ellipse_colour.htm)

<a id="p-0ff21826a972"></a>

## draw_healthbar

С помощью функции можно нарисовать цветный стержень, чтобы показать постоянное значение. Хотя в функции используется слово "здоровый бар", вы можете использовать его для отображения всего, что пожелаете, если количество, которое будет показано, является процентным значением от 0 до 100 (процентная доля любого значения может быть рассчитана с помощью формулы (CURRENT_Value / MAXIMUM_value)* 100), так что, например, вы можете использовать это значение для отображения мощности, здоровья, маны, времени или чего-либо другого, что могло бы выиграть от барного дисплея.

[Сигнатура и параметры draw_healthbar](../API/Drawing.md#draw_healthbar)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_healthbar.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_healthbar.htm)

<a id="p-06c5b89bf2f8"></a>

## draw_line

С помощью функции можно нарисовать 1 пиксельную широкую линию между любыми двумя точками в комнате игры. Обратите внимание, что выбранная линия может потребовать различных значений (+/-1 на x, y), которые должны быть нанесены с желаемыми размерами из-за различий между различными поддерживаемыми платформами.

[Сигнатура и параметры draw_line](../API/Drawing.md#draw_line)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line.htm)

<a id="p-2ee83a621212"></a>

## draw_line_colour

С помощью функции можно нарисовать 1 пиксельную ширину с цветом, смешанным между цветом 1 в первой точке и цветом 2 во второй точке. Цветовые настройки окрашивают набор базовых цветов с функцией draw_set_colour().

[Сигнатура и параметры draw_line_colour](../API/Drawing.md#draw_line_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_colour.htm)

<a id="p-4bf97232e590"></a>

## draw_line_width

С помощью функции можно нарисовать линию определенной ширины между любыми двумя точками в комнате игры. Обратите внимание, что выбранная линия может потребовать различных значений (+/-1 на x, y), которые должны быть нанесены с желаемыми размерами из-за различий между различными поддерживаемыми платформами.

[Сигнатура и параметры draw_line_width](../API/Drawing.md#draw_line_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width.htm)

<a id="p-29751a5ba17c"></a>

## draw_line_width_colour

С помощью функции можно нарисовать линию определенной ширины с цветом, смешанным между цветом 1 в первой точке и цветом 2 во второй точке. Цветовые настройки окрашивают базовый цвет с функцией draw_set_colour().

[Сигнатура и параметры draw_line_width_colour](../API/Drawing.md#draw_line_width_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_line_width_colour.htm)

<a id="p-6151b37d6eec"></a>

## draw_path

С помощью функции можно получить GameMaker, чтобы нарисовать путь к экрану. Путь будет нарисован как простая линия, и может быть либо относительно вызова объекта, либо в абсолютном положении, которое было создано в редакторе пути или через код.

[Сигнатура и параметры draw_path](../API/Drawing.md#draw_path)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_path.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_path.htm)

<a id="p-c4e8115f622b"></a>

## draw_point

С этой функцией можно нарисовать один пиксель в любом месте экрана, используя в настоящее время выбранный цвет и альфа.

[Сигнатура и параметры draw_point](../API/Drawing.md#draw_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point.htm)

<a id="p-30813b636dbb"></a>

## draw_point_colour

С помощью функции можно нарисовать один пиксель в любой точке экрана с цветом, который вы определяете. Цветовые настройки отменяют набор базовых цветов с функцией draw_set_colour().

[Сигнатура и параметры draw_point_colour](../API/Drawing.md#draw_point_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_point_colour.htm)

<a id="p-2aa5e05f0abc"></a>

## draw_rectangle

Эта функция рисует либо контур прямоугольника, либо заполненный прямоугольник, где верхним левым углом (x1, y1) является верхний, а (x2, y2) - нижний правый угол. Просьба учесть, что нарисуемый прямоугольник может потребоваться нарисовать различные значения (+/-1 по x, y или ширине или высоте) с желаемыми размерами в силу различий между различными опорными платформами.

[Сигнатура и параметры draw_rectangle](../API/Drawing.md#draw_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle.htm)

<a id="p-0d1d0bad0439"></a>

## draw_rectangle_colour

С помощью функции можно нарисовать либо контур прямоугольника, либо заполненный прямоугольник, определив зону, где (x1,y1) находится верхний левый угол, а (x2,y2) - нижний правый угол. Если он заполнен, то вы можете определить отдельные цвета для каждой точки угла, и если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому (цветные параметры опередят цвет, определенный с функцией draw_set_colour()).

[Сигнатура и параметры draw_rectangle_colour](../API/Drawing.md#draw_rectangle_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_rectangle_colour.htm)

<a id="p-8c5b7f60300a"></a>

## draw_roundrect

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закруглённый прямоугольник, где (x1,y1) находится верхний левый угол, а (x2,y2) - нижний правый угол. Вы можете определить, насколько точен рисунок углов с функцией draw_set_circle_precision(), но эта функция использует фиксированный радиус для них (если вам нужно изменить радиус угла, используйте функцию draw_roundrect_ext()).

[Сигнатура и параметры draw_roundrect](../API/Drawing.md#draw_roundrect)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect.htm)

<a id="p-f65ebc4fddeb"></a>

## draw_roundrect_colour

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где (x1,y1) положение является верхним левым углом, а (x2, y2) - нижним правым углом. Если она заполнена, вы можете определить отдельные цвета для центра и краев, и если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому (цветные настройки превышет базовый цвет с функцией draw_set_colour(). Вы можете определить, насколько точен чертеж углов с функцией draw_set_circle_precision(), но углы всегда нарисованы с фиксированным радиусом.

[Сигнатура и параметры draw_roundrect_colour](../API/Drawing.md#draw_roundrect_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour.htm)

<a id="p-9c1943c21d50"></a>

## draw_roundrect_colour_ext

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где верхним левым углом (x1,y1), а нижним правым углом (x2,y2). Если прямоугольник заполнен, то для получения уклона цвета от центра до краев, где цветом 1 является цвет центра и цветом 2 - цвет края.

[Сигнатура и параметры draw_roundrect_colour_ext](../API/Drawing.md#draw_roundrect_colour_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_colour_ext.htm)

<a id="p-0fefb7ab0e35"></a>

## draw_roundrect_ext

С помощью функции можно нарисовать либо контур закругленного прямоугольника, либо заполненный закругленный прямоугольник, где (x1,y1) положение (x1, y1) является верхним левым углом и (x2, y2) положение нижней правой стороны. Вы также должны указать радиусы для оси x и y (в пикселях), и углы будут округлены на эти количества.

[Сигнатура и параметры draw_roundrect_ext](../API/Drawing.md#draw_roundrect_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_roundrect_ext.htm)

<a id="p-76dd70de124b"></a>

## draw_set_circle_precision

Эта функция устанавливает точность GameMaker, используемую при рисовании кругов.

[Сигнатура и параметры draw_set_circle_precision](../API/Drawing.md#draw_set_circle_precision)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_set_circle_precision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_set_circle_precision.htm)

<a id="p-a8f9520b0088"></a>

## draw_triangle

С помощью функции можно нарисовать либо контур треугольника, либо заполненный треугольник.

[Сигнатура и параметры draw_triangle](../API/Drawing.md#draw_triangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle.htm)

<a id="p-7c34107f9409"></a>

## draw_triangle_colour

С помощью функции можно нарисовать либо контур треугольника, либо заполненный треугольник. Если он заполнен, вы можете определить отдельные цвета для каждой точки угла, и если эти цвета не одинаковы, то вы получите градиентный эффект от одного к другому (цветные настройки переместят базовый цвет с функцией draw_set_colour()).

[Сигнатура и параметры draw_triangle_colour](../API/Drawing.md#draw_triangle_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Basic_Forms/draw_triangle_colour.htm)

<a id="p-975fa5f3621a"></a>

## Colour And Alpha

GameMaker имеет полный набор функций, чтобы манипулировать цветом и альфа, что на экране. Используя эти функции, вы можете разделить цвета на их составные части, создать новые цвета и манипулировать рисунком альфа для изменения того, как разные вещи в вашей игре собираются вместе.

Разделы страницы — Hex Colours, Functions.

Существует также ряд констант, которые могут использоваться в качестве базовых цветов в этих (и других) функциях:

Вы можете создавать цвета на основе гексадековых значений с использованием символа доллара заранее, и эти значения также могут использоваться с различными цветовыми функциями для раздельного получения значений компонентов.

ПРИМЕЧАНИЕ В отношении смешанных изображений, использующих специальные режимы смеси и другие конкретные функции ГПСУ, см. раздел, посвященный управлению ГПУ.

Примечание GML также поддерживает формат AABBGGRR (с значением альфа-гекса в начале), однако большинство цветовых функций GML смогут использовать только цветную часть и игнорировать альфа-полу.

ВИНОРТЕНТ Избегайте использования кодов хекс (начинающихся с доллара или #) после вскрытия [, поскольку GameMaker может интерпретировать это как соприкосновение.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/Colour_And_Alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/Colour_And_Alpha.htm)

<a id="p-d25648fe2dc4"></a>

## colour_get_blue

Эта функция возвращает количество синего цвета, использованное для изготовления данного цвета, значение между 0 и 255, где 0 не является синим, а 255 - синим. Это иллюстрирует следующее изображение:

[Сигнатура и параметры colour_get_blue](../API/Drawing.md#colour_get_blue)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_blue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_blue.htm)

<a id="p-98c5f5539404"></a>

## colour_get_green

Эта функция возвращает количество зеленого, использованное для изготовления данного цвета, значение от 0 до 255, где 0 не является зеленым, а 255 - зелёным. Это иллюстрирует следующее изображение:

[Сигнатура и параметры colour_get_green](../API/Drawing.md#colour_get_green)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_green.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_green.htm)

<a id="p-cf9ea7497124"></a>

## colour_get_hue

Эта функция возвращает оттенок указанного цвета. Это "чистый" цвет, являющийся частью метода определения цвета, насыщенности и значения (люминесценции).

[Сигнатура и параметры colour_get_hue](../API/Drawing.md#colour_get_hue)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_hue.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_hue.htm)

<a id="p-5a4acf489b30"></a>

## colour_get_red

Эта функция возвращает количество красного, использованное для изготовления данного цвета, с значением 0-255, где 0 не является красным, а 255 - красным. Это иллюстрирует следующее изображение:

[Сигнатура и параметры colour_get_red](../API/Drawing.md#colour_get_red)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_red.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_red.htm)

<a id="p-9add00d56c0b"></a>

## colour_get_saturation

Эта функция возвращает насыщение данного цвета. Это количество цвета, смешанного в конечный цвет и являющегося частью метода определения цвета, насыщения и значения (люминесценции).

[Сигнатура и параметры colour_get_saturation](../API/Drawing.md#colour_get_saturation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_saturation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_saturation.htm)

<a id="p-b878e4dd0bf2"></a>

## colour_get_value

Эта функция возвращает значение (люминесцентность) данного цвета. Это количество "легкого", которое смешивается с конечным цветом и является частью метода определения цвета, насыщения и значения.

[Сигнатура и параметры colour_get_value](../API/Drawing.md#colour_get_value)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/colour_get_value.htm)

<a id="p-4bd6ede45c43"></a>

## draw_clear

Эта функция может использоваться для очистки всего экрана (без альфа-смещений) до указанного цвета и предназначена только для использования в Draw событиях объекта (это не покажется, если оно используется в любом другом случае). Она также может быть полезной для очистки поверхностей, когда они создаются вновь.

[Сигнатура и параметры draw_clear](../API/Drawing.md#draw_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear.htm)

<a id="p-f129c57e6f09"></a>

## draw_clear_alpha

Функция служит для очистки всего экрана определенным цветом, и альфа-компонент пункта назначения установлен на значение, которое вы установили: эта функция не смешивается, поскольку она работает, но любые последующие операции смеси могут быть установлены для использования пункта назначения альфа, который вы установили. Это предназначено только для использования в Draw событиях объекта (это не будет показываться, если оно используется в любом другом случае), и она может быть очень полезной для расчистки поверхностей, когда они будут созданы.

[Сигнатура и параметры draw_clear_alpha](../API/Drawing.md#draw_clear_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_clear_alpha.htm)

<a id="p-d030cc87ba1a"></a>

## draw_get_alpha

Эта функция возвращает текущее значение альфа-привода, которое будет варьироваться от 0 (полностью прозрачно) до 1 (полностью непрозрачно). Альфа-привод влияет на прозрачность всех функций-приводов и может быть установлен с функцией draw_set_alpha().

[Сигнатура и параметры draw_get_alpha](../API/Drawing.md#draw_get_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_alpha.htm)

<a id="p-1d52a844e116"></a>

## draw_get_colour

Эта функция возвращает текущий цвет рисунка, который используется для рисования форм, текста, примитивных и нетекстурированных 3D моделей. Это может быть установлено с функцией draw_set_colour().

[Сигнатура и параметры draw_get_colour](../API/Drawing.md#draw_get_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_get_colour.htm)

<a id="p-0cabba0c14a1"></a>

## draw_getpixel

С помощью функции можно получить цветовое значение любого пикселя, которое притягивается к текущей добыче. Это означает, что результаты будут зависеть от события, в котором эта функция называется, а также от используемой целевой поверхности.

[Сигнатура и параметры draw_getpixel](../API/Drawing.md#draw_getpixel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel.htm)

<a id="p-6201b0f238a4"></a>

## draw_getpixel_ext

С помощью функции можно получить полное значение AGBR 32 бита любого пикселя, которое притягивается к текущей доставочной цели. Это означает, что результаты будут зависеть от события, в котором эта функция называется, а также от используемой целевой поверхности.

[Сигнатура и параметры draw_getpixel_ext](../API/Drawing.md#draw_getpixel_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_getpixel_ext.htm)

<a id="p-9668b7fbec53"></a>

## draw_set_alpha

С помощью функции можно установить для игры альфа-стержень. Это значение может быть установлено от 0 до 1, при этом 0 является полностью прозрачным, а 1 полностью непрозрачным (по умолчанию значение), и будет влиять на все дальнейшие рисунки, включая фоны, спринтные изображения, шрифты, примитивные и 3D.

[Сигнатура и параметры draw_set_alpha](../API/Drawing.md#draw_set_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_alpha.htm)

<a id="p-cd9dd745aa5e"></a>

## draw_set_colour

С помощью функции можно установить цвет основы для игры.

[Сигнатура и параметры draw_set_colour](../API/Drawing.md#draw_set_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/draw_set_colour.htm)

<a id="p-47b6bf76e44c"></a>

## make_colour_hsv

Эта функция создает цвет, основанный на хмельной, насыщенной и ценной компонентах.

[Сигнатура и параметры make_colour_hsv](../API/Drawing.md#make_colour_hsv)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_hsv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_hsv.htm)

<a id="p-f5c4cd9a7b0a"></a>

## make_colour_rgb

Эта функция создает цвет, основанный на красных, зеленых и синих компонентах.

[Сигнатура и параметры make_colour_rgb](../API/Drawing.md#make_colour_rgb)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_rgb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/make_colour_rgb.htm)

<a id="p-e833bff9c46d"></a>

## merge_colour

С помощью функции можно взять два цвета и затем объединить их вместе, чтобы сделать новый цвет. Количество каждого из цветов компонентов может быть определено путем изменения аргумента "показатель", где значение 0 возвратит первый цвет (col1), значение 1 возвратит второй цвет (col2), а значение между ними - соответствующий набор.

[Сигнатура и параметры merge_colour](../API/Drawing.md#merge_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/merge_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Colour_And_Alpha/merge_colour.htm)

<a id="p-8d9724380cd6"></a>

## The Depth And Stencil Buffer

Глубина и буфер для стенки представляют собой два буфера данных, которые используются для получения современных графических эффектов как в 2D, так и 3D играх, включая теневые карты, отсрочку передачи, объемное отображение, оккулирование окружающей среды и многие другие.

Разделы страницы — The Depth Buffer, Depth vs. Depth Buffer Depth, The Depth Test, Using the Depth Buffer, Perspective Projection, The Stencil Buffer, The Stencil Test, Using the Stencil Buffer, Functions.

Они хранят на каждый пиксель 24-битное значение глубины и 8-битное значение стенки соответственно.

Глубина и буфер строения всегда существуют вместе, т.е. если поверхность имеет буфер глубины, то он также имеет буфер стерженей, если у него нет буфера глубины, то он также не имеет буфера стержней.

Как и поверхности, к которым они принадлежат, глубина и буфер строения также хранятся в видеозаписи (VRAM).

ПРИМЕЧАНИЕ Автоматическое производство буфера глубины и буфера строения может быть отключено с использованием surface_depth_disable.

Примечание Поверхность приложения используется только в обычных Draw событиях (Draw, Draw Begin и Draw End), в остальных Draw случаях цель рисования не установлена на поверхность. Вы все еще можете использовать глубину и буфер стенки в любое время в других Draw событиях, однако, создавая свою собственную поверхность, которая может иметь глубину и/или буфер строения, нарисовать то, что вам нужно, и наконец нарисовать эту поверхность на экране.

ПРИМЕЧАНИЕ Z-письменный материал должен быть включен, с тем чтобы значение глубины было перезаписано при прохождении испытания на глубину. Это допускается по умолчанию.

Если ваша игра 2D и опирается только на рисунок слоев, как вы определили их в Room Editor (или глубине объектов), то вам не нужно проводить испытание глубины. В этом случае глубина буфера также может быть отключена с использованием surface_depth_disable.

ПРИМЕЧАНИЕ Обе стороны сопоставления являются двоичными и снятыми &amp; считанными битмасками, которые по умолчанию относятся ко всем (0b111111). При необходимости эту маску можно установить с помощью gpu_set_stencil_read_mask.

ПРИМЕЧАНИЕ: Вы также можете установить режим работы на случай прохождения испытания с использованием стенки, однако испытание на глубину не проводится с использованием gpu_set_stencil_depth_fail.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Depth_And_Stencil_Buffer/The_Depth_And_Stencil_Buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Depth_And_Stencil_Buffer/The_Depth_And_Stencil_Buffer.htm)

<a id="p-f25bafed19ff"></a>

## Drawing

В этом разделе содержатся все функции, связанные с рисованием в вашей игре, а также с контролем за тем, как будут рисоваться вещи (смешивание, альфа, отчуждение и т.д.).

Разделы страницы — Draw Targets, The Application Surface, Reference.

Рисование в GameMaker происходит в конце кадра, после всех других событий (см.

Все, что вы рисуете, в конечном счете должно быть приковано к буферу дисплея, чтобы быть видимым на экране.

ПРИМЕЧАНИЕ: Подробную информацию о том, как GameMaker рисует все во время кадра, см. на странице Draw Eventions.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Drawing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Drawing.htm)

<a id="p-7e4366972448"></a>

## GPU Control

При рисовании вещей в комнате часто требуется более гранулальный контроль за тем, как именно будет рисовать. Вы можете пожелать, чтобы не было альфа-мешательства, или вам может потребоваться отбраковка, или вам может потребоваться переключение текстуры на интерполяцию или выключено.

Разделы страницы — Function Reference, Getters, Setters, Stencil Buffer, GPU Stack, Frustum Culling.

Большинство этих функций носят глобальный характер и после их установления или изменения будут влиять на то, как все будет осуществляться с тех пор.

ПРИМЕЧАНИЕ До использования функций смешанного режима важно понять, как они работают, чтобы получить правильные результаты при их применении. Для этого мы создали Руководство по использованию Блендмод.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/GPU_Control.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/GPU_Control.htm)

<a id="p-837d4644f480"></a>

## gpu_get_alphatestenable

С помощью функции можно проверить, включены ли альфа-тесты (возвращение true) или нет (возвращение false). Дополнительная информация о альфа-тестировании приведена в функции gpu_set_alphatestref().

[Сигнатура и параметры gpu_get_alphatestenable](../API/Drawing.md#gpu_get_alphatestenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestenable.htm)

<a id="p-ad7695bdcb9e"></a>

## gpu_get_alphatestref

Вы можете использовать эту функцию, чтобы найти текущее значение для ссылки на альфа-испытание (по умолчанию 0, но вы можете использовать gpu_set_alphatestref(), чтобы установить это значение на что-то другое, чем это).

[Сигнатура и параметры gpu_get_alphatestref](../API/Drawing.md#gpu_get_alphatestref)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_alphatestref.htm)

<a id="p-d64ffe4d8464"></a>

## gpu_get_blendenable

Функция служит для извлечения альфа-мбирования. Если она возвращает true, то она включена, и если она возвращает false, она отключена.

[Сигнатура и параметры gpu_get_blendenable](../API/Drawing.md#gpu_get_blendenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendenable.htm)

<a id="p-99d9b03efe38"></a>

## gpu_get_blendequation

Эта функция может использоваться для извлечения нынешнего уравнения смеси, используемого для рисования. Возвращенное значение будет одной из следующих постоянных (по умолчанию значение составляет bm_eq_add):

[Сигнатура и параметры gpu_get_blendequation](../API/Drawing.md#gpu_get_blendequation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendequation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendequation.htm)

<a id="p-bfcad6ba5f49"></a>

## gpu_get_blendmode

Эта функция может использоваться для извлечения текущего режима смеси, используемого для рисования. Возвращенное значение будет одной из следующих постоянных (по умолчанию значение составляет bm_normal):

[Сигнатура и параметры gpu_get_blendmode](../API/Drawing.md#gpu_get_blendmode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode.htm)

<a id="p-6c1dd3542b02"></a>

## gpu_get_blendmode_dest

Эта функция может использоваться для извлечения текущего коэффициента расширенного режима смеси, используемого для рисования. Возвращение будет одним из следующих постоянных ("s" означает значение, взятое из источника, а "d" означает значение из пункта назначения):

[Сигнатура и параметры gpu_get_blendmode_dest](../API/Drawing.md#gpu_get_blendmode_dest)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_dest.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_dest.htm)

<a id="p-7b000252ae78"></a>

## gpu_get_blendmode_destalpha

Эта функция может использоваться для извлечения текущего возрастающего коэффициента альфа-режима смеси. Возвращение будет одним из следующих постоянных ("s" означает значение, взятое из источника, а "d" означает значение из пункта назначения), причем при рисовании используется только компонент "A":

[Сигнатура и параметры gpu_get_blendmode_destalpha](../API/Drawing.md#gpu_get_blendmode_destalpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_destalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_destalpha.htm)

<a id="p-66f8d13857d8"></a>

## gpu_get_blendmode_ext

Эта функция может использоваться для извлечения текущего расширенного режима смеси, используемого для рисования. Функция возвращает 2 элемента 1D массив со следующими элементами:

[Сигнатура и параметры gpu_get_blendmode_ext](../API/Drawing.md#gpu_get_blendmode_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext.htm)

<a id="p-848778656e09"></a>

## gpu_get_blendmode_ext_sepalpha

Эта функция может использоваться для извлечения текущего расширенного режима смеси, используемого для рисования, разделяя режимы смеси на две части - компонент RGB и компонент Alpha. Функция возвращает 4 элемента 1D массив с следующими элементами в нем:

[Сигнатура и параметры gpu_get_blendmode_ext_sepalpha](../API/Drawing.md#gpu_get_blendmode_ext_sepalpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext_sepalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_ext_sepalpha.htm)

<a id="p-7f38e0712465"></a>

## gpu_get_blendmode_src

Эта функция может использоваться для извлечения текущего коэффициента расширенного режима смеси источника, используемого для рисования. Возвращение будет одним из следующих постоянных ("s" означает значение, взятое из источника, а "d" означает значение из пункта назначения):

[Сигнатура и параметры gpu_get_blendmode_src](../API/Drawing.md#gpu_get_blendmode_src)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_src.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_src.htm)

<a id="p-6b449e13c7e5"></a>

## gpu_get_blendmode_srcalpha

Эта функция может использоваться для извлечения из текущего источника повышенного коэффициента альфа-вида смеси. Возвращение будет одним из следующих постоянных ("s" означает значение, взятое из источника, а "d" означает значение из пункта назначения), причем при рисовании используется только компонент "A":

[Сигнатура и параметры gpu_get_blendmode_srcalpha](../API/Drawing.md#gpu_get_blendmode_srcalpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_srcalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_blendmode_srcalpha.htm)

<a id="p-b9c86e3c6030"></a>

## gpu_get_colourwriteenable

Эта функция может использоваться для извлечения текущих значений, позволяющих записать цвет.

[Сигнатура и параметры gpu_get_colourwriteenable](../API/Drawing.md#gpu_get_colourwriteenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_colourwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_colourwriteenable.htm)

<a id="p-b7f52c9798a7"></a>

## gpu_get_cullmode

Функция служит для получения режима вычисления заднего лица. Возвращенное значение будет одним из следующих постоянных (значение по умолчанию составляет cull_noculling):

[Сигнатура и параметры gpu_get_cullmode](../API/Drawing.md#gpu_get_cullmode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_cullmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_cullmode.htm)

<a id="p-ab496ce3f67c"></a>

## gpu_get_depth

Эта функция возвращает текущую глубину (т.е. координаты z) для двухмерных функций чертежей (таких, как спринтные изображения или примитивные).

[Сигнатура и параметры gpu_get_depth](../API/Drawing.md#gpu_get_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_depth.htm)

<a id="p-6188cf2abb49"></a>

## gpu_get_fog

Эта функция может использоваться для извлечения параметров тумана. Функция возвращает 4 элемента 1D массив со следующей информацией:

[Сигнатура и параметры gpu_get_fog](../API/Drawing.md#gpu_get_fog)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_fog.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_fog.htm)

<a id="p-a0cf3db64612"></a>

## gpu_get_scissor

Эта функция возвращает область ножниц в виде struct с следующими членами:

[Сигнатура и параметры gpu_get_scissor](../API/Drawing.md#gpu_get_scissor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_scissor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_scissor.htm)

<a id="p-11841be2f52d"></a>

## gpu_get_sprite_cull

Эта функция возвращает (фрустум) выемку спрайтных изображений и картонных карт или нет. Она включена по умолчанию.

[Сигнатура и параметры gpu_get_sprite_cull](../API/Drawing.md#gpu_get_sprite_cull)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_sprite_cull.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_sprite_cull.htm)

<a id="p-680153ea8a67"></a>

## gpu_get_state

Эта функция получает текущее состояние GPU и возвращает его как DS Map.

[Сигнатура и параметры gpu_get_state](../API/Drawing.md#gpu_get_state)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_state.htm)

<a id="p-a12d71bd2e1f"></a>

## gpu_get_stencil_depth_fail

Эта функция получает операцию по строению, которая выполняется, когда испытание по строению проходит, но испытание глубины не проходит.

[Сигнатура и параметры gpu_get_stencil_depth_fail](../API/Drawing.md#gpu_get_stencil_depth_fail)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_depth_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_depth_fail.htm)

<a id="p-e9b6f054e675"></a>

## gpu_get_stencil_enable

Эта функция возвращает, включен ли в настоящее время тест на строку.

[Сигнатура и параметры gpu_get_stencil_enable](../API/Drawing.md#gpu_get_stencil_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_enable.htm)

<a id="p-32233186bb8c"></a>

## gpu_get_stencil_fail

Эта функция позволяет получить операцию по строению, которая выполняется при неудачном тесте.

[Сигнатура и параметры gpu_get_stencil_fail](../API/Drawing.md#gpu_get_stencil_fail)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_fail.htm)

<a id="p-c9d93cb95af6"></a>

## gpu_get_stencil_func

Эта функция получает функцию сопоставления, которая в настоящее время используется для сопоставления в буфере стенки.

[Сигнатура и параметры gpu_get_stencil_func](../API/Drawing.md#gpu_get_stencil_func)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_func.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_func.htm)

<a id="p-9e4baeb5f042"></a>

## gpu_get_stencil_pass

Эта функция получает операцию, выполняемую на пикселях, для которых тест на строения проходит.

[Сигнатура и параметры gpu_get_stencil_pass](../API/Drawing.md#gpu_get_stencil_pass)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_pass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_pass.htm)

<a id="p-fa0166687f2a"></a>

## gpu_get_stencil_read_mask

Эта функция получает считывающую маску.

[Сигнатура и параметры gpu_get_stencil_read_mask](../API/Drawing.md#gpu_get_stencil_read_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_read_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_read_mask.htm)

<a id="p-4b06f6e31a41"></a>

## gpu_get_stencil_ref

Эта функция позволяет получить исходное значение, установленное для текущего испытания по строению, на gpu_set_stencil_ref.

[Сигнатура и параметры gpu_get_stencil_ref](../API/Drawing.md#gpu_get_stencil_ref)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_ref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_ref.htm)

<a id="p-12c157aafb5c"></a>

## gpu_get_stencil_write_mask

Эта функция получает маску стенки.

[Сигнатура и параметры gpu_get_stencil_write_mask](../API/Drawing.md#gpu_get_stencil_write_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_write_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_stencil_write_mask.htm)

<a id="p-41599e6f2d22"></a>

## gpu_get_texfilter

С помощью функции можно проверить, включена ли фильтрация текстуры (линейная интерполяция) (возвращение true) или нет (возвращение false). Дополнительную информацию о фильтрации текстуры см. в функции gpu_set_texfilter().

[Сигнатура и параметры gpu_get_texfilter](../API/Drawing.md#gpu_get_texfilter)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter.htm)

<a id="p-6b16bcbaca9b"></a>

## gpu_get_texfilter_ext

С помощью функции можно проверить, включена ли интерполяция текстуры (линейная интерполяция) (возвращение true) или нет (возвращение false) для данной структуры образца программы GPU.

[Сигнатура и параметры gpu_get_texfilter_ext](../API/Drawing.md#gpu_get_texfilter_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter_ext.htm)

<a id="p-af7413669bab"></a>

## gpu_get_texrepeat

С помощью функции можно проверить, включена ли текстура повторно (ответы true) или нет (ответы false). Дополнительную информацию о повторяемости текстуры см. в функции gpu_set_texrepeat().

[Сигнатура и параметры gpu_get_texrepeat](../API/Drawing.md#gpu_get_texrepeat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat.htm)

<a id="p-63456c899891"></a>

## gpu_get_texrepeat_ext

С помощью функции можно проверить, включено ли повторение текстуры (возвращается true) или нет (возвращается false) для данной модели GPU.

[Сигнатура и параметры gpu_get_texrepeat_ext](../API/Drawing.md#gpu_get_texrepeat_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texrepeat_ext.htm)

<a id="p-5d48deb7da3f"></a>

## gpu_get_zfunc

Эта функция может использоваться для извлечения режима сопоставления z, т.е. сопоставления с использованием для испытания на глубину.

[Сигнатура и параметры gpu_get_zfunc](../API/Drawing.md#gpu_get_zfunc)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zfunc.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zfunc.htm)

<a id="p-eb61e0df030b"></a>

## gpu_get_ztestenable

Функция служит для извлечения данных о включении z-тестирования (эта функция возвращает true) или нет (функция возвращает false).

[Сигнатура и параметры gpu_get_ztestenable](../API/Drawing.md#gpu_get_ztestenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_ztestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_ztestenable.htm)

<a id="p-504de6cc03c3"></a>

## gpu_get_zwriteenable

Эта функция может использоваться для извлечения информации о том, включена ли z-письменная запись (эта функция возвращает true) или нет (функция возвращает false).

[Сигнатура и параметры gpu_get_zwriteenable](../API/Drawing.md#gpu_get_zwriteenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_zwriteenable.htm)

<a id="p-88ca0af999bb"></a>

## gpu_pop_state

Данная функция запускает предыдущее состояние GPU из стопки и применяет его. Дополнительную информацию см. в пункте gpu_push_state().

[Сигнатура и параметры gpu_pop_state](../API/Drawing.md#gpu_pop_state)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_pop_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_pop_state.htm)

<a id="p-bd0083bdd99a"></a>

## gpu_push_state

С помощью функции можно нажать текущее состояние GPU на стопку, которая будет использоваться позже. Вы обычно используете это, если вы хотите "сохранить" текущее состояние GPU (такие вещи, как режим смеси, альфа-письменная запись, отчуждение и т.д.... все будут подталкиваться к стопке), затем нарисовать что-то с различными настройками, а затем перезагрузить GPU стопку до того, чем она была раньше (называя gpu_pop_state()).

[Сигнатура и параметры gpu_push_state](../API/Drawing.md#gpu_push_state)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_push_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_push_state.htm)

<a id="p-b89755ace715"></a>

## gpu_set_alphatestenable

Эта функция позволит или отключит альфа-тест для вашей игры (по умолчанию это отключено). Переключив альфа-тест на вы можете использовать спутнюю функцию gpu_set_alphatestref() для установки значения "отсечения", при котором все альфа-измерения будут установлены на 0.

[Сигнатура и параметры gpu_set_alphatestenable](../API/Drawing.md#gpu_set_alphatestenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestenable.htm)

<a id="p-b90fdbf3e49c"></a>

## gpu_set_alphatestref

Эта функция устанавливает исходное значение для альфа-испытания (когда оно включено с использованием gpu_set_alphatestenable()). Это порог светотеневой границы, при котором пиксели с альфа не будут отбираться.

[Сигнатура и параметры gpu_set_alphatestref](../API/Drawing.md#gpu_set_alphatestref)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_alphatestref.htm)

<a id="p-7825d9e2cc63"></a>

## gpu_set_blendenable

Функция служит для сглаживания альфа-лимирования в процессе и при выключении. В основном, если вы имеете этот набор до false, все изображения будут нарисованы на 100% непрозрачными, что означает, что любые прозрачные или полупрозрачные участки спрайтного изображения или фона будут видны как твердый цвет.

[Сигнатура и параметры gpu_set_blendenable](../API/Drawing.md#gpu_set_blendenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendenable.htm)

<a id="p-07edf939fb1e"></a>

## gpu_set_blendequation

С помощью функции можно изменить, как конечный пиксел рассчитывается по источнику и месту назначения.

[Сигнатура и параметры gpu_set_blendequation](../API/Drawing.md#gpu_set_blendequation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation.htm)

<a id="p-5d43cad302bd"></a>

## gpu_set_blendequation_sepalpha

Эта функция аналогична gpu_set_blendequation, однако она позволяет установить два отдельных уравнения: первый используется для компонентов RGB источника и назначения, а второй используется для альфа-компонента.

[Сигнатура и параметры gpu_set_blendequation_sepalpha](../API/Drawing.md#gpu_set_blendequation_sepalpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation_sepalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendequation_sepalpha.htm)

<a id="p-fd4fbe374ad0"></a>

## gpu_set_blendmode

Эта функция позволяет установить режим смеси в одном из основных режимов смеси в GameMaker.

[Сигнатура и параметры gpu_set_blendmode](../API/Drawing.md#gpu_set_blendmode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode.htm)

<a id="p-7f942a00bec6"></a>

## gpu_set_blendmode_ext

Эта функция позволяет создать специальный режим смеси, установив различные компоненты, которые следует учитывать вместе.

[Сигнатура и параметры gpu_set_blendmode_ext](../API/Drawing.md#gpu_set_blendmode_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext.htm)

<a id="p-ff5b77870a89"></a>

## gpu_set_blendmode_ext_sepalpha

Эта функция позволяет установить различные компоненты, которые следует учитывать вместе для создания индивидуального режима смеси, выбрав различные коэффициенты режима смеси для компонентов RGB и альфа-компонента.

[Сигнатура и параметры gpu_set_blendmode_ext_sepalpha](../API/Drawing.md#gpu_set_blendmode_ext_sepalpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext_sepalpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_blendmode_ext_sepalpha.htm)

<a id="p-e3fe9bdab1d9"></a>

## gpu_set_colourwriteenable

С помощью функции можно включить или отключить цветные каналы и альфа-канал для всего дальнейшего рисунка. Например, вы можете использовать эту функцию для создания только поверхностей альфа-канала (отключить RGB перед использованием поверхности) или создать специальный эффект при рисовании на экране.

[Сигнатура и параметры gpu_set_colourwriteenable](../API/Drawing.md#gpu_set_colourwriteenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_colourwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_colourwriteenable.htm)

<a id="p-3f082a05eecf"></a>

## gpu_set_cullmode

Эта функция может использоваться для установки режима выемки заднего лица. Многоугольник (примесь) имеет переднюю и заднюю стороны.

[Сигнатура и параметры gpu_set_cullmode](../API/Drawing.md#gpu_set_cullmode)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| cull_noculling | — | Никаких обвинений не будет. |
| cull_clockwise | — | Все треугольники по часовой стрелке будут вырезаны |
| cull_counterclockwise | — | Все треугольники против часовой стрелки будут вырезаны |
| cullmode | Culling Mode Constant | Режим кукол (см. список выше) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_cullmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_cullmode.htm)

<a id="p-9a8d37bdcbfa"></a>

## gpu_set_depth

Эта функция устанавливает глубину (т.е. координаты z) для 2D-функций чертежей в GameMaker году (примесевые изображения, формы, примитивы, текст и т.д.)

[Сигнатура и параметры gpu_set_depth](../API/Drawing.md#gpu_set_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_depth.htm)

<a id="p-a0326fdecd67"></a>

## gpu_set_fog

Функция служит для создания или отключения туманного рисунка. Туман может использоваться в 3D играх для того, чтобы сделать объект на расстоянии выкрашенным или даже невидимым, что помогает создавать атмосферу, а также маскировать тот факт, что вы не рисуете объектные примеры, которые находятся далеко.

[Сигнатура и параметры gpu_set_fog](../API/Drawing.md#gpu_set_fog)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_fog.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_fog.htm)

<a id="p-6d94dadcdef3"></a>

## gpu_set_scissor

Эта функция определяет прямоугольный "ножниц" район в рамках дозволенной цели. Все, что вы нарисуете после этой функции, будет производиться только в области ножницы, по существу выращиваемой, поскольку все, что снаружи, будет "отрезано".

[Сигнатура и параметры gpu_set_scissor](../API/Drawing.md#gpu_set_scissor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_scissor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_scissor.htm)

<a id="p-9aed8c9ba9a8"></a>

## gpu_set_sprite_cull

Эта функция определяет, можно ли (фрустум) отобрать спрайтные изображения и картонные карты в глобальном масштабе или нет. Она допускается по умолчанию.

[Сигнатура и параметры gpu_set_sprite_cull](../API/Drawing.md#gpu_set_sprite_cull)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_sprite_cull.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_sprite_cull.htm)

<a id="p-9a7442d32441"></a>

## gpu_set_state

Эта функция будет устанавливать текущее состояние GPU с помощью переработанной DS карты.

[Сигнатура и параметры gpu_set_state](../API/Drawing.md#gpu_set_state)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| colorwriteenable | Real | Стержень, состоящий из 4 битов, заказан ABGR, где каждый бит указывает, написан ли канал или нет. |
| blendenable | Boolean | Включено ли смешивание цветов. |
| sepalphaenable | Boolean | Только значение считывания, указывающее на возможность включения отдельных коэффициентов режима смеси для каналов RGB и альфа. |
| srcblend | Blend Mode Factor Constant | Коэффициент смешанного источника. |
| srcblendalpha | Blend Mode Factor Constant | Коэффициент смешанного источника альфа-канала. |
| destblend | Blend Mode Factor Constant | Коэффициент смешанного режима назначения. |
| destblendalpha | Blend Mode Factor Constant | Коэффициент смешанного режима назначения альфа-канала. |
| alphatestenable | Boolean | Можно ли проводить альфа-тест. |
| alphatestfunc | Comparison Function Constant | Только считываемое значение, указывающее на сравнительную функцию, используемую в GameMaker для альфа-испытания. |
| alphatestref | Real | Исходное значение, используемое для испытания альфа-измерения в качестве значения от 0 до 255. |
| zwriteenable | Boolean | Включено ли z-письменное устройство. |
| ztestenable | Boolean | Включено ли испытание z. |
| zfunc | Comparison Function Constant | Функция сопоставления, которая используется для испытания z. |
| stencilenable | Boolean | Можно ли проводить тест на строения. |
| stencilfunc | Comparison Function Constant | Функция сопоставления, которую следует использовать для испытания конструкции. |
| stencilref | Real | Исходное значение, используемое для испытания на строение. |
| stencilpass | Stencil Op Constant | 3.1.1 операции по установке стенки, которая должна быть произведена при прохождении испытания по строению. |
| stencilfail | Stencil Op Constant | Работа по строению, которая должна быть выполнена в случае отказа испытания по строению. |
| stencilzfail | Stencil Op Constant | Испытание на определение глубины не проводится. |
| stencilwritemask | Real | 8 битмасок, который определяет, какие биты в буфере стенки могут быть написаны. |
| stencilreadmask | Real | 8 битмасок, который определяет биты для сравнения в тесте. |
| cullmode | Culling Mode Constant | Режим откачивания заднего лица. |
| fogenable | Boolean | Приготовиться ли к туману. |
| fogcolor | Colour | Использование цвета тумана, если он установлен. |
| fogstart | Real | Расстояние, с которого начинается туман. |
| fogend | Real | Расстояние, на котором заканчивается туман. |
| minfilter | Mipmapping Filter Constant | Режим фильтрации, используемый при зачислении текстур. |
| magfilter | Mipmapping Filter Constant | Режим фильтрации, используемый при нарисовке текстуры, увеличивается. |
| addressu | Real | Режим обёртки/зажима текстуры в горизонтальном направлении. |
| addressv | Real | Режим обёртки/зажима текстуры в вертикальном направлении. |
| mipenable | Mipmapping Constant | Можно ли сделать мипмейк. |
| mipmip | Real | Минимальный уровень мипкарты для использования. |
| maxmip | Real | Максимальный уровень mipmap для использования. |
| mipfilter | Mipmapping Filter Constant | Фильтр мипов, который можно использовать с помощью мипмагинга. |
| mipbias | Real | Значение отклонения, которое следует использовать для мипмирования. |
| maxaniso | Real | Максимальный уровень анизотропии, используемый с фильтром tf_anisotropic. |
| ds_map | DS Map | Состояние GPU должно быть МГБ. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_state.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_state.htm)

<a id="p-5048694725a5"></a>

## gpu_set_stencil_depth_fail

Эта функция определяет функцию, которая выполняется при прохождении испытания на строку, но испытание глубины не проходит. Вы можете использовать одну из следующих постоянных:

[Сигнатура и параметры gpu_set_stencil_depth_fail](../API/Drawing.md#gpu_set_stencil_depth_fail)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_depth_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_depth_fail.htm)

<a id="p-156d7a3f0f0b"></a>

## gpu_set_stencil_enable

Эта функция позволяет проводить или отключает испытание на строение.

[Сигнатура и параметры gpu_set_stencil_enable](../API/Drawing.md#gpu_set_stencil_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_enable.htm)

<a id="p-cd747e0c6e6f"></a>

## gpu_set_stencil_fail

Эта функция определяет порядок работы стенки, с тем чтобы она могла функционировать в случае отказа испытания.

[Сигнатура и параметры gpu_set_stencil_fail](../API/Drawing.md#gpu_set_stencil_fail)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_fail.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_fail.htm)

<a id="p-5ebc5d5241b3"></a>

## gpu_set_stencil_func

Эта функция устанавливает функцию сопоставления, используемую для испытания конструкции.

[Сигнатура и параметры gpu_set_stencil_func](../API/Drawing.md#gpu_set_stencil_func)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_func.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_func.htm)

<a id="p-2b7c4dd51d99"></a>

## gpu_set_stencil_pass

Эта функция определяет порядок работы стенки, с тем чтобы она могла функционировать при прохождении испытания.

[Сигнатура и параметры gpu_set_stencil_pass](../API/Drawing.md#gpu_set_stencil_pass)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_pass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_pass.htm)

<a id="p-077245b540f8"></a>

## gpu_set_stencil_read_mask

Эта функция устанавливает маску для чтения стенки.

[Сигнатура и параметры gpu_set_stencil_read_mask](../API/Drawing.md#gpu_set_stencil_read_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_read_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_read_mask.htm)

<a id="p-e0f3b7058544"></a>

## gpu_set_stencil_ref

Эта функция устанавливает исходное значение для испытания по строению, используемое для выполнения функций натяжения.

[Сигнатура и параметры gpu_set_stencil_ref](../API/Drawing.md#gpu_set_stencil_ref)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_ref.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_ref.htm)

<a id="p-26d0a0d88906"></a>

## gpu_set_stencil_write_mask

Эта функция устанавливает маску для записи стренка.

[Сигнатура и параметры gpu_set_stencil_write_mask](../API/Drawing.md#gpu_set_stencil_write_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_write_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_stencil_write_mask.htm)

<a id="p-4b425cf88673"></a>

## gpu_set_texfilter

Функция служит для установки фильтрации текстуры (линейной интерполяции) всех изображений, сделанных на экране игры. Когда она включена (true), все текстуры будут сглаживаться при нарисовании (это включает спрайтные изображения, которые также считаются текстурами), что означает, что при масштабировании или перемещении, если нет соотношения 1:1, будет происходить "смешение" различных пикселей, что может привести к размытости изображений в зависимости от используемого стиля искусства.

[Сигнатура и параметры gpu_set_texfilter](../API/Drawing.md#gpu_set_texfilter)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter.htm)

<a id="p-11824dc8401c"></a>

## gpu_set_texfilter_ext

Функция служит для установки линейной интерполяции для одного пробоотборного устройства "Slot" при использовании программ GPU в GameMaker. Когда она включена (true), текстура пробоотборника будет сглажена, и если она отключена (false), то изображения будут получены на основе ближайшего пикселя.

[Сигнатура и параметры gpu_set_texfilter_ext](../API/Drawing.md#gpu_set_texfilter_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter_ext.htm)

<a id="p-8f844f33e7ab"></a>

## gpu_set_texrepeat

Эта функция может использоваться для указания на GameMaker, должны ли текстуры повторяться (true) или нет (false), когда они используются для моделей и примитивных веществ.

[Сигнатура и параметры gpu_set_texrepeat](../API/Drawing.md#gpu_set_texrepeat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat.htm)

<a id="p-da38e424e230"></a>

## gpu_set_texrepeat_ext

Функция служит для определения того, повторяет ли один образец "разборка" указанную текстуру при использовании программ GPU в GameMaker. Установка на true повторит текстуру, если координаты vv не соответствуют диапазону 0-1, а установка на false будет означать отсутствие повторения.

[Сигнатура и параметры gpu_set_texrepeat_ext](../API/Drawing.md#gpu_set_texrepeat_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat_ext.htm)

<a id="p-f5bd43faeeaf"></a>

## gpu_set_zfunc

Эта функция устанавливает режим сопоставления z-буфера (более подробную информацию см. в разделе gpu_set_ztestenable).

[Сигнатура и параметры gpu_set_zfunc](../API/Drawing.md#gpu_set_zfunc)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zfunc.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zfunc.htm)

<a id="p-a1b03f797a01"></a>

## gpu_set_ztestenable

Эта функция может использоваться для манипулирования испытаниями z-буфера в режиме или без него, что влияет на то, как будут делаться такие операции (в целом только при работе с 3D проектами).

[Сигнатура и параметры gpu_set_ztestenable](../API/Drawing.md#gpu_set_ztestenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_ztestenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_ztestenable.htm)

<a id="p-a6f5730d267e"></a>

## gpu_set_zwriteenable

Функция служит для вытяжки (true) и выключения (false) глубины с помощью z-буффера.

[Сигнатура и параметры gpu_set_zwriteenable](../API/Drawing.md#gpu_set_zwriteenable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zwriteenable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_zwriteenable.htm)

<a id="p-a5aa0e895f84"></a>

## Lighting

Работая с 3D-сценами, то, что вы рисуете с GameMaker функциями, может выглядеть довольно "плоским", потому что нет освещения, которое давало бы им реализм и жизнь. Это означает, что цвета примитивных лиц равны во всем, независимо от их ориентации или положения, поэтому, чтобы создать более реалистичные сцены, вы должны обеспечить освещение и поместить свет в нужные места в мире 3D.

Разделы страницы — Function Reference.

Для использования этих свойств в ваших программах GPU смотрите: Встроенная программа GPU Константы

ПРИМЕЧАНИЕ Осветительные функции требуют нормального свойства в верхнем формате того, что нарисуется. Это означает, что это не будет работать с регулярными функциями рисования, как draw_sprite, и буферам вершин, которые нуждаются в освещении, нужно будет использовать верхний формат с нормальными.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/Lighting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/Lighting.htm)

<a id="p-d4339d6965b1"></a>

## draw_get_lighting

Эта функция возвращается независимо от того, включено ли освещение (true) или нет (false) на всю сцену.

[Сигнатура и параметры draw_get_lighting](../API/Drawing.md#draw_get_lighting)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_get_lighting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_get_lighting.htm)

<a id="p-fe462bd3e5be"></a>

## draw_light_define_ambient

Эта функция используется для контроля окружающего света сцены, который является светом, который вы имеете в сцене, даже не определив точки или направления источников света.

[Сигнатура и параметры draw_light_define_ambient](../API/Drawing.md#draw_light_define_ambient)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_ambient.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_ambient.htm)

<a id="p-65f839210163"></a>

## draw_light_define_direction

Эта функция определяет направление света.

[Сигнатура и параметры draw_light_define_direction](../API/Drawing.md#draw_light_define_direction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_direction.htm)

<a id="p-9bc2496a105f"></a>

## draw_light_define_point

Эта функция определяет положение огня.

[Сигнатура и параметры draw_light_define_point](../API/Drawing.md#draw_light_define_point)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_define_point.htm)

<a id="p-36f47fe43112"></a>

## draw_light_enable

Эта функция используется для включения определенного огня. При определении положения или направления света вы должны присвоить ему индексный номер, который затем используется этой функцией для включения или выключения света.

[Сигнатура и параметры draw_light_enable](../API/Drawing.md#draw_light_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_enable.htm)

<a id="p-133c4aa6071f"></a>

## draw_light_get

Эта функция будет получать указанные параметры света в виде массива со следующими шестью элементами:

[Сигнатура и параметры draw_light_get](../API/Drawing.md#draw_light_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get.htm)

<a id="p-12735b4fff79"></a>

## draw_light_get_ambient

Эта функция возвращает нынешний цвет, используемый для окружающего освещения.

[Сигнатура и параметры draw_light_get_ambient](../API/Drawing.md#draw_light_get_ambient)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get_ambient.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_light_get_ambient.htm)

<a id="p-3921a9d4c682"></a>

## draw_set_lighting

Эта функция используется для обеспечения всех световых эффектов. По умолчанию отключен (false).

[Сигнатура и параметры draw_set_lighting](../API/Drawing.md#draw_set_lighting)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_set_lighting.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Lighting/draw_set_lighting.htm)

<a id="p-6b4b2aafd394"></a>

## Mipmapping

Этот раздел содержит все функции, связанные с использованием функций мипмирования. Прежде чем использовать эти функции, вы должны были позволить мипмировать необходимые страницы текстуры в редакторе Текстурной группы, а затем в рабочее время — мипмировать с помощью gpu_set_tex_mip_enable.

Разделы страницы — Function Reference, Getters, Setters.

С помощью микропространства образуется текстура с меньшим разрешением для рисования на соответствующих уровнях расстояния.

Микширование может вызвать кровотечение, если несколько спрайтных изображений находятся близко друг к другу на странице текстуры и пиксели из обоих были взяты в 2х2 блок.

Вы также можете сделать анизотропный фильтратор более острым.

В случае использования шрифтов при нарисовании текста или в случае групп текстур, содержащих шрифты, могут возникнуть непредвиденные сбойы в текстовом переводе.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/Mipmapping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/Mipmapping.htm)

<a id="p-098f7b5a8db9"></a>

## gpu_get_tex_max_aniso

С помощью функции можно получить текущий максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра (более подробную информацию см. в пункте gpu_get_tex_mip_filter). Возвращаемое значение будет варьироваться от 1 до 16.

[Сигнатура и параметры gpu_get_tex_max_aniso](../API/Drawing.md#gpu_get_tex_max_aniso)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso.htm)

<a id="p-8175835fed4f"></a>

## gpu_get_tex_max_aniso_ext

С помощью функции можно получить текущий максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра (см. gpu_get_tex_mip_filter() для дополнительной информации) на пробоотборнике программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (в ответ на функцию shader_get_sampler_index(), и функция возвращает значение в диапазоне от 1 до 16.

[Сигнатура и параметры gpu_get_tex_max_aniso_ext](../API/Drawing.md#gpu_get_tex_max_aniso_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_aniso_ext.htm)

<a id="p-1a4c95a4e63a"></a>

## gpu_get_tex_max_mip

С помощью функции можно получить установленный в настоящее время максимальный уровень mipmap, который будет использоваться, где значение 0 является наивысшим разрешением, 1 - для использования первого mipmaps, 2 - второго и т.д.... Заметьте, что это может быть весьма полезным для предотвращения кровотечения артефактов при трансформации текстуры, например, установление границы текстуры страницы до 8px и затем установление максимального уровня mipmap до 3 обеспечит, чтобы вы не получали никаких проблем с кровотечением на больших расстояниях.

[Сигнатура и параметры gpu_get_tex_max_mip](../API/Drawing.md#gpu_get_tex_max_mip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip.htm)

<a id="p-611a60541c05"></a>

## gpu_get_tex_max_mip_ext

С помощью функции можно получить установленный в настоящее время максимальный уровень mipmap, который будет использоваться для данного пробоотборника программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и функция возвращает текущий максимальный уровень mipmap, где значение 0 является самым высоким разрешением, 1 - использовать первый mipmap, 2 - второй уровень и т.д.

[Сигнатура и параметры gpu_get_tex_max_mip_ext](../API/Drawing.md#gpu_get_tex_max_mip_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_max_mip_ext.htm)

<a id="p-cb5ad0669ea9"></a>

## gpu_get_tex_min_mip

С помощью функции можно получить минимальный уровень mipmap, который используется в настоящее время, где значение 0 является самым высоким разрешением, 1 - использовать первый mipmap, 2 - второй и т.д.

[Сигнатура и параметры gpu_get_tex_min_mip](../API/Drawing.md#gpu_get_tex_min_mip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip.htm)

<a id="p-9d77d0007916"></a>

## gpu_get_tex_min_mip_ext

С помощью функции можно получить минимальный уровень mipmap, который в настоящее время используется для данного пробоотборника программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и функция возвращает значение 0 для полного разрешения, 1 для первого mipmaps, 2 для второго и т.д.

[Сигнатура и параметры gpu_get_tex_min_mip_ext](../API/Drawing.md#gpu_get_tex_min_mip_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_min_mip_ext.htm)

<a id="p-4faeae92346f"></a>

## gpu_get_tex_mip_bias

С помощью функции можно получить значение mipmap, где значение 0 равно нулю, 1 равно первому мипкарте, 2 равно второй mipmap и т.д.... Это контролирует скорость, при которой карта mip сменяется и обычно делает переставленные текстуры размытыми, чем выше значение и чем больше значение "расстояние", которое просматривается.

[Сигнатура и параметры gpu_get_tex_mip_bias](../API/Drawing.md#gpu_get_tex_mip_bias)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias.htm)

<a id="p-45361222e324"></a>

## gpu_get_tex_mip_bias_ext

С помощью функции можно получить значение mipmap для данного пробоотборника программы GPU. Вы подаете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и функция возвращает значение 0,0 для без отклонения, или большее значение, когда 1 равняется первому мипкарте, 2 равно второму мипкарте и т.д....

[Сигнатура и параметры gpu_get_tex_mip_bias_ext](../API/Drawing.md#gpu_get_tex_mip_bias_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_bias_ext.htm)

<a id="p-5a07b3038b07"></a>

## gpu_get_tex_mip_enable

С помощью функции можно получить, выключено ли мипмирование, включено ли для всего или включено только для текстурных групп, выбранных менеджером текстурной группы. Функция возвращает одну из констант, перечисленных ниже, с настройкой по умолчанию mip_markedonly.

[Сигнатура и параметры gpu_get_tex_mip_enable](../API/Drawing.md#gpu_get_tex_mip_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable.htm)

<a id="p-02c51ccece12"></a>

## gpu_get_tex_mip_enable_ext

С помощью функции можно получить, выключена ли мипмирование, включена ли для всего или включена только для текстурных групп, выбранных менеджером текстурной группы на пробоотборнике программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и функция возвращает одну из констант, перечисленных ниже.

[Сигнатура и параметры gpu_get_tex_mip_enable_ext](../API/Drawing.md#gpu_get_tex_mip_enable_ext)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| sampler_index | Shader Sampler Handle | Пробоотборник программы GPU |
| mip_off | — | Мипмейк отключен. |
| mip_on | — | Мипмейк для всех текстур включен. |
| mip_markedonly | — | Для текстур, которые могут быть включены в опции Texture Group, допускается стирание. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_enable_ext.htm)

<a id="p-6ab4a6e68fbf"></a>

## gpu_get_tex_mip_filter

С помощью функции можно получить текущий режим фильтра mip. Значение режима, возвращенное функцией, будет одним из постоянных, перечисленных ниже.

[Сигнатура и параметры gpu_get_tex_mip_filter](../API/Drawing.md#gpu_get_tex_mip_filter)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter.htm)

<a id="p-cae6175cd882"></a>

## gpu_get_tex_mip_filter_ext

С помощью функции можно получить текущий режим фильтра mip для данного пробоотборника программы GPU. Вы подаете идентификатор для пробоотборника программы GPU (в ответ на функцию shader_get_sampler_index(), и функция возвращает одно из постоянных значений режима, перечисленных ниже.

[Сигнатура и параметры gpu_get_tex_mip_filter_ext](../API/Drawing.md#gpu_get_tex_mip_filter_ext)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| sampler_index | Shader Sampler Handle | Пробоотборник программы GPU |
| tf_point | — | Это означает, что смешивание уровней микрокарты отключено, что может вызвать видимые изменения текстуры, но дает наилучшие результаты. |
| tf_linear | — | Это означает, что допускается смешивание уровней mipma (это также называется трилинейным фильтрованием), что облегчает процесс перехода текстуры, но это даст небольшой удар по эффективности. |
| tf_anisotropic | — | Это означает, что анизотропный фильтрация включена, что значительно повышает качество текстуры и может уменьшить видимость с помощью других способов фильтрации, но имеет наибольший удар по эффективности. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_get_tex_mip_filter_ext.htm)

<a id="p-ceb5bd99bc68"></a>

## gpu_set_tex_max_aniso

С помощью функции можно установить текущий максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра (более подробную информацию см. в пункте gpu_get_tex_mip_filter). Входное значение должно варьироваться от 1 до 16.

[Сигнатура и параметры gpu_set_tex_max_aniso](../API/Drawing.md#gpu_set_tex_max_aniso)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso.htm)

<a id="p-6e545fec5107"></a>

## gpu_set_tex_max_aniso_ext

С помощью функции можно установить максимальный уровень анизотропии при использовании режима tf_anisotropic фильтра (см. gpu_get_tex_mip_filter() для дополнительной информации) на пробоотборнике программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), а затем значение в диапазоне 1 и 16 для установления уровня.

[Сигнатура и параметры gpu_set_tex_max_aniso_ext](../API/Drawing.md#gpu_set_tex_max_aniso_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_aniso_ext.htm)

<a id="p-879acf7bcec9"></a>

## gpu_set_tex_max_mip

С помощью функции можно установить установленный в настоящее время максимальный уровень mipmap, который будет использоваться, где значение 0 является наивысшим разрешением, 1 - для использования первого mipmaps, 2 - второго и т.д.... Заметьте, что это может быть весьма полезным для предотвращения кровотечения артефактов при трансформации текстуры, например, установление границы текстуры страницы до 8px и затем установление максимального уровня mipmap до 3 обеспечит, чтобы вы не получали никаких проблем с кровотечением на больших расстояниях.

[Сигнатура и параметры gpu_set_tex_max_mip](../API/Drawing.md#gpu_set_tex_max_mip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip.htm)

<a id="p-4ef854e264cb"></a>

## gpu_set_tex_max_mip_ext

С помощью функции можно получить установленный в настоящее время максимальный уровень mipmap, который будет использоваться для данного пробоотборника программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и функция возвращает текущий максимальный уровень mipmap, где значение 0 является самым высоким разрешением, 1 - использовать первый mipmap, 2 - второй уровень и т.д.

[Сигнатура и параметры gpu_set_tex_max_mip_ext](../API/Drawing.md#gpu_set_tex_max_mip_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_max_mip_ext.htm)

<a id="p-30ff7976c11f"></a>

## gpu_set_tex_min_mip

С помощью функции можно установить минимальный уровень mipmap, который используется в настоящее время, где значение 0 является самым высоким разрешением, 1 - использовать первый mipmap, 2 - второй и т.д.

[Сигнатура и параметры gpu_set_tex_min_mip](../API/Drawing.md#gpu_set_tex_min_mip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip.htm)

<a id="p-7057fc8060f3"></a>

## gpu_set_tex_min_mip_ext

С помощью функции можно установить минимальный уровень mipmap, который в настоящее время используется для данного пробоотборника программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и затем дать значение, где 0 для полного разрешения, 1 для первого mipmaps, 2 для второго и т.д....

[Сигнатура и параметры gpu_set_tex_min_mip_ext](../API/Drawing.md#gpu_set_tex_min_mip_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_min_mip_ext.htm)

<a id="p-4ac0e8d8bfc1"></a>

## gpu_set_tex_mip_bias

С помощью функции можно установить значение mipmap, где значение 0 равно нулю, 1 равно первому мипкарте, 2 равно второй мипкарте и т.д.... Это контролирует скорость, при которой карта mip сменяется и обычно делает переставленные текстуры размытыми, чем выше значение и чем больше значение "расстояние", которое просматривается.

[Сигнатура и параметры gpu_set_tex_mip_bias](../API/Drawing.md#gpu_set_tex_mip_bias)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias.htm)

<a id="p-bae46bbe5f75"></a>

## gpu_set_tex_mip_bias_ext

С помощью функции можно установить значение mipmap для данного пробоотборника программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и затем значение отклонения, где 0 для без отклонения, 1 равняется первому mipmap, 2 равно второму мипкарте и т.д.

[Сигнатура и параметры gpu_set_tex_mip_bias_ext](../API/Drawing.md#gpu_set_tex_mip_bias_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_bias_ext.htm)

<a id="p-576c6717b591"></a>

## gpu_set_tex_mip_enable

С помощью функции можно изменить, выключено ли мипмирование, включено ли для всего или включено только для групп текстур, выбранных в менеджере текстурной группы. Функция требует одной из констант, перечисленных ниже.

[Сигнатура и параметры gpu_set_tex_mip_enable](../API/Drawing.md#gpu_set_tex_mip_enable)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| mip_off | — | Мипмейк отключен. |
| mip_on | — | Мипмейк для всех текстур включен. |
| mip_markedonly | — | Для текстур, которые были включены в опции Texture Group (по умолчанию), допускается стирание. |
| setting | Mipmapping Constant | Регулировка mipmap (константа, по умолчанию: mip_markedonly) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable.htm)

<a id="p-d8e0621e3a48"></a>

## gpu_set_tex_mip_enable_ext

С помощью функции можно установить, выключено ли мипмирование, включено ли для всего или включено только для текстурных групп, выбранных менеджером текстурной группы на пробоотборнике программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (как возвращено функцией shader_get_sampler_index(), и затем одну из констант, перечисленных ниже.

[Сигнатура и параметры gpu_set_tex_mip_enable_ext](../API/Drawing.md#gpu_set_tex_mip_enable_ext)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| mip_off | — | Мипмейк отключен. |
| mip_on | — | Мипмейк для всех текстур включен. |
| mip_markedonly | — | Для текстур, которые были включены в опции Texture Group (по умолчанию), допускается стирание. |
| sampler_index | Shader Sampler Handle | Пробоотборник программы GPU |
| setting | Mipmapping Constant | Регулировка mipmap (константа, по умолчанию: mip_markedonly) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_enable_ext.htm)

<a id="p-aa7b393687d6"></a>

## gpu_set_tex_mip_filter

С помощью функции можно установить текущий режим фильтра mip в один из трех типов поддерживаемых. Вы предоставляете константу, которая относится к режиму фильтрации mip, который вы хотите, где вы можете выбрать между фильтрацией точки (по умолчанию, означающей отсутствие фильтрации), линейным фильтрацией (это также известно как трилинейный фильтр) или анизостропным фильтрацией (см. таблицу констант ниже).

[Сигнатура и параметры gpu_set_tex_mip_filter](../API/Drawing.md#gpu_set_tex_mip_filter)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| tf_point | — | Это отключит фильтрацию между уровнями микрокарт, что может вызвать видимые изменения текстуры, но даст наилучшие результаты. |
| tf_linear | — | Это позволит линейно фильтровать уровни мипа (это также известно как трилинейный фильтр), что сглаживает процесс перехода текстуры, но это даст небольшой удар по эффективности. |
| tf_anisotropic | — | Это позволит анизотропно-фильтровать между уровнями мипограмм, что значительно повышает качество текстуры и может уменьшить размыв, видимый с другими режимами фильтрации, но имеет наибольший удар по эффективности. |
| filter | Mipmapping Filter Constant | Используемый режим фильтра mip (константа, по умолчанию: tf_point). |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter.htm)

<a id="p-d85244c2d3ba"></a>

## gpu_set_tex_mip_filter_ext

С помощью функции можно установить режим mip фильтра для данного пробоотборника программы GPU. Вы предоставляете идентификатор для пробоотборника программы GPU (в ответ на функцию shader_get_sampler_index(), а затем один из постоянных значений режима, перечисленных ниже.

[Сигнатура и параметры gpu_set_tex_mip_filter_ext](../API/Drawing.md#gpu_set_tex_mip_filter_ext)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| tf_point | — | Это означает, что смешивание уровней микрокарты отключено, что может вызвать видимые изменения текстуры, но дает наилучшие результаты. |
| tf_linear | — | Это означает, что допускается смешивание уровней mipma (это также называется трилинейным фильтрованием), что облегчает процесс перехода текстуры, но это даст небольшой удар по эффективности. |
| tf_anisotropic | — | Это означает, что анизотропный фильтрация включена, что значительно повышает качество текстуры и может уменьшить видимость с помощью других способов фильтрации, но имеет наибольший удар по эффективности. |
| sampler_index | Shader Sampler Handle | Надо получить образец программы GPU. |
| filter | Mipmapping Filter Constant | Используемый режим фильтра mip (константа, по умолчанию: tf_point). |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Mipmapping/gpu_set_tex_mip_filter_ext.htm)

<a id="p-efbffee73f16"></a>

## Particle Emitters

Излучатели частиц используются в GameMaker году для выброса частиц по площади экрана, которая может иметь различные формы и распределение. Они также могут либо создать непрерывный поток частиц, либо выбрасывать несколько частиц одновременно, в зависимости от того, как используются функции.

Разделы страницы — Function Reference.

Поскольку эмиттер частиц - это динамическо созданный ресурс, вы должны создать его и сохранить обратный индекс в переменной для ссылки на эмиссию во всех дальнейших функциях, и очень важно, чтобы вы также уничтожили эмиттер, когда он больше не нужен, или у вас будет утечка памяти, которая замедлит и в конечном итоге разрушит вашу игру.

Излучатели частиц при создании связаны с системой частиц, поэтому уничтожение системы частиц также уничтожит связанные с ней излучатели.

Если вы предпочитаете более визуальный подход к созданию частиц и не нуждаетесь в обширной функциональности, которую предлагает GML Code, вы также можете создать Pinter System Asset с помощью редактора Pritern System. Кроме того, вы можете создать GML Code для него с помощью копирования GML редактора на Clipboard.

ПРИМЕЧАНИЕ Каждая из этих функций берет систему частиц, к которой она относится, в качестве первого аргумента.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/Particle_Emitters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/Particle_Emitters.htm)

<a id="p-611c5115b036"></a>

## part_emitter_burst

Эта функция немедленно приводит к разрыву данного эмиссионного устройства определенного количества частиц данного типа.

[Сигнатура и параметры part_emitter_burst](../API/Drawing.md#part_emitter_burst)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_burst.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_burst.htm)

<a id="p-44238bddb891"></a>

## part_emitter_clear

С помощью функции можно очистить данный излучатель от конкретной системы частиц обратно в его состояние по умолчанию. Это также остановит любые частицы, которые поступают из из излучателя в то время, и если вы хотите снова использовать излучатель, вам нужно установить положение области и тип частиц с помощью функции part_emitter_region().

[Сигнатура и параметры part_emitter_clear](../API/Drawing.md#part_emitter_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_clear.htm)

<a id="p-d2de76b2afbe"></a>

## part_emitter_create

Эта функция создает новый эмиссионатор частиц в данной системе частиц.

[Сигнатура и параметры part_emitter_create](../API/Drawing.md#part_emitter_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_create.htm)

<a id="p-4a73dd87da6c"></a>

## part_emitter_delay

Эта функция устанавливает задержку до того, как излучатель частиц создаст частицы впервые, когда он находится в режиме потока.

[Сигнатура и параметры part_emitter_delay](../API/Drawing.md#part_emitter_delay)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_delay.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_delay.htm)

<a id="p-1bb32d7a9a8a"></a>

## part_emitter_destroy

Эта функция удаляет указанный эмиттер из данной системы частиц и удаляет его из памяти.

[Сигнатура и параметры part_emitter_destroy](../API/Drawing.md#part_emitter_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy.htm)

<a id="p-ced25b83998b"></a>

## part_emitter_destroy_all

Эта функция удаляет все определенные излучатели из данной системы частиц и удаляет их из памяти.

[Сигнатура и параметры part_emitter_destroy_all](../API/Drawing.md#part_emitter_destroy_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_destroy_all.htm)

<a id="p-5c4a07f75a77"></a>

## part_emitter_enable

Эта функция позволяет или отключает данный излучатель частиц.

[Сигнатура и параметры part_emitter_enable](../API/Drawing.md#part_emitter_enable)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_enable.htm)

<a id="p-5c54aef5f9fe"></a>

## part_emitter_exists

С помощью функции можно проверить, существует ли индексируемый в данной системе излучатель частиц. Обратите внимание, что если проверяемая переменная не является первоначальной переменной (что в противном случае излучатель частиц будет иметь свой индекс), это вызовет ошибку.

[Сигнатура и параметры part_emitter_exists](../API/Drawing.md#part_emitter_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_exists.htm)

<a id="p-561b75de34d8"></a>

## part_emitter_interval

Эта функция устанавливает интервал между двумя последовательными разрывами для данного излучателя в случае его работы в режиме потока.

[Сигнатура и параметры part_emitter_interval](../API/Drawing.md#part_emitter_interval)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_interval.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_interval.htm)

<a id="p-8f268d003b8b"></a>

## part_emitter_region

Эта функция определяет область выбросов частиц в системе частиц.

[Сигнатура и параметры part_emitter_region](../API/Drawing.md#part_emitter_region)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_region.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_region.htm)

<a id="p-05552ef27e3f"></a>

## part_emitter_relative

Эта функция устанавливает относительный режим для эмиссии частиц. При соответствующем режиме число созданных частиц становится относительно его площади.

[Сигнатура и параметры part_emitter_relative](../API/Drawing.md#part_emitter_relative)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_relative.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_relative.htm)

<a id="p-181f185d92e6"></a>

## part_emitter_stream

Эта функция устанавливает эмиттер для подачи конкретного типа частиц каждой ступеньки.

[Сигнатура и параметры part_emitter_stream](../API/Drawing.md#part_emitter_stream)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_stream.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Emitters/part_emitter_stream.htm)

<a id="p-f899ecea1b73"></a>

## Particle Systems

Прежде чем создать частицы, нужно создать систему частиц. Это "контейнер", в котором вы создаете частицы и к которым добавляете излучатели (если вам они нужны).

Разделы страницы — Creating a Particle System, Creating from a Particle System Asset, Copy GML to Clipboard, Accessing Particle Systems Added in the Room Editor, Function Reference, Setting Up, Updating and Drawing, Creating Particles.

Поскольку система частиц - это динамическо созданный ресурс, вы должны создать ее и сохранить возвращенный идентификатор в переменной для ссылки на систему во всех дальнейших функциях ссылки, и очень важно, чтобы вы также уничтожили систему, когда она больше не нужна, или же у вас будет утечка памяти, которая замедлит и в конечном итоге разрушит вашу игру.

Для создания пустого примера объекта системы частиц в коде вы можете использовать part_system_create или part_system_create_layer:

Это создает образец объекта системы частиц без частиц или выбросов.

Если вы предпочитаете более визуальный подход к созданию частиц и не нуждаетесь в обширной функциональности, которую предлагает GML Code, вы также можете создать Pinter System Asset с помощью редактора Pritern System. Кроме того, вы можете создать GML Code для него с помощью копирования GML редактора на Clipboard.

Эти функции возвращают пример объекта системы частиц, который не следует путать с активом системы частиц, который вы создаете в Редакторе системы частиц.

Система, источники и типы частиц должны быть уничтожены вручную (например, в Clean Up случае) для предотвращения утечки памяти.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/Particle_Systems.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/Particle_Systems.htm)

<a id="p-7317187171c5"></a>

## part_particles_burst

Эта функция создает единичный разрыв всех частиц, содержащихся в данном активе системы частиц. Частицы создаются в данном примере объекта системы частиц.

[Сигнатура и параметры part_particles_burst](../API/Drawing.md#part_particles_burst)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_burst.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_burst.htm)

<a id="p-078da0742a83"></a>

## part_particles_clear

Эта функция очищает все частицы, созданные в настоящее время системой из комнаты.

[Сигнатура и параметры part_particles_clear](../API/Drawing.md#part_particles_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_clear.htm)

<a id="p-4902980e7518"></a>

## part_particles_count

Эта функция возвращает количество частиц, которые в настоящее время существуют в данной системе частиц.

[Сигнатура и параметры part_particles_count](../API/Drawing.md#part_particles_count)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_count.htm)

<a id="p-c21713ed3504"></a>

## part_particles_create

Эта функция позволяет быстро и легко создавать частицы в любом положении в системе частиц.

[Сигнатура и параметры part_particles_create](../API/Drawing.md#part_particles_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create.htm)

<a id="p-25ac11ffc834"></a>

## part_particles_create_colour

Эта функция позволяет быстро и легко создавать частицы в любом положении в системе частиц.

[Сигнатура и параметры part_particles_create_colour](../API/Drawing.md#part_particles_create_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_particles_create_colour.htm)

<a id="p-d6676838b342"></a>

## part_system_angle

Эта функция изменяет угол, с которым передается указанная система частиц.

[Сигнатура и параметры part_system_angle](../API/Drawing.md#part_system_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_angle.htm)

<a id="p-9488fcfb25b9"></a>

## part_system_automatic_draw

Эта функция может использоваться для отключения чертежей системы частиц, с тем чтобы не было видно никаких изменений, сделанных в системе (автоматически или иным образом).

[Сигнатура и параметры part_system_automatic_draw](../API/Drawing.md#part_system_automatic_draw)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_draw.htm)

<a id="p-ad6d3008e398"></a>

## part_system_automatic_update

Эта функция регулирует вопрос о том, следует ли GameMaker автоматически обновлять систему частиц.

[Сигнатура и параметры part_system_automatic_update](../API/Drawing.md#part_system_automatic_update)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_update.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_automatic_update.htm)

<a id="p-549b3a7f1fe6"></a>

## part_system_clear

Эта функция позволяет очистить данную систему частиц от состояния по умолчанию, удаляя все источники выбросов и восстанавливая ее глубину и положение (если они были изменены).

[Сигнатура и параметры part_system_clear](../API/Drawing.md#part_system_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_clear.htm)

<a id="p-65eab78d3af4"></a>

## part_system_colour

Эта функция изменяет цвет смеси и альфа, с которым передается данная система частиц. Это аналогично image_blend и image_alpha в случае объекта.

[Сигнатура и параметры part_system_colour](../API/Drawing.md#part_system_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_colour.htm)

<a id="p-4cbe320cc4b8"></a>

## part_system_create

Эта функция создает новый экземпляр объекта системы частиц и возвращает его идентификатор.

[Сигнатура и параметры part_system_create](../API/Drawing.md#part_system_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create.htm)

<a id="p-4041a69b75be"></a>

## part_system_create_layer

Эта функция создает новую систему частиц на данном слое и возвращает свой идентификатор.

[Сигнатура и параметры part_system_create_layer](../API/Drawing.md#part_system_create_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_create_layer.htm)

<a id="p-2be0b8e65218"></a>

## part_system_depth

С помощью функции можно установить глубину тянуния для системы частиц, во многом так же, как вы можете установить глубину дисперсии различных слоев в комнате, где низкая глубина тянут означает, что она появится сверху всего, что нарисовано с более высокой глубиной, и высокая глубина растягивает ее ниже всего с меньшей глубиной червей.

[Сигнатура и параметры part_system_depth](../API/Drawing.md#part_system_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_depth.htm)

<a id="p-51a198e3cad8"></a>

## part_system_destroy

Эта функция уничтожает данный экземпляр объекта системы частиц, включая все частицы и излучатели, и удаляет его из памяти.

[Сигнатура и параметры part_system_destroy](../API/Drawing.md#part_system_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_destroy.htm)

<a id="p-23d4f1b664d9"></a>

## part_system_draw_order

С помощью функции можно установить порядок, в котором частицы в данной системе частиц отбираются при создании на экране, старом или новом.

[Сигнатура и параметры part_system_draw_order](../API/Drawing.md#part_system_draw_order)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_draw_order.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_draw_order.htm)

<a id="p-837ede458391"></a>

## part_system_drawit

Данная функция нарисована на примере объекта системы частиц.

[Сигнатура и параметры part_system_drawit](../API/Drawing.md#part_system_drawit)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_drawit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_drawit.htm)

<a id="p-16adbc1ba41d"></a>

## part_system_exists

Эта функция проверяет, существует ли данный экземпляр объекта системы частиц в игре.

[Сигнатура и параметры part_system_exists](../API/Drawing.md#part_system_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_exists.htm)

<a id="p-31c0a2088747"></a>

## part_system_get_info

Эта функция возвращает информацию о данном объекте системы частиц. См. информацию о возвращенном struct на particle_get_info.

[Сигнатура и параметры part_system_get_info](../API/Drawing.md#part_system_get_info)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_info.htm)

<a id="p-f924d58c0fd3"></a>

## part_system_get_layer

Эта функция позволяет получить идентификатор слоя для данной системы частиц.

[Сигнатура и параметры part_system_get_layer](../API/Drawing.md#part_system_get_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_get_layer.htm)

<a id="p-80213f6ab8e2"></a>

## part_system_global_space

Эта функция позволяет использовать глобальные космические частицы для данной системы частиц.

[Сигнатура и параметры part_system_global_space](../API/Drawing.md#part_system_global_space)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_global_space.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_global_space.htm)

<a id="p-1efd00aeffdb"></a>

## part_system_layer

Эта функция переводится из нынешнего слоя в новый.

[Сигнатура и параметры part_system_layer](../API/Drawing.md#part_system_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_layer.htm)

<a id="p-e2332c080b87"></a>

## part_system_position

Эта функция определяет исходное положение данного объекта системы частиц. В результате все частицы, созданные в этой системе, будут нарисованы по отношению к новому положению.

[Сигнатура и параметры part_system_position](../API/Drawing.md#part_system_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_position.htm)

<a id="p-9de8fbbcf92e"></a>

## part_system_update

Эта функция будет способствовать продвижению данной системы частиц на один шаг в игровое время и может использоваться для моделирования поведения системы частиц при отключении системы автоматического обновления или ее можно использовать для продвижения системы частиц в конкретную точку в одном шаге.

[Сигнатура и параметры part_system_update](../API/Drawing.md#part_system_update)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_update.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Systems/part_system_update.htm)

<a id="p-f0a16f4b27e9"></a>

## Particle Types

Частицы - это графические эффекты, которые могут быть созданы при использовании систем частиц в игре. Типы частиц, которые вы определяете с использованием этих функций, могут использоваться в любой системе, которую вы создаете, и нормальная процедура будет заключаться в определении всех типов частиц один раз в начале игры и сохранении их индексов в глобальных переменных.

Типы частиц, в отличие от источников выбросов, не связаны с системами частиц, и поэтому уничтожение любых систем, использующих типы частиц, не уничтожит эти типы.

Частицы образуются из типов частиц, которые необходимо создать и сохранить их индекс в переменной, с тем чтобы все другие рутины частиц могли правильно к ним относиться.

Если вы предпочитаете более визуальный подход к созданию частиц и не нуждаетесь в обширной функциональности, которую предлагает GML Code, вы также можете создать Pinter System Asset с помощью редактора Pritern System. Кроме того, вы можете создать GML Code для него с помощью копирования GML редактора на Clipboard.

ПРИМЕЧАНИЕ Некоторые свойства частиц имеют параметр *_incr и *_wiggle; изменение этих параметров влияет на существующие частицы данного типа частиц. Это дает вам ограниченный способ влиять на существующие частицы в системе частиц.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/Particle_Types.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/Particle_Types.htm)

<a id="p-62c256e7b6e0"></a>

## part_type_alpha1

Эта функция используется для установки типа частиц, имеющего одно альфа-значение (прозрачность) на общую продолжительность жизни каждой отдельной частицы, и она может составлять от 0 (прозрачный) до 1 (ораковый).

[Сигнатура и параметры part_type_alpha1](../API/Drawing.md#part_type_alpha1)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha1.htm)

<a id="p-6a543cdd24dc"></a>

## part_type_alpha2

Эта функция может использоваться для установления градиента альфа-значения (прозрачности) для каждой частицы данного типа. Первый альфа - это то, с чего начнутся все частицы, а второй альфа - это тот, на котором частица заканчивается, и плавное изменение градиента будет происходить для альфа в течение срока существования частиц из одного в другой.

[Сигнатура и параметры part_type_alpha2](../API/Drawing.md#part_type_alpha2)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha2.htm)

<a id="p-061c02543e14"></a>

## part_type_alpha3

Эта функция может использоваться для установления градиента трех альфа (прозрачности) значений для каждой частицы данного типа.

[Сигнатура и параметры part_type_alpha3](../API/Drawing.md#part_type_alpha3)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_alpha3.htm)

<a id="p-e819794c8335"></a>

## part_type_blend

Эта функция может быть выбрана при помощи режима смеси присадок (true) или без (false).

[Сигнатура и параметры part_type_blend](../API/Drawing.md#part_type_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_blend.htm)

<a id="p-0d625655366d"></a>

## part_type_clear

Эта функция "устраняет" тип частиц, возвращая все значения по каждому виду свойств (жизнь, цвет, альфа, ориентация и т.д.) в их по умолчанию.

[Сигнатура и параметры part_type_clear](../API/Drawing.md#part_type_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_clear.htm)

<a id="p-fb8cca6a31aa"></a>

## part_type_colour1

Эта функция определяет цвет вновь созданных частиц данного типа как единый цвет на общую продолжительность жизни каждой отдельной частицы.

[Сигнатура и параметры part_type_colour1](../API/Drawing.md#part_type_colour1)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour1.htm)

<a id="p-f190b26a9af7"></a>

## part_type_colour2

Эта функция устанавливает два градиента цвета для каждой недавно созданной частицы данного типа.

[Сигнатура и параметры part_type_colour2](../API/Drawing.md#part_type_colour2)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour2.htm)

<a id="p-9f93a2e7d170"></a>

## part_type_colour3

Эта функция устанавливает три цветовых градиента для каждой недавно созданной частицы данного типа.

[Сигнатура и параметры part_type_colour3](../API/Drawing.md#part_type_colour3)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour3.htm)

<a id="p-ad0e566050e6"></a>

## part_type_colour_hsv

Эта функция устанавливает оттенок, насыщение и диапазон значений для всех вновь созданных частиц данного типа.

[Сигнатура и параметры part_type_colour_hsv](../API/Drawing.md#part_type_colour_hsv)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_hsv.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_hsv.htm)

<a id="p-0c47d44d6b02"></a>

## part_type_colour_mix

Эта функция определяет цвет вновь созданных частиц данного типа как случайную смесь двух цветов.

[Сигнатура и параметры part_type_colour_mix](../API/Drawing.md#part_type_colour_mix)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_mix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_mix.htm)

<a id="p-f8127f9acd31"></a>

## part_type_colour_rgb

Эта функция определяет сочетание красных, зеленых и синих цветов для всех вновь созданных частиц данного типа.

[Сигнатура и параметры part_type_colour_rgb](../API/Drawing.md#part_type_colour_rgb)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_rgb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_colour_rgb.htm)

<a id="p-154ed37f682c"></a>

## part_type_create

Эта функция создает новый тип частиц.

[Сигнатура и параметры part_type_create](../API/Drawing.md#part_type_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_create.htm)

<a id="p-598def3d423d"></a>

## part_type_death

Эта функция может использоваться для того, чтобы ваша частица разрывалась еще раз в конце срока службы.

[Сигнатура и параметры part_type_death](../API/Drawing.md#part_type_death)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_death.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_death.htm)

<a id="p-ae039cd9c892"></a>

## part_type_destroy

Эта функция удаляет указанный тип частиц из игры.

[Сигнатура и параметры part_type_destroy](../API/Drawing.md#part_type_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_destroy.htm)

<a id="p-66e6cb11962d"></a>

## part_type_direction

Эта функция используется для определения направления частицы при ее создании и может также использоваться для увеличения или уменьшения направления частицы в течение всего срока ее существования. Минимальные и максимальные значения по умолчанию при 0, что означает, что частица будет двигаться вправо без изменений, но эти значения могут быть изменены для ограничения направления движения в соответствии со стандартным направлением GameMaker: 0 - вправо, 90 - вверх, 180 - влево и 270 - вниз.

[Сигнатура и параметры part_type_direction](../API/Drawing.md#part_type_direction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_direction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_direction.htm)

<a id="p-4fb349907e36"></a>

## part_type_exists

Эта функция проверяет, существует ли данный тип частиц в игре или нет.

[Сигнатура и параметры part_type_exists](../API/Drawing.md#part_type_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_exists.htm)

<a id="p-e5bac7caa136"></a>

## part_type_gravity

Эта функция определяет гравитация, которая влияет на каждую частицу данного типа, создаваемого.

[Сигнатура и параметры part_type_gravity](../API/Drawing.md#part_type_gravity)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_gravity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_gravity.htm)

<a id="p-db50bd4a9f02"></a>

## part_type_life

Это функция, которая регулирует продолжительность каждого отдельного частицы указанного типа, остающегося на экране. Как и в случае с другими функциями частиц, вы обеспечиваете минимальное и максимальное значение (в ступенчатом режиме), и каждая продолжительность жизни частиц будет случайным числом шагов из указанного диапазона.

[Сигнатура и параметры part_type_life](../API/Drawing.md#part_type_life)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_life.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_life.htm)

<a id="p-c5fbac385c1a"></a>

## part_type_orientation

Эта функция определяет ориентацию изображения частиц при его создании и может также использоваться для увеличения или уменьшения ориентации частиц в течение всего их срока службы.

[Сигнатура и параметры part_type_orientation](../API/Drawing.md#part_type_orientation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_orientation.htm)

<a id="p-ab5db77bd716"></a>

## part_type_scale

Эта функция устанавливает горизонтальную и вертикальную шкалу частиц до любых других изменений размера. Она работает над соотношением размера спрайта, так что значение 1 (по умолчанию) равно 1:1, а это означает, что 0,5 будет наполовину и 2 в два раза.

[Сигнатура и параметры part_type_scale](../API/Drawing.md#part_type_scale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_scale.htm)

<a id="p-77a4ab0fdb5e"></a>

## part_type_shape

С помощью функции можно установить форму спрайта изображения для типа частиц.

[Сигнатура и параметры part_type_shape](../API/Drawing.md#part_type_shape)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_shape.htm)

<a id="p-cf30bb1f4134"></a>

## part_type_size

Эта функция используется для определения размера частицы при ее создании и может также использоваться для увеличения или уменьшения размера частиц в течение всего срока их существования. Минимальные и максимальные значения размера по умолчанию на уровне 1 (означают, что размер является тем же коэффициентом, что и базовая частица после установления шкалы part_type_scale()), и если они установлены с одинаковым значением, то первоначальный размер для всех частиц будет одинаковым, однако при установлении различных значений каждая частица будет начинаться с случайного размера в пределах диапазона, например, если у вас есть минимум 0,5 и максимум 2, то все частицы будут создаваться с размером от половины до удвоения базовой шкалы.

[Сигнатура и параметры part_type_size](../API/Drawing.md#part_type_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size.htm)

<a id="p-fd4a08c03e72"></a>

## part_type_size_x

Эта функция определяет диапазон для начального размера данного типа частиц на оси Х и для изменения его характеристик в течение всего срока службы.

[Сигнатура и параметры part_type_size_x](../API/Drawing.md#part_type_size_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_x.htm)

<a id="p-2b499b3c1613"></a>

## part_type_size_y

Эта функция устанавливает диапазон для начального размера данного типа частиц на оси Y и для изменения его характеристик в течение всего срока службы.

[Сигнатура и параметры part_type_size_y](../API/Drawing.md#part_type_size_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_size_y.htm)

<a id="p-5bb0a3735b7e"></a>

## part_type_speed

Эта функция используется для определения скорости движения частиц при ее создании и может также использоваться для увеличения или снижения скорости частиц в течение всего срока их существования. Минимальное и максимальное значения скорости по умолчанию на уровне 1, что означает, что частица будет перемещать по 1 пикселя на каждой ступеньке, и если они установлены на одинаковом уровне, то первоначальная скорость для всех частиц будет одинаковой, однако при установлении различных значений каждая частица начнет работать с произвольной скорости, исходя из данного диапазона.

[Сигнатура и параметры part_type_speed](../API/Drawing.md#part_type_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_speed.htm)

<a id="p-0b014b583c31"></a>

## part_type_sprite

Эта функция устанавливает тип частиц для использования запатентованного изображения из игровых активов.

[Сигнатура и параметры part_type_sprite](../API/Drawing.md#part_type_sprite)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_sprite.htm)

<a id="p-a94aea5b1e30"></a>

## part_type_step

Эта функция может использоваться для того, чтобы ваш тип частиц подавался по одному типу до конца срока службы. Вы можете установить отрицательное значение для числа шагов и частица будет выбрасываться в произвольном интервале, основанном на этом, так что, например, значение -3 будет иметь вероятность выделения частиц по каждому шагу 1:3.

[Сигнатура и параметры part_type_step](../API/Drawing.md#part_type_step)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_step.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_step.htm)

<a id="p-d57aacfddaf9"></a>

## part_type_subimage

Эта функция устанавливает анимационные рамки (или рамы) для использования для данного типа частиц, если она использует специальный набор изображений с помощью part_type_sprite.

[Сигнатура и параметры part_type_subimage](../API/Drawing.md#part_type_subimage)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_subimage.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particle_Types/part_type_subimage.htm)

<a id="p-dc14061c93f5"></a>

## Particles

Для сложных вещей в GameMaker вы обычно имеете объект и создаёте объектные примеры этого объекта вокруг комнаты. Однако для графических эффектов это может быть дорого, поскольку каждый экземпляр объекта имеет "стоимость" при обработке из-за переменных, которые он содержит, и кода, который он имеет в различных событиях.

Разделы страницы — Using Particles, Basic Setup, Built-in Effects, Usage Notes, Function Reference, Asset Info, Creating Assets, Simple Effects, Particle Systems, Particle Types, Particle Emitters.

Частицы представляют собой графические ресурсы, имеющие определенные свойства, определяемые в системе частиц.

Базовая схема системы частиц в коде состоит из трех этапов, а третий шаг является факультативным в зависимости от того, как вы хотите создать ваш эффект частиц:

Самый простой способ создать частицы в вашей игре с GameMaker - это использовать встроенный механизм эффекта.

Если вы предпочитаете более визуальный подход к созданию частиц и не нуждаетесь в обширной функциональности, которую предлагает GML Code, вы также можете создать Pinter System Asset с помощью редактора Pritern System. Кроме того, вы можете создать GML Code для него с помощью копирования GML редактора на Clipboard.

TIP Базовый справочник по дизайну и созданию частиц для ваших игр (используя GML Code или GML Visual) см. Guide to Use Parmines.

ПРИМЕЧАНИЕ Эти функции позволяют получить информацию об активах системы частиц, созданных редактором системы частиц.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/Particles.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/Particles.htm)

<a id="p-444b8a120160"></a>

## effect_clear

Эта функция очищает все частицы, которые в настоящее время видны в помещении, которое было сделано с использованием функций effect_create_*.

[Сигнатура и параметры effect_clear](../API/Drawing.md#effect_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_clear.htm)

<a id="p-bffe859eaf12"></a>

## effect_create_above

Эта функция создает простой эффект, прежде всего объектные примеры вашей комнаты (он фактически создан на глубине -150000).

[Сигнатура и параметры effect_create_above](../API/Drawing.md#effect_create_above)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_above.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_above.htm)

<a id="p-cd52f62687a1"></a>

## effect_create_below

Эта функция создает простой эффект под всеми предметными примерами вашей комнаты (она фактически создана на глубине 50).

[Сигнатура и параметры effect_create_below](../API/Drawing.md#effect_create_below)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_below.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_below.htm)

<a id="p-f2ec6cca7e5a"></a>

## effect_create_depth

Эта функция создает простой эффект частиц на данной глубине.

[Сигнатура и параметры effect_create_depth](../API/Drawing.md#effect_create_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_depth.htm)

<a id="p-bac19403d71d"></a>

## effect_create_layer

Эта функция создает простой эффект частиц на данном слое.

[Сигнатура и параметры effect_create_layer](../API/Drawing.md#effect_create_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/effect_create_layer.htm)

<a id="p-0d7fa212f8ef"></a>

## particle_add

Эта функция добавляет новый актив системы частиц из данной информации struct и возвращает его.

[Сигнатура и параметры particle_add](../API/Drawing.md#particle_add)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_add.htm)

<a id="p-522662f1f85e"></a>

## particle_delete

Эта функция удаляет актив системы частиц, освобождая используемую ею память.

[Сигнатура и параметры particle_delete](../API/Drawing.md#particle_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_delete.htm)

<a id="p-0be975e63739"></a>

## particle_exists

Эта функция возвращает, существует ли актив системы частиц с указанным индексом.

[Сигнатура и параметры particle_exists](../API/Drawing.md#particle_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_exists.htm)

<a id="p-9a11832b0085"></a>

## particle_get_info

Эта функция возвращает struct с информацией об активе системы частиц, созданном с помощью редактора системы частиц. Она также может возвращать информацию об объекте системы частиц.

[Сигнатура и параметры particle_get_info](../API/Drawing.md#particle_get_info)

Разделы страницы — Particle System Info, Particle Emitter Info, Particle Type Info.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| ps_mode_stream | — | Излучатель частиц непрерывно выделяет определенное количество частиц (см. part_emitter_stream) |
| ps_mode_burst | — | Излучатель частиц излучает один разрыв указанного количества частиц (см. part_emitter_burst) |
| partsys | Particle System Asset or Particle System Instance | Для получения информации от актива или объекта системы частиц |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Particles/particle_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Particles/particle_get_info.htm)

<a id="p-92a6b6029508"></a>

## Primitives And Vertex Formats

Примитивная — это рисунок, выполненный с помощью точек для определения того, что показано на экране. Они могут состоять из отдельных точек, линий или треугольников и могут быть окрашены, иметь альфа-смесь и даже получить текстур, что означает, что они могут использоваться для создания очень интересных эффектов в ваших 2D и 3D играх!

Разделы страницы — Creating Primitives, Primitive Functions, Vertex Buffers, Texture Coordinates, Function Reference, Primitives, Vertex Formats.

Точками примитивного состояния являются вершины (singlar certex) и хранятся данные об их положении, цвете, текстуре и, возможно, другой информации.

Например, вы можете создать прямоугольник с использованием двух примитивных треугольников, затем структурировать его с помощью изображения флага и в Draw случае объекта иметь этот флаг "волна" в ветру и искажать спринтное изображение, которое вы использовали, просто изменяя точки, образующие примитивную.

GameMaker предлагает два способа рисовать и создавать примитивные организмы:

Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.

ПРИМЕЧАНИЕ См. передачу данных между Бафферами для получения более подробной информации о том, как передавать данные между двумя типами буферов.

ПРИМЕЧАНИЕ: Более подробную информацию о том, как работать с буферами вершин, см. в Руководстве по примитивам и вертексу.

ПРИМЕЧАНИЕ Вы можете использовать функции sprite_get_uvs, font_get_uvs и tileset_get_uvs для получения диапазона ультрафиолетового излучения конкретного актива на странице текстуры.

Примитивные, которые вы строите, должны следовать формату, который вы установили с помощью функций Vertex Формата, так что если вы определили формат вершины с только данными о положении, то нет никакой точки, которая создавала бы ваши примитивные данные о цвете. Вы должны отметить, что порядок, в котором вы добавляете свойства к примитивным, которые вы строите, определяется по порядку, в котором вы добавляете эти свойства при создании формата вершины, так что если вы определили формат вектора с координатами порядка, цвета и текстуры, вы должны добавить эти свойства к примитивному, построенному в том же порядке, иначе вы получите ошибки.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/Primitives_And_Vertex_Formats.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/Primitives_And_Vertex_Formats.htm)

<a id="p-664161c3b0e1"></a>

## draw_primitive_begin

Эта функция начинает рисовать примитивную из данного типа (это должно быть названо прежде, чем вы сможете определить любые примитивные).

[Сигнатура и параметры draw_primitive_begin](../API/Drawing.md#draw_primitive_begin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin.htm)

<a id="p-304d8a9d5798"></a>

## draw_primitive_begin_texture

Эта функция начинает рисовать текстурированный примитив данного типа (это должно быть названо до того, как вы определите вершины текстурированного примитивного).

[Сигнатура и параметры draw_primitive_begin_texture](../API/Drawing.md#draw_primitive_begin_texture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_begin_texture.htm)

<a id="p-c594028f7ace"></a>

## draw_primitive_end

Эта функция заканчивается определением примитивного и эффективно нарисует его.

[Сигнатура и параметры draw_primitive_end](../API/Drawing.md#draw_primitive_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_primitive_end.htm)

<a id="p-553a3621b5b1"></a>

## draw_vertex

Эта функция определяет положение вершины для примитивного. Окончательный вид примитивного будет зависеть от выбранного типа и порядка, с которым вы добавляете вершины к нему.

[Сигнатура и параметры draw_vertex](../API/Drawing.md#draw_vertex)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex.htm)

<a id="p-492eb6170a87"></a>

## draw_vertex_colour

Эта функция определяет положение вершины для примитивного, с собственным цветом и альфа-установкой. Окончательный вид примитивного будет зависеть от выбранного для рисования типа и порядка, с которым вы добавляете вершины к нему (более подробную информацию см. draw_primitive_begin(), а вершины с различными цветами и альфами будут сливаться гладко от одного к другому.

[Сигнатура и параметры draw_vertex_colour](../API/Drawing.md#draw_vertex_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_colour.htm)

<a id="p-6bdf3a2191eb"></a>

## draw_vertex_texture

Эта функция определяет положение текстурированного вершины для примитивного. Окончательный вид примитивного будет зависеть от выбранного для рисования примитивного типа (более подробную информацию см. draw_primitive_begin), порядка, с которым вы добавляете вершины к нему, и положения начальной точки, которую вы установили для текстуры.

[Сигнатура и параметры draw_vertex_texture](../API/Drawing.md#draw_vertex_texture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture.htm)

<a id="p-9db86b3e8996"></a>

## draw_vertex_texture_colour

Эта функция определяет положение текстурированного вершины для примитивного. Окончательный вид примитивного будет зависеть от примитивного типа, выбранного для рисования (более подробную информацию см. draw_primitive_begin), порядка, с которым вы добавляете вершины к нему, положения начальных и конечных точек, которые вы даете для образца текстуры, и цвета и альфа-значений, которые вы установили.

[Сигнатура и параметры draw_vertex_texture_colour](../API/Drawing.md#draw_vertex_texture_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/draw_vertex_texture_colour.htm)

<a id="p-5bca79fb7c7f"></a>

## vertex_argb

Эта функция устанавливает значения ARGB для вершины, которая в настоящее время определяется для примитивного параметра.

[Сигнатура и параметры vertex_argb](../API/Drawing.md#vertex_argb)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_argb.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_argb.htm)

<a id="p-0880093db1c8"></a>

## vertex_begin

Эта функция начинает определение примитивного обычая.

[Сигнатура и параметры vertex_begin](../API/Drawing.md#vertex_begin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_begin.htm)

<a id="p-63cf3a7070ae"></a>

## vertex_buffer_exists

Эта функция возвращает, существует ли данный буфер вершин в памяти или нет.

[Сигнатура и параметры vertex_buffer_exists](../API/Drawing.md#vertex_buffer_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_buffer_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_buffer_exists.htm)

<a id="p-cd3832b10c09"></a>

## vertex_colour

Если ваш определенный формат вершины берет цветовое значение, вы можете использовать эту функцию, чтобы добавить эти данные к вершине, которая определяется для текущего примитивного.

[Сигнатура и параметры vertex_colour](../API/Drawing.md#vertex_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_colour.htm)

<a id="p-b7293b448fc3"></a>

## vertex_create_buffer

Эта функция создает новый буфер вершин. Это специальный буфер роста, созданный в GameMaker году, который предварительно формируется для использования при создании примитивов (например, для использования с программами GPU).

[Сигнатура и параметры vertex_create_buffer](../API/Drawing.md#vertex_create_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer.htm)

<a id="p-e41e44f2ca25"></a>

## vertex_create_buffer_ext

Эта функция создает новый буфер вершин и устанавливает его первоначальный размер в байтах.

[Сигнатура и параметры vertex_create_buffer_ext](../API/Drawing.md#vertex_create_buffer_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_ext.htm)

<a id="p-7d1e452eba77"></a>

## vertex_create_buffer_from_buffer

Эта функция создает новый буфер вершин посредством копирования данных из указанного исходного буфера.

[Сигнатура и параметры vertex_create_buffer_from_buffer](../API/Drawing.md#vertex_create_buffer_from_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer.htm)

<a id="p-3a092910f0ce"></a>

## vertex_create_buffer_from_buffer_ext

Эта функция создает новый буфер вершин, копируя данные из буфера, который указан как источник.

[Сигнатура и параметры vertex_create_buffer_from_buffer_ext](../API/Drawing.md#vertex_create_buffer_from_buffer_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_create_buffer_from_buffer_ext.htm)

<a id="p-5dc50fcbadc6"></a>

## vertex_delete_buffer

Эта функция удаляет ранее созданный буфер вершин из системной памяти, а также все вершинные данные для любых примитивных примитивов, которые она содержит.

[Сигнатура и параметры vertex_delete_buffer](../API/Drawing.md#vertex_delete_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_delete_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_delete_buffer.htm)

<a id="p-eb95b168b4ca"></a>

## vertex_end

Эта функция заканчивается созданием примитивного обычая, который начался с vertex_begin года.

[Сигнатура и параметры vertex_end](../API/Drawing.md#vertex_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_end.htm)

<a id="p-43f62eb8def3"></a>

## vertex_float1

Эта функция добавляет значение плавающей точки к данным вершины.

[Сигнатура и параметры vertex_float1](../API/Drawing.md#vertex_float1)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float1.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float1.htm)

<a id="p-538e507cad75"></a>

## vertex_float2

Эта функция добавляет два значения плавучих точек к данным вершины.

[Сигнатура и параметры vertex_float2](../API/Drawing.md#vertex_float2)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float2.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float2.htm)

<a id="p-3f773ab92480"></a>

## vertex_float3

Эта функция добавляет три значения плавучих точек к данным вершины.

[Сигнатура и параметры vertex_float3](../API/Drawing.md#vertex_float3)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float3.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float3.htm)

<a id="p-84a4d1ca8c62"></a>

## vertex_float4

Эта функция добавляет четыре значения плавучих точек к данным вершины.

[Сигнатура и параметры vertex_float4](../API/Drawing.md#vertex_float4)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float4.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_float4.htm)

<a id="p-09c12cab5662"></a>

## vertex_format_add_colour

Эта функция добавляет цветовой атрибут RGBA к создаваемому формату вершины.

[Сигнатура и параметры vertex_format_add_colour](../API/Drawing.md#vertex_format_add_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_colour.htm)

<a id="p-f4a2a75440c4"></a>

## vertex_format_add_custom

Эта функция добавляет тип данных для конкретного формата вершины в рамках нового формата вершины, который создается.

[Сигнатура и параметры vertex_format_add_custom](../API/Drawing.md#vertex_format_add_custom)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_custom.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_custom.htm)

<a id="p-c637851291a6"></a>

## vertex_format_add_normal

Эта функция добавляет обычные данные (nx, ny и nz) в рамках нового формата вершины, который создается.

[Сигнатура и параметры vertex_format_add_normal](../API/Drawing.md#vertex_format_add_normal)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_normal.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_normal.htm)

<a id="p-04b5c34b0e69"></a>

## vertex_format_add_position

Эта функция добавляет данные для 2D позиции (x и y) к создаваемому формату вершины.

[Сигнатура и параметры vertex_format_add_position](../API/Drawing.md#vertex_format_add_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position.htm)

<a id="p-ef497b6c59ab"></a>

## vertex_format_add_position_3d

Эта функция добавляет 3D данные о положении (x, y и z) к создаваемому формату вершины.

[Сигнатура и параметры vertex_format_add_position_3d](../API/Drawing.md#vertex_format_add_position_3d)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position_3d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_position_3d.htm)

<a id="p-29f48d9347d0"></a>

## vertex_format_add_texcoord

Эта функция добавляет данные о месте текстуры (u и v) в рамках нового формата вершины, который создается.

[Сигнатура и параметры vertex_format_add_texcoord](../API/Drawing.md#vertex_format_add_texcoord)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_texcoord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_add_texcoord.htm)

<a id="p-aef38f6b6507"></a>

## vertex_format_begin

Эта функция начинается с определения нового формата вершины.

[Сигнатура и параметры vertex_format_begin](../API/Drawing.md#vertex_format_begin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_begin.htm)

<a id="p-5df639449ec3"></a>

## vertex_format_delete

Эта функция удаляет указанный формат вершины и должна быть названа, когда вы закончите с использованием любого созданного формата вершины.

[Сигнатура и параметры vertex_format_delete](../API/Drawing.md#vertex_format_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_delete.htm)

<a id="p-43a47e4581ce"></a>

## vertex_format_end

Эта функция заканчивает формат вершины, который был начат с vertex_format_begin и возвращает его.

[Сигнатура и параметры vertex_format_end](../API/Drawing.md#vertex_format_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_end.htm)

<a id="p-2b9d111cfb6f"></a>

## vertex_format_exists

Эта функция возвращает, существует ли данный формат вершины в памяти или нет.

[Сигнатура и параметры vertex_format_exists](../API/Drawing.md#vertex_format_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_exists.htm)

<a id="p-0dac9c08e93b"></a>

## vertex_format_get_info

Эта функция возвращает struct с информацией о ранее созданном формате вершины.

[Сигнатура и параметры vertex_format_get_info](../API/Drawing.md#vertex_format_get_info)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| stride | Real | Общий размер в байтах одной вершины |
| num_elements | Real | Количество элементов (пояснения вертекса) в одной вершине |
| elements | Array | Множество элементов. |
| format | Vertex Format | Вертексный формат, возвращенный на vertex_format_end |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_format_get_info.htm)

<a id="p-e418243324bd"></a>

## vertex_freeze

Функция служит для "заморозки" буфера вершин.

[Сигнатура и параметры vertex_freeze](../API/Drawing.md#vertex_freeze)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_freeze.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_freeze.htm)

<a id="p-fb84e713c709"></a>

## vertex_get_buffer_size

Эта функция получает размер данного буфера вершин в байтах.

[Сигнатура и параметры vertex_get_buffer_size](../API/Drawing.md#vertex_get_buffer_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_buffer_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_buffer_size.htm)

<a id="p-4b5b5ad16742"></a>

## vertex_get_number

Эта функция возвращает количество вершин, определенное в данном буфере вершин.

[Сигнатура и параметры vertex_get_number](../API/Drawing.md#vertex_get_number)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_get_number.htm)

<a id="p-32f8accc1e2b"></a>

## vertex_normal

Эта функция добавляет обычные данные к вершине, которая в настоящее время определяется для примитивного обычая.

[Сигнатура и параметры vertex_normal](../API/Drawing.md#vertex_normal)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_normal.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_normal.htm)

<a id="p-36016e815beb"></a>

## vertex_position

Эта функция добавляет 2D данные о положении к вершине, которая в настоящее время определяется для примитивного обычая.

[Сигнатура и параметры vertex_position](../API/Drawing.md#vertex_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position.htm)

<a id="p-fc4e74d3b87b"></a>

## vertex_position_3d

Эта функция добавляет 3D данные о положении к вершине, которая в настоящее время определяется для примитивного обычая.

[Сигнатура и параметры vertex_position_3d](../API/Drawing.md#vertex_position_3d)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position_3d.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_position_3d.htm)

<a id="p-26b5dc843d0e"></a>

## vertex_submit

Эта функция передает содержимое буфера вершины в графический трубопровод для использования с программой GPU.

[Сигнатура и параметры vertex_submit](../API/Drawing.md#vertex_submit)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit.htm)

<a id="p-8fc97a8f1979"></a>

## vertex_submit_ext

Эта функция представляет ряд вершин в данном буфере вершин на графический трубопровод для рисования.

[Сигнатура и параметры vertex_submit_ext](../API/Drawing.md#vertex_submit_ext)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_submit_ext.htm)

<a id="p-f15c91ce1846"></a>

## vertex_texcoord

Эта функция устанавливает координаты текстуры для использования для вершины, которая в настоящее время определяется для примитивного параметра.

[Сигнатура и параметры vertex_texcoord](../API/Drawing.md#vertex_texcoord)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_texcoord.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_texcoord.htm)

<a id="p-dd9ab6b77e82"></a>

## vertex_ubyte4

Эта функция добавляет четыре неподписываемых значения байта (0-255), к данным вершины.

[Сигнатура и параметры vertex_ubyte4](../API/Drawing.md#vertex_ubyte4)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_ubyte4.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_ubyte4.htm)

<a id="p-cc598a455f65"></a>

## vertex_update_buffer_from_buffer

Эта функция обновляет содержание буфера вершин с использованием данных в данном буфере.

[Сигнатура и параметры vertex_update_buffer_from_buffer](../API/Drawing.md#vertex_update_buffer_from_buffer)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_buffer.htm)

<a id="p-b2da8f612a6c"></a>

## vertex_update_buffer_from_vertex

Эта функция обновляет содержимое буфера вершин с использованием (части) содержимого другого буфера вершин.

[Сигнатура и параметры vertex_update_buffer_from_vertex](../API/Drawing.md#vertex_update_buffer_from_vertex)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_vertex.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Primitives/vertex_update_buffer_from_vertex.htm)

<a id="p-05ea2f9caf25"></a>

## Sprites And Tiles

Даже если вы можете настроить фон в редакторе комнаты и вы можете написать спрайт для объектов, часто это не достаточно гибко для игры, которую вы делаете. Например, если у вас есть объект, который должен нарисовать меню, вы можете показать различные кнопки сперти изображения в то время, или если у вас есть игра с прокручивающимися параллаксными фонами, вы должны будете иметь возможность установить их через код объекта-контролера того или иного типа.

Вы можете присвоить спрайт к объекту, и по умолчанию GameMaker нарисует его с свойствами, которые дают различные переменные спрайта, но если вы добавите что-нибудь в Draw события, вы будете "принимать контроль" и должны сказать GameMaker точно, что рисовать.

Если вы используете формат спрайтных изображений, то существуют также дополнительные возможности для контроля за антиализационными изображениями, используемыми при рисовании (более подробную информацию об этих типах спрайтов см. в импорте небитап).

Помимо перечисленных выше функций, существуют также две специальные функции, предназначенные для использования скелетными анимациями (см.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/Sprites_And_Tiles.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/Sprites_And_Tiles.htm)

<a id="p-f93e49f0a0cf"></a>

## draw_enable_svg_aa

С помощью функции можно создать или отключить анти-ализационную (AA) для векторных изображений формата SVG. AA просто сглаживает края векторных изображений, чтобы придать им более приятный вид.

[Сигнатура и параметры draw_enable_svg_aa](../API/Drawing.md#draw_enable_svg_aa)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_svg_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_svg_aa.htm)

<a id="p-44a2aa05b6ab"></a>

## draw_enable_swf_aa

С помощью функции можно разрешить или отключить анти-ализационное (AA) для векторных изображений формата SFF. AA просто сглаживает края векторных изображений, чтобы придать им более приятный вид.

[Сигнатура и параметры draw_enable_swf_aa](../API/Drawing.md#draw_enable_swf_aa)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_swf_aa.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_enable_swf_aa.htm)

<a id="p-ce00c3ed11f0"></a>

## draw_get_svg_aa_level

Функция служит для получения уровня противоассигнующего (AA) уровня для векторных изображений формата SVG. Отчётное значение будет составлять от 0 до 1 и показывает, как будут нарисованы «смягчающие» края этих векторных изображений.

[Сигнатура и параметры draw_get_svg_aa_level](../API/Drawing.md#draw_get_svg_aa_level)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_svg_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_svg_aa_level.htm)

<a id="p-c1012d5f9dae"></a>

## draw_get_swf_aa_level

Функция служит для получения уровня противополагающего (AA) для векторных изображений формата SWF. Отчётное значение будет от 0 до 1 и покажет, как будут нарисованы «углубленные» края этих спрайтных изображений.

[Сигнатура и параметры draw_get_swf_aa_level](../API/Drawing.md#draw_get_swf_aa_level)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_swf_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_get_swf_aa_level.htm)

<a id="p-c8628763dbc8"></a>

## draw_self

Эта функция нарисует изображение спрайта, присвоенное объекту, точно так же, как оно было бы нарисовано, если бы Draw событие не содержало кода или действий, и будет отражать и изменять, что было сделано в спрайте, экземпляр объекта снимка, переменные в других событиях.

[Сигнатура и параметры draw_self](../API/Drawing.md#draw_self)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_self.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_self.htm)

<a id="p-d9fd4fdff910"></a>

## draw_set_svg_aa_level

Функция служит для определения уровня противоассигнующего (AA) для векторных изображений формата SVG. Это может быть реальное значение от 0 до 1 и будет "размягчивать" края этих векторных изображений.

[Сигнатура и параметры draw_set_svg_aa_level](../API/Drawing.md#draw_set_svg_aa_level)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_svg_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_svg_aa_level.htm)

<a id="p-52d70f73de17"></a>

## draw_set_swf_aa_level

Функция служит для определения уровня противолевых (AA) изображений в формате SWF. Это может быть реальное значение от 0 до 1 и будет "улучшать" края этих спрайтных изображений.

[Сигнатура и параметры draw_set_swf_aa_level](../API/Drawing.md#draw_set_swf_aa_level)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_swf_aa_level.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_set_swf_aa_level.htm)

<a id="p-bf48385482ad"></a>

## draw_sprite

Данная функция рисует изображение и анимацию в месте внутри комнаты игры.

[Сигнатура и параметры draw_sprite](../API/Drawing.md#draw_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite.htm)

<a id="p-ab2a3ad7025f"></a>

## draw_sprite_ext

Эта функция нарисует данное спрайтное изображение, как в функции draw_sprite, но с дополнительными опциями для изменения шкалы, смешивания, вращения и альфа изображения спрайта. Изменение этих значений никоим образом не изменяет ресурс (только как он нарисован), и вы можете использовать любые из имеющихся вариантов спрайтного объекта вместо прямых значений для всех аргументов в функции.

[Сигнатура и параметры draw_sprite_ext](../API/Drawing.md#draw_sprite_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_ext.htm)

<a id="p-f6426622e1b0"></a>

## draw_sprite_general

Эта функция сочетает функцию draw_sprite_ext() с функцией draw_sprite_part(), добавляя в некоторые дополнительные опции смеси, чтобы каждый угол конечной части изображения можно было смешивать с отдельным цветом.

[Сигнатура и параметры draw_sprite_general](../API/Drawing.md#draw_sprite_general)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_general.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_general.htm)

<a id="p-cbadb8763d13"></a>

## draw_sprite_part

Эта функция рисует часть данного спрайта в данном положении в комнате.

[Сигнатура и параметры draw_sprite_part](../API/Drawing.md#draw_sprite_part)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part.htm)

<a id="p-0ebad056cdf4"></a>

## draw_sprite_part_ext

Эта функция рисует часть данного спрайта в данном положении, следуя тем же правилам, что и в draw_sprite_part, только сейчас вы можете масштабировать часть, смешивать с ней цвет или менять ее альфа при рисовании на экране (так же, как и при рисовании рисунка спрайта с draw_sprite_ext).

[Сигнатура и параметры draw_sprite_part_ext](../API/Drawing.md#draw_sprite_part_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_part_ext.htm)

<a id="p-f07141adb677"></a>

## draw_sprite_pos

С помощью функции можно нарисовать изображение, искаженное над зоной, определенной четырьмя углами координат. Первые два аргумента - это рисунок спрайта и анимационный рамок изображения спрайта (так же, как и в функции draw_sprite()), но следующие - это те, которые определяют положение каждого из четырех углов ограничивающего коробки данного спрайта.

[Сигнатура и параметры draw_sprite_pos](../API/Drawing.md#draw_sprite_pos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_pos.htm)

<a id="p-c1195fc1876d"></a>

## draw_sprite_stretched

Эта функция просто берет спринтный ресурс изображения и растянут его над заданной шириной и высотой, чтобы он занял эту зону. Как и в draw_sprite() вы можете указать спринтное изображение и анимационную раму для рисования, затем x/y положение в комнате для рисунка спрайта, которое должно быть нарисовано на и, наконец, ширину и высоту (которые должны быть пикселями).

[Сигнатура и параметры draw_sprite_stretched](../API/Drawing.md#draw_sprite_stretched)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched.htm)

<a id="p-9349a08393d5"></a>

## draw_sprite_stretched_ext

Эта функция точно такая же, как и функция draw_sprite_stretched, с дополнительной способностью устанавливать цветовую смесь и альфа-значение для рисунка спрайта (аналогично функции draw_sprite_ext).

[Сигнатура и параметры draw_sprite_stretched_ext](../API/Drawing.md#draw_sprite_stretched_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_stretched_ext.htm)

<a id="p-73b2c39b3e9d"></a>

## draw_sprite_tiled

Эта функция будет иметь спринтное изображение и затем несколько раз наклеивать его по всему виду (или комнату, если вид не определен), начиная с координат, которые вы даете в функции. Привязка основана на ширине и высоте спрей изображения, как определено переменными спрайтного изображения объекта, осуществляющего код.

[Сигнатура и параметры draw_sprite_tiled](../API/Drawing.md#draw_sprite_tiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled.htm)

<a id="p-3bfa5c91f239"></a>

## draw_sprite_tiled_ext

Эта функция будет иметь спринтное изображение, а затем многократно наклеивать его по всему виду (или комнату, если вид не определен), начиная с координат, которые вы даете в функции, и с каждой плиткой в масштабе, цвет в смеси и с альфа, которую вы определяете (эти свойства аналогичны свойствам, используемым в draw_sprite_ext()). Эта функция предназначена только для 2D (ортографических) проекций и не будет работать правильно, когда используется 3D проекция камеры.

[Сигнатура и параметры draw_sprite_tiled_ext](../API/Drawing.md#draw_sprite_tiled_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_sprite_tiled_ext.htm)

<a id="p-90094e413156"></a>

## draw_tile

С этой функцией можно нарисовать любую плитку из набора плиток - соревнуясь с вращением, щелчками и зеркалами - установив рамку (если она анимируется) и положение внутри комнаты. Идентификатор плитки представляет собой набор плиток, установленный в IDE, а данные о плитке - это данные "bleb", которые содержат всю информацию об индексе плитки и о применяемых преобразованиях.

[Сигнатура и параметры draw_tile](../API/Drawing.md#draw_tile)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| tile_rotate | — | Используется для установки/получения вращенного бита от блёстка. |
| tile_mirror | — | Используется для установки/сделания зеркала бита из плиточных данных. |
| tile_flip | — | Используется для установки/сделания части щёлка плитки. |
| tile_index_mask | — | Особая константа, которая для "и-"инг с данными о плитках, дрожит для извлечения индекса плитки. |
| tileset | Tile Set Asset | Идентификатор набора плиток для использования |
| tiledata | Tile Data | Данные о плитках, которые следует использовать |
| frame | Real | Номер рамы для использования анимированной плитки (непо умолчанию 0 для неанамичной плитки) |
| x | Real | Положение x в помещении для рисования |
| y | Real | Положение y в комнате, чтобы рисовать в |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tile.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tile.htm)

<a id="p-91044e004f06"></a>

## draw_tilemap

Функция служит для нарисования определенной картошки в любом месте комнаты. Вы даете ID элемента плитки (который вы получаете, когда создаёте элемент плитки с использованием layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), затем указываете x/y положение для рисунка (в комнате).

[Сигнатура и параметры draw_tilemap](../API/Drawing.md#draw_tilemap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tilemap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Sprites_And_Tiles/draw_tilemap.htm)

<a id="p-e6844c610b3f"></a>

## Surfaces

В обычных рисунках GameMaker на самом деле не притягивает непосредственно к экрану, а рисует на поверхность, называемую прикладной поверхностью.

Разделы страницы — Application Surface, Custom Surfaces, Using Surfaces, Surface Rules, Depth and Stencil Buffer, Function Reference, Application Surface Event Order.

Эта поверхность является в основном пустой "канвами", которые можно манипулировать до того, как их притягивают к экрану, когда это необходимо, и в большинстве случаев GameMaker идентификаторами для вас (хотя вы также можете манипулировать ею сами в коде для программ GPU, масштабирования и многих других вещей - дополнительные детали приводятся ниже).

Помимо поверхности приложения, вы можете также создать собственные поверхности и использовать их для создания удивительных или тонких специальных эффектов в вашей игре.

Например, вы можете использовать поверхности для "прилова" объектов, которые затем могут быть уничтожены, и таким образом вы можете создать декларативный эффект, когда изображение объекта отображается на поверхности так, как если бы оно все еще существовало, что допускает графические эффекты, такие как обломки, кровь и т.д., без каких-либо реальных накладок на обработку.

ПРИМЕЧАНИЕ Это, по-видимому, не происходит с спринтными изображениями или другими визуальными средствами (но на самом деле это происходит!), как они также хранятся в обычной памяти (RAM) и когда они удаляются из памяти текстуры (VRAM), они немедленно восстанавливаются из обычной памяти, когда игра восстанавливает фокус.

При работе с поверхностями существует возможность того, что они могут прекратить существовать в любое время из-за того, что они хранятся в памяти о текстуре. Вы должны проверять, что поверхность существует с использованием поверхности_секс, прежде чем непосредственно отсылать к ним.

ПРИМЕЧАНИЕ Единственное, что вы не можете сделать с поверхностью приложения - это освободить её. Она всегда существует, хотя идентификатор доступа к ней может измениться.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/Surfaces.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/Surfaces.htm)

<a id="p-ced90ed2c417"></a>

## application_get_position

Эта функция возвращает положение поверхности приложения в массиве с четырьмя элементами, где элементы 0 и 1 - это положение (x, y) верхнего левого угла поверхности, а элементы 2 и 3 - x и y нижнего правого угла поверхности, все из которых относительно размера дисплея или окна.

[Сигнатура и параметры application_get_position](../API/Drawing.md#application_get_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_get_position.htm)

<a id="p-f135427cd78b"></a>

## application_surface

Эта глобальная встроенная переменная может быть использована для доступа к поверхности приложения для любой из функций поверхности. Эта поверхность постоянно доступна и является местом, где игра нарисована на GameMaker.

Обычные Draw события (Draw Begin, Draw и Draw End) выводят на эту поверхность по умолчанию.

Это определяет размер камеры в игре (320 x 180) и значение шкалы разрешения (4x), что является тем, насколько большое разрешение должно быть по отношению к игре.

Размер камеры умножается на размер разрешения и применяется как размер поверхности приложения, который определяет разрешение игры.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface.htm)

<a id="p-2e04804354d6"></a>

## application_surface_draw_enable

Эта функция позволяет или отключает автоматический чертеж поверхности приложения.

[Сигнатура и параметры application_surface_draw_enable](../API/Drawing.md#application_surface_draw_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_draw_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_draw_enable.htm)

<a id="p-7b1d37d677a0"></a>

## application_surface_enable

Эта функция позволяет или отключает поверхность приложения.

[Сигнатура и параметры application_surface_enable](../API/Drawing.md#application_surface_enable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_enable.htm)

<a id="p-1d3a52bc6c99"></a>

## application_surface_is_draw_enabled

Эта функция возвращает true, если установлен рисунок поверхности приложения по умолчанию, в противном случае она возвращает false.

[Сигнатура и параметры application_surface_is_draw_enabled](../API/Drawing.md#application_surface_is_draw_enabled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_draw_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_draw_enabled.htm)

<a id="p-66f7d949afc5"></a>

## application_surface_is_enabled

Эта функция возвращает true, если для рисования используется поверхность приложения, или false, если используется буфер экрана.

[Сигнатура и параметры application_surface_is_enabled](../API/Drawing.md#application_surface_is_enabled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/application_surface_is_enabled.htm)

<a id="p-6fa1327342bd"></a>

## draw_surface

Эта функция рисует поверхность в данном положении внутри помещения, причем верхний левый угол поверхности нарисуется в указанном положении x/y.

[Сигнатура и параметры draw_surface](../API/Drawing.md#draw_surface)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface.htm)

<a id="p-52553d3f0b17"></a>

## draw_surface_ext

Эта функция нарисует указанную поверхность, как и в функции draw_surface, с дополнительными вариантами изменения шкалы, смеси, вращения и альфа-извлеченной поверхности.

[Сигнатура и параметры draw_surface_ext](../API/Drawing.md#draw_surface_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_ext.htm)

<a id="p-13876de737e9"></a>

## draw_surface_general

Эта функция сочетает функцию draw_surface_ext с функцией draw_surface_part, добавляя некоторые дополнительные варианты смеси, с тем чтобы каждый угол конечной части поверхности можно было смешивать с отдельным цветом.

[Сигнатура и параметры draw_surface_general](../API/Drawing.md#draw_surface_general)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_general.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_general.htm)

<a id="p-e714d95ab17a"></a>

## draw_surface_part

Эта функция нарисует часть поверхности в данном положении в помещении.

[Сигнатура и параметры draw_surface_part](../API/Drawing.md#draw_surface_part)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part.htm)

<a id="p-a0dcfcb9e3d2"></a>

## draw_surface_part_ext

Эта функция рисует часть выбранной поверхности в заданном положении, следуя тем же правилам, что и согласно draw_surface_part, только сейчас вы можете масштабировать эту часть, смешивать с ней цвет или менять ее альфа при рисовании на экране (так же, как и при рисовании поверхности с draw_surface_ext).

[Сигнатура и параметры draw_surface_part_ext](../API/Drawing.md#draw_surface_part_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_part_ext.htm)

<a id="p-b00f824985c5"></a>

## draw_surface_stretched

Эта функция просто берет поверхность и растянут ее над заданной шириной и высотой, чтобы она занимала площадь. Как и в draw_surface вы можете указать поверхность, а затем (x, y) положение в комнате для рисования поверхности и, наконец, ширину и высоту (которые должны быть пикселями).

[Сигнатура и параметры draw_surface_stretched](../API/Drawing.md#draw_surface_stretched)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched.htm)

<a id="p-9e23a2ffd7a6"></a>

## draw_surface_stretched_ext

Эта функция в точности аналогична функции draw_surface_stretched с дополнительной способностью устанавливать цветовую смесь и альфа-значение для поверхности, когда она нарисована (аналогично функции draw_surface_ext).

[Сигнатура и параметры draw_surface_stretched_ext](../API/Drawing.md#draw_surface_stretched_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_stretched_ext.htm)

<a id="p-d1cc555df106"></a>

## draw_surface_tiled

Эта функция берет поверхность и затем неоднократно притирает ее по всей комнате, начиная с координат, которые вы даете в функции.

[Сигнатура и параметры draw_surface_tiled](../API/Drawing.md#draw_surface_tiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled.htm)

<a id="p-3492aa64f0d0"></a>

## draw_surface_tiled_ext

Эта функция берет поверхность и затем неоднократно притирает ее по всему номеру, начиная с координат, которые вы даете в функции, и с каждой картошки, раскрашенной, смешанной и с альфа, которую вы определяете (эти свойства аналогичны тем, которые используются в draw_surface_ext).

[Сигнатура и параметры draw_surface_tiled_ext](../API/Drawing.md#draw_surface_tiled_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/draw_surface_tiled_ext.htm)

<a id="p-7e72c9dc2c3f"></a>

## surface_copy

Эта функция просто берет изображение с одной поверхности и копирует его на другую в указанном местном положении внутри этой поверхности (где верхний левый угол поверхности назначения находится в положении 0). Если поверхность назначения уже имеет информацию, то она будет переписана копией, и функция никоим образом не изменяет исходную поверхность.

[Сигнатура и параметры surface_copy](../API/Drawing.md#surface_copy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy.htm)

<a id="p-6d1dda3015df"></a>

## surface_copy_part

Эта функция просто берет изображение с одной поверхности и копирует часть его на другую в указанном местном положении внутри этой поверхности (где верхний левый угол поверхности назначения находится в положении (0, 0). Вы можете указать место х и у для копирования, а также ширину и высоту участка.

[Сигнатура и параметры surface_copy_part](../API/Drawing.md#surface_copy_part)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_copy_part.htm)

<a id="p-f5d2120c3ce8"></a>

## surface_create

Эта функция создает новую поверхность и возвращает ее.

[Сигнатура и параметры surface_create](../API/Drawing.md#surface_create)

Разделы страницы — Formats.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create.htm)

<a id="p-79859c634dc2"></a>

## surface_create_ext

Эта функция позволяет прикрепить поверхность к холсту, который уже существует на вашей веб-странице, что означает, что вы можете эффективно разделить части вашей игры для нарисования в различных местах страницы.

[Сигнатура и параметры surface_create_ext](../API/Drawing.md#surface_create_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_create_ext.htm)

<a id="p-cefae5a64cd1"></a>

## surface_depth_disable

Эта функция отключает (true) или восстанавливает (false) автоматическую глубину и строку буфера для всех поверхностей.

[Сигнатура и параметры surface_depth_disable](../API/Drawing.md#surface_depth_disable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_depth_disable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_depth_disable.htm)

<a id="p-ad5c16a2938d"></a>

## surface_exists

Эта функция проверяет наличие поверхности.

[Сигнатура и параметры surface_exists](../API/Drawing.md#surface_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_exists.htm)

<a id="p-98bbf7764945"></a>

## surface_format_is_supported

Эта функция возвращает, поддерживается ли данный формат поверхности на текущей платформе. Все форматы перечислены здесь.

[Сигнатура и параметры surface_format_is_supported](../API/Drawing.md#surface_format_is_supported)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_format_is_supported.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_format_is_supported.htm)

<a id="p-f3346bbc9615"></a>

## surface_free

Эта функция освобождает поверхность от памяти.

[Сигнатура и параметры surface_free](../API/Drawing.md#surface_free)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_free.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_free.htm)

<a id="p-d4cfbc28c3db"></a>

## surface_get_depth_disable

Эта функция проверяет возможность автоматического создания буфера глубины для поверхностей.

[Сигнатура и параметры surface_get_depth_disable](../API/Drawing.md#surface_get_depth_disable)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_depth_disable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_depth_disable.htm)

<a id="p-b21aa9e6fb4e"></a>

## surface_get_format

Эта функция возвращает формат данной поверхности. Все форматы перечислены здесь.

[Сигнатура и параметры surface_get_format](../API/Drawing.md#surface_get_format)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_format.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_format.htm)

<a id="p-970f34af53a0"></a>

## surface_get_height

Эта функция просто возвращает высоту в пикселях данной поверхности.

[Сигнатура и параметры surface_get_height](../API/Drawing.md#surface_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_height.htm)

<a id="p-1b7354665bbf"></a>

## surface_get_target

Эта функция получает поверхность, которая в настоящее время установлена как цель рисования.

[Сигнатура и параметры surface_get_target](../API/Drawing.md#surface_get_target)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target.htm)

<a id="p-816a25741890"></a>

## surface_get_target_depth

Эта функция возвращает поверхность, глубина которой в настоящее время используется для рисования. Поверхность, отличная от текущей цели рисования, может быть установлена на глубину при вызове surface_set_target.

[Сигнатура и параметры surface_get_target_depth](../API/Drawing.md#surface_get_target_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_depth.htm)

<a id="p-3306023c40dc"></a>

## surface_get_target_ext

Эта функция позволяет получить поверхность, отведенную одному из четырех мишеней, которые могут быть установлены на поверхности.

[Сигнатура и параметры surface_get_target_ext](../API/Drawing.md#surface_get_target_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_target_ext.htm)

<a id="p-b69f6f89ec2b"></a>

## surface_get_texture

Эта функция возвращает текстуру страницы текстуры поверхности. Это значение может быть использовано в других функциях рисования, в частности в общем 3D и некоторых из 2D-примитивных функций.

[Сигнатура и параметры surface_get_texture](../API/Drawing.md#surface_get_texture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture.htm)

<a id="p-a838d65803e7"></a>

## surface_get_texture_depth

Эта функция возвращает глубину текстуры данной поверхности или -1, если глубина текстуры отсутствует.

[Сигнатура и параметры surface_get_texture_depth](../API/Drawing.md#surface_get_texture_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_texture_depth.htm)

<a id="p-dd6403274400"></a>

## surface_get_width

Эта функция просто возвращает ширину в пикселях данной поверхности.

[Сигнатура и параметры surface_get_width](../API/Drawing.md#surface_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_get_width.htm)

<a id="p-d35b40abcf01"></a>

## surface_getpixel

Эта функция может использоваться для получения цвета конкретного пикселя с поверхности, используя местные координаты поверхности, где (0, 0) является верхним левым углом. Эта функция не должна использоваться очень часто, поскольку она крайне медленная и может вызвать паузу в вашей игре.

[Сигнатура и параметры surface_getpixel](../API/Drawing.md#surface_getpixel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel.htm)

<a id="p-094af3db59dd"></a>

## surface_getpixel_ext

Эта функция получает полное значение abgr 32 бит любой пикселя (ранее созданной) поверхности.

[Сигнатура и параметры surface_getpixel_ext](../API/Drawing.md#surface_getpixel_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_getpixel_ext.htm)

<a id="p-23a48b5e4052"></a>

## surface_has_depth

Эта функция возвращает, имеет ли эта поверхность буфер глубины (и по отношению к нему буфер строения, поскольку для создания буферов стерженей также необходимо создать буферы глубины).

[Сигнатура и параметры surface_has_depth](../API/Drawing.md#surface_has_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_has_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_has_depth.htm)

<a id="p-4b14a3ff3763"></a>

## surface_reset_target

Эта функция перенастраивается с текущей поверхности обратно на прежнюю цель.

[Сигнатура и параметры surface_reset_target](../API/Drawing.md#surface_reset_target)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_reset_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_reset_target.htm)

<a id="p-10dfe8e33383"></a>

## surface_resize

Эта функция перестраивает поверхность до указанных размеров (в пикселях).

[Сигнатура и параметры surface_resize](../API/Drawing.md#surface_resize)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_resize.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_resize.htm)

<a id="p-bad9d33d49d2"></a>

## surface_save

Эта функция сохранит поверхность диска с использованием имени данного файла.

[Сигнатура и параметры surface_save](../API/Drawing.md#surface_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save.htm)

<a id="p-8b3a517b2040"></a>

## surface_save_part

Эта функция сохраняет часть поверхности на диске с использованием имени данного файла.

[Сигнатура и параметры surface_save_part](../API/Drawing.md#surface_save_part)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_save_part.htm)

<a id="p-4bf5bb44835e"></a>

## surface_set_target

Эта функция устанавливает все дальнейшие рисунки на целевую поверхность, а не на экран. Таким образом вы можете сказать GameMaker, чтобы рисовать только конкретные вещи на указанную поверхность.

[Сигнатура и параметры surface_set_target](../API/Drawing.md#surface_set_target)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target.htm)

<a id="p-703dd8842acc"></a>

## surface_set_target_ext

Эта функция предназначена для использования с программой GPU Функции и устанавливает MRT (0 - 3) для местных программ GPU (OpenGL ES, OpenGL, DX9, DX11).

[Сигнатура и параметры surface_set_target_ext](../API/Drawing.md#surface_set_target_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Surfaces/surface_set_target_ext.htm)

<a id="p-039d2a7bd831"></a>

## Text

Для рисования текста в различных формах имеется ряд функций. Следует отметить, что некоторые из этих функций изменяют цвета и размеры текста при нарисовке, но при работе с HTML5 или устройствами эти функции могут замедлить игру или выглядеть плохими, поэтому, возможно, лучше иметь различные шрифтовые ресурсы, чем использовать масштабный рисунок, или иметь большие шрифтовые ресурсы, а затем нарисовать их пониженным, а не повысив.

Информацию об использовании шрифтов и о параметрах SDF см. в Fonts.

Ниже приводятся функции для установки шрифта, который будет использоваться при рисовании, а также для определения местоположения текста при нарисовке:

Эти функции могут использоваться для нарисовки текста на экране либо просто, либо с трансформациями и цветом:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/Text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/Text.htm)

<a id="p-3040d0d2dab8"></a>

## draw_get_font

Эта функция получит шрифт, присвоенный в настоящее время для рисования текста, или неверный идентификатор (-1), если шрифт не установлен.

[Сигнатура и параметры draw_get_font](../API/Drawing.md#draw_get_font)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_font.htm)

<a id="p-46e3c942c11e"></a>

## draw_get_halign

Эта функция используется для определения текстового руля вдоль горизонтальной оси и возвратит одну из констант, перечисленных ниже.

[Сигнатура и параметры draw_get_halign](../API/Drawing.md#draw_get_halign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_halign.htm)

<a id="p-e9a07f49a834"></a>

## draw_get_valign

Эта функция используется для определения текстового руля вдоль вертикальной оси и возвратит одну из констант, перечисленных ниже.

[Сигнатура и параметры draw_get_valign](../API/Drawing.md#draw_get_valign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_get_valign.htm)

<a id="p-53f20c6a7de1"></a>

## draw_highscore

Эта простая функция будет нарисовать текущий список внутренних высокочастотных баллов с использованием установленного шрифта, цвета и альфа-значений в указанном прямоугольнике. Вы обеспечите координаты для верхнего левого угла и нижнего правого угла прямоугольной зоны для рисования текста, а GameMaker будет заботиться об остальном, при этом интервалы и положение будут производиться автоматически.

[Сигнатура и параметры draw_highscore](../API/Drawing.md#draw_highscore)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_highscore.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_highscore.htm)

<a id="p-c03c897bbd58"></a>

## draw_set_font

Эта функция устанавливает шрифт, используемый для рисования текста.

[Сигнатура и параметры draw_set_font](../API/Drawing.md#draw_set_font)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_font.htm)

<a id="p-a940648f9b29"></a>

## draw_set_halign

Эта функция используется для приведения текста в соответствие с горизонтальной осью, и изменение горизонтального профиля приведет к изменению положения и направления, в которых будет составлен весь дополнительный текст, причем значение по умолчанию будет составлять fa_left.

[Сигнатура и параметры draw_set_halign](../API/Drawing.md#draw_set_halign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_halign.htm)

<a id="p-512efa5ed030"></a>

## draw_set_valign

Данная функция используется для согласования текста вдоль вертикальной оси, и изменение вертикального направления изменит положение и направление, в котором наносится весь дополнительный текст, при этом значение по умолчанию будет составлять fa_top.

[Сигнатура и параметры draw_set_valign](../API/Drawing.md#draw_set_valign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_set_valign.htm)

<a id="p-e88d699c40d3"></a>

## draw_text

Эта функция рисует строки в любом положении в комнате, используя текущие настройки для рисования текста.

[Сигнатура и параметры draw_text](../API/Drawing.md#draw_text)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text.htm)

<a id="p-e7eeeae17f13"></a>

## draw_text_colour

Эта функция нарисует текст таким же образом, как draw_text(), только сейчас вы можете выбрать цвета для окраски текста, а также альфа-значение, и эти новые значения будут использованы вместо цвета базового рисунка и альфа.

[Сигнатура и параметры draw_text_colour](../API/Drawing.md#draw_text_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_colour.htm)

<a id="p-a1735a0e20a8"></a>

## draw_text_ext

Эта функция рисует текст таким же образом, как draw_text(), и позволяет вам установить пространство между каждой строчкой текста - если текст занимает более одной строчки - и ограничить ширину (в пикселях) строки на строку, так что если какая-либо строка превысит это значение, GameMaker автоматически разделит текст на следующую строку в ближайшем доступном белом пространстве (если текст не имеет белых пространств, то он переполнит это максимальное значение ширины).

[Сигнатура и параметры draw_text_ext](../API/Drawing.md#draw_text_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext.htm)

<a id="p-04e6805f0354"></a>

## draw_text_ext_colour

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_ext() и draw_text_colour(), что позволяет вам определить градиентные цвета для текста, а также расстояние линии и максимальную ширину на линию вместе.

[Сигнатура и параметры draw_text_ext_colour](../API/Drawing.md#draw_text_ext_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_colour.htm)

<a id="p-6b368550ae96"></a>

## draw_text_ext_transformed

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_ext() и draw_text_transformed(), что позволяет вам масштабировать и поворачивать текст, сохраняя определенное расстояние между линией и максимальную ширину на линию.

[Сигнатура и параметры draw_text_ext_transformed](../API/Drawing.md#draw_text_ext_transformed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed.htm)

<a id="p-61d4430f679e"></a>

## draw_text_ext_transformed_colour

Эта функция представляет собой сочетание базовой функции draw_text() с функцией draw_text_ext(), draw_text_transformed() и draw_text_colour().

[Сигнатура и параметры draw_text_ext_transformed_colour](../API/Drawing.md#draw_text_ext_transformed_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_ext_transformed_colour.htm)

<a id="p-4c2969720032"></a>

## draw_text_transformed

Эта функция нарисует текст таким же образом, как draw_text(), только сейчас вы можете выбрать масштабировать текст вдоль горизонтальной или вертикальной оси (эффективно растянуть или сократить его) и также иметь GameMaker рисунок под углом (где 0 является нормальным и каждая градуса над 0 вращается текст против часовой стрелки).

[Сигнатура и параметры draw_text_transformed](../API/Drawing.md#draw_text_transformed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed.htm)

<a id="p-4fcfd9fe19f0"></a>

## draw_text_transformed_colour

Эта функция представляет собой комбинацию функции основания draw_text() с функцией draw_text_transformed() и draw_text_colour(), что позволяет вам масштабировать и поворачивать текст, а также раскрасить его с градиентным наполнением и менять значение альфа, игнорируя исходные альфа и цветовые параметры рисунка.

[Сигнатура и параметры draw_text_transformed_colour](../API/Drawing.md#draw_text_transformed_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Text/draw_text_transformed_colour.htm)

<a id="p-e3be400df2af"></a>

## Textures

Все следующие функции связаны с "текстурами", т.е. с изображениями, хранящимися в VRAM для использования в качестве спрайтных изображений или других графических элементов в вашей игре.

Разделы страницы — Function Reference, Texture Page Info, VRAM Management, Debugging, Dynamic Textures.

Для получения информации о конкретных изображениях и их месте или размерах на странице текста, а также для установления определенных элементов текстуры используются следующие функции:

Нижеследующие функции связаны с управлением VRAM, связанным с индивидуальными текстурами, а также целыми группами текстуры:

Для отладки проекта и обеспечения эффективного использования памяти текстур в первую очередь используются следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/Textures.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/Textures.htm)

<a id="p-217cda55f692"></a>

## draw_texture_flush

С помощью функции можно удалить все текстуры из видео памяти, и затем они будут перезагружены при первом использовании. Это единственный эффективный способ управления видео памятью, когда у вас есть несколько страниц текстуры для игры, и вы должны смыть текстурную память между уровнями в вашей игре и организовать графики с использованием функции текстуры группы для обеспечения минимального числа текстов.

[Сигнатура и параметры draw_texture_flush](../API/Drawing.md#draw_texture_flush)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/draw_texture_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/draw_texture_flush.htm)

<a id="p-a162725e5f28"></a>

## texture_debug_messages

Эта функция позволяет или отключает текстовые отладочные сообщения.

[Сигнатура и параметры texture_debug_messages](../API/Drawing.md#texture_debug_messages)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_debug_messages.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_debug_messages.htm)

<a id="p-816006c6b02a"></a>

## texture_flush

Эта функция может использоваться для "слива" страницы текстуры или группы страниц текстуры, т.е.: удалить их из VRAM, когда это уже не требуется. Текстура остается в RAM.

[Сигнатура и параметры texture_flush](../API/Drawing.md#texture_flush)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_flush.htm)

<a id="p-4cd1a1afcf2f"></a>

## texture_get_height

Эта функция возвращает высоту текстуры с данным идентификатором, который всегда является значением в диапазоне 0-1. Затем это может использоваться при составлении карт текстуров для моделей или примитивных элементов.

[Сигнатура и параметры texture_get_height](../API/Drawing.md#texture_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_height.htm)

<a id="p-312ecc6dd36e"></a>

## texture_get_texel_height

Эта функция возвращает высоту одного текселя с страницы текстуры используемого актива изображения.

[Сигнатура и параметры texture_get_texel_height](../API/Drawing.md#texture_get_texel_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_height.htm)

<a id="p-2e385df03dfb"></a>

## texture_get_texel_width

Эта функция возвращает ширину одного текселя с страницы текстуры используемого актива изображения.

[Сигнатура и параметры texture_get_texel_width](../API/Drawing.md#texture_get_texel_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_texel_width.htm)

<a id="p-dc246d237c61"></a>

## texture_get_uvs

Эта функция возвращает 1D массив с 4 элементами, представляющими координаты УФ-излучения для данного указателя текстуры на странице текстуры, заполняя массив следующими значениями:

[Сигнатура и параметры texture_get_uvs](../API/Drawing.md#texture_get_uvs)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_uvs.htm)

<a id="p-9e5eb64e6f82"></a>

## texture_get_width

Эта функция возвращает ширину текстуры с данным идентификатором, которое всегда является значением в диапазоне 0-1. Затем это может использоваться при составлении карт текстуров для моделей или примитивных элементов.

[Сигнатура и параметры texture_get_width](../API/Drawing.md#texture_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_get_width.htm)

<a id="p-e648fc5cf2a6"></a>

## texture_global_scale

Эта функция позволяет контролировать масштабирование текстовых страниц в загрузке из файла WAD, который является частью вашей последней игры.

[Сигнатура и параметры texture_global_scale](../API/Drawing.md#texture_global_scale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_global_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_global_scale.htm)

<a id="p-1ab1e3462e46"></a>

## texture_is_ready

Эта функция может использоваться для проверки того, не была ли разобрана и готова ли к использованию конкретная страница текстуры или же группа страниц текстры была распакована и готова к использованию.

[Сигнатура и параметры texture_is_ready](../API/Drawing.md#texture_is_ready)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_is_ready.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_is_ready.htm)

<a id="p-39a9a4cc3f76"></a>

## texture_prefetch

Эта функция может использоваться для "подготовки" страницы текстуры или группы страниц текстуры, т.е.

[Сигнатура и параметры texture_prefetch](../API/Drawing.md#texture_prefetch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_prefetch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_prefetch.htm)

<a id="p-69581c3a0247"></a>

## texture_set_stage

Эта функция установит на данном этапе "разборку" текстуры, которая будет использоваться.

[Сигнатура и параметры texture_set_stage](../API/Drawing.md#texture_set_stage)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texture_set_stage.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texture_set_stage.htm)

<a id="p-48e66e516ae6"></a>

## texturegroup_add

Эта функция добавляет новую динамическую текстовую группу к игре из данного файла (файлов) изображения и/или буфера (база), используя информацию о спрайте изображения, полученную как struct.

[Сигнатура и параметры texturegroup_add](../API/Drawing.md#texturegroup_add)

Разделы страницы — RAW Texture Format, Sprite Data Struct, Struct Format, Overriding &amp; Deletion, Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_add.htm)

<a id="p-7a5097eb38fb"></a>

## texturegroup_delete

Эта функция удаляет текстурную группу, которая ранее была создана с использованием texturegroup_add. Название, которое должно быть указано в этой функции, является тем же названием, которое было перенесено в texturegroup_add для создания Текстурной группы.

[Сигнатура и параметры texturegroup_delete](../API/Drawing.md#texturegroup_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_delete.htm)

<a id="p-4dc697a1edc8"></a>

## texturegroup_exists

Эта функция возвращает, существует ли группа текстуры с указанным именем.

[Сигнатура и параметры texturegroup_exists](../API/Drawing.md#texturegroup_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_exists.htm)

<a id="p-3f8dfb547b46"></a>

## texturegroup_get_fonts

Эта функция позволяет получить шрифтовый индекс каждого из шрифтов, отведенных для текстовых страниц в данной группе текстуры.

[Сигнатура и параметры texturegroup_get_fonts](../API/Drawing.md#texturegroup_get_fonts)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_fonts.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_fonts.htm)

<a id="p-d7ce6aece379"></a>

## texturegroup_get_names

Эта функция возвращает массив, содержащий имена всех текстовых групп, содержащихся в игре.

[Сигнатура и параметры texturegroup_get_names](../API/Drawing.md#texturegroup_get_names)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_names.htm)

<a id="p-beda41f39668"></a>

## texturegroup_get_sprites

Эта функция позволяет получить индекс спрайтного изображения каждого из спрайта, отнесенных к страницам текстуры в данной группе текстуры.

[Сигнатура и параметры texturegroup_get_sprites](../API/Drawing.md#texturegroup_get_sprites)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_sprites.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_sprites.htm)

<a id="p-97b1b725687d"></a>

## texturegroup_get_status

Эта функция возвращает статус данной динамической группы текстур. Статус будет одним из следующих постоянных:

[Сигнатура и параметры texturegroup_get_status](../API/Drawing.md#texturegroup_get_status)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_status.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_status.htm)

<a id="p-12ea79c56353"></a>

## texturegroup_get_textures

Эта функция может использоваться для извлечения текстовых ID отдельных страниц, составляющих группу текстуры.

[Сигнатура и параметры texturegroup_get_textures](../API/Drawing.md#texturegroup_get_textures)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_textures.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_textures.htm)

<a id="p-38a8c3175c2d"></a>

## texturegroup_get_tilesets

Эта функция позволяет получить индекс плитки каждого из плиток, отведенных для текстовых страниц в данной группе текстуры.

[Сигнатура и параметры texturegroup_get_tilesets](../API/Drawing.md#texturegroup_get_tilesets)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_tilesets.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_get_tilesets.htm)

<a id="p-4af11e93217b"></a>

## texturegroup_load

Эта функция используется для загрузки динамической текстурной группы с диска в RAM.

[Сигнатура и параметры texturegroup_load](../API/Drawing.md#texturegroup_load)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_load.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_load.htm)

<a id="p-52aff7a3be19"></a>

## texturegroup_set_mode

Эта функция позволяет вам установить три вещи:

[Сигнатура и параметры texturegroup_set_mode](../API/Drawing.md#texturegroup_set_mode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_set_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_set_mode.htm)

<a id="p-92576e3564ee"></a>

## texturegroup_unload

Эта функция используется для загрузки загруженной динамической текстурной группы с памяти обратно на диск в оригинальном сжатом виде.

[Сигнатура и параметры texturegroup_unload](../API/Drawing.md#texturegroup_unload)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_unload.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Textures/texturegroup_unload.htm)

<a id="p-26e976533e67"></a>

## Video Playback

Следуйте этим шагам, чтобы загрузить видео в режиме работы и сыграть их:

Разделы страницы — How to play videos?, Video Codecs &amp; Licensing, Audio Limitations, Formats, Functions, Async Callbacks.

GameMaker не отправляется с какими-либо кодами, и использует коды, присутствующие на платформе, на которой работает игра.

Использование определенных форматов может потребовать от вас уплаты лицензионных сборов в зависимости от лицензии на соответствующую игровую игру и доходов, и в этом случае разработчик будет нести юридическую ответственность за любые сборы, которые должны быть выплачены владельцам кодека.

Следует отметить, что видеоформаты (например, .mp4, .avi, .mkv и т.д.) представляют собой просто контейнеры, которые обмывают видео- и аудиотоки, причем оба они могут кодироваться отдельно и могут требовать отдельных лицензий.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/Videos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/Videos.htm)

<a id="p-9c7f3b6b2e9c"></a>

## YUV Videos

Платформа, использующая цветный формат YUV для видео, требует дополнительных шагов для рисования этих видео. Это предполагает использование GPU программы для рисования двух поверхностей на примитивном квадрате.

Разделы страницы — YUV Shader, Get Sampler, Draw Video.

Прочитай первую страницу video_draw() для информации о том, какие данные эта функция возвращает для видео YUV, а затем прочитай ниже инструкции об использовании этих данных для построения видео.

Create актив программы GPU в вашем проекте и заменить его код программы Fragment GPU (.fsh) следующим:

В Create случае вашего объекта, найдите идентификатор образца параметра программы v_chroma GPU, только если видео YUV:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/YUV_Videos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/YUV_Videos.htm)

<a id="p-4311627ca053"></a>

## video_close

Эта функция закрывает видео файл, который в настоящее время загружен. Убедитесь, что он звонит только после вызова video_open(), иначе он ничего не сделает.

[Сигнатура и параметры video_close](../API/Drawing.md#video_close)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_close.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_close.htm)

<a id="p-1ef2d4fedf5f"></a>

## video_draw

Эта функция выводит текущую рамку открытого видео на поверхность (или две поверхности). Она возвращает поверхность (поверхности) в рамках своего обратного массива, который можно нарисовать вручную.

[Сигнатура и параметры video_draw](../API/Drawing.md#video_draw)

Разделы страницы — Return Data, RGBA Videos, YUV Videos.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_draw.htm)

<a id="p-4cb6e4bf8fbd"></a>

## video_enable_loop

Данная функция позволяет или отключает петлю для текущего загруженного видео. Введите аргумент в true для обеспечения петли и false для отключения.

[Сигнатура и параметры video_enable_loop](../API/Drawing.md#video_enable_loop)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_enable_loop.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_enable_loop.htm)

<a id="p-ff23e9f4594f"></a>

## video_get_duration

Эта функция возвращает продолжительность загруженного видео в миллисекунды.

[Сигнатура и параметры video_get_duration](../API/Drawing.md#video_get_duration)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_duration.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_duration.htm)

<a id="p-5d3601eb489d"></a>

## video_get_format

Эта функция возвращает цветный формат загруженного видео. Это может быть любая из следующих констант:

[Сигнатура и параметры video_get_format](../API/Drawing.md#video_get_format)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_format.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_format.htm)

<a id="p-7056d23d88cb"></a>

## video_get_position

Эта функция возвращает текущее положение загруженного видео в миллисекунды. Это указывает на то, сколько видео было проиграно за всю его продолжительность.

[Сигнатура и параметры video_get_position](../API/Drawing.md#video_get_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_position.htm)

<a id="p-3ca159dce79e"></a>

## video_get_status

Эта функция возвращает статус загруженного видео. Статус может быть любой из следующих постоянных:

[Сигнатура и параметры video_get_status](../API/Drawing.md#video_get_status)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_status.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_status.htm)

<a id="p-b5a42ec52344"></a>

## video_get_volume

Эта функция возвращает объем загруженного видео, которое является значением между 0 и 1. Вы можете изменить объем загруженного видео с помощью video_set_volume().

[Сигнатура и параметры video_get_volume](../API/Drawing.md#video_get_volume)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_get_volume.htm)

<a id="p-4f6947b67a86"></a>

## video_is_looping

Данная функция возвращает, установлено ли загруженное видео в петлю (true) или нет (false). Вы можете установить видео для петли по вызову video_enable_loop().

[Сигнатура и параметры video_is_looping](../API/Drawing.md#video_is_looping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_is_looping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_is_looping.htm)

<a id="p-79f6a64095cb"></a>

## video_open

Эта функция открывает видео файл с помощью указанного пути. Путь может относиться к файлу в Включённых файлах вашего проекта, файлу, который присутствует на устройстве пользователя, URL для загрузки файла из Интернета (который может не работать на всех платформах) или к ограниченному объекту для отображения видеокамеры как видео (только поддерживается GX.games).

[Сигнатура и параметры video_open](../API/Drawing.md#video_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_open.htm)

<a id="p-d8e2cc2117da"></a>

## video_pause

Эта функция останавливается на видео файле, который сейчас загружен. Вы можете возобновить его звонком video_resume() в любое время после этой функции.

[Сигнатура и параметры video_pause](../API/Drawing.md#video_pause)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_pause.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_pause.htm)

<a id="p-a31d4e2f8da2"></a>

## video_resume

Эта функция возобновляет видео файл, который в настоящее время загружен. Он должен был быть приостановлен на video_pause() перед вызовом этой функции.

[Сигнатура и параметры video_resume](../API/Drawing.md#video_resume)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_resume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_resume.htm)

<a id="p-ab791dd6b61d"></a>

## video_seek_to

Эта функция позволяет вам искать заданное положение в загруженном видео. Вы указываете значение времени, которое нужно искать в миллисекундах.

[Сигнатура и параметры video_seek_to](../API/Drawing.md#video_seek_to)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_seek_to.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_seek_to.htm)

<a id="p-f28b96ee8a75"></a>

## video_set_volume

Эта функция изменяет звуковой объем видео, который в настоящее время загружается. Она принимает значение от 0 до 1, где 0 - тишина и 1 - максимальный объем.

[Сигнатура и параметры video_set_volume](../API/Drawing.md#video_set_volume)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/Videos/video_set_volume.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/Videos/video_set_volume.htm)

<a id="p-353c5fedca63"></a>

## draw_clear_depth

Эта функция очищает буфер глубины течения, доставляя цель к заданному значению глубины, которое может быть значением от 0 до 1.

[Сигнатура и параметры draw_clear_depth](../API/Drawing.md#draw_clear_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_clear_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_clear_depth.htm)

<a id="p-85f5cdfe78ea"></a>

## draw_clear_ext

Эта функция очищает текущую цель вместе с глубиной и буферами стенки.

[Сигнатура и параметры draw_clear_ext](../API/Drawing.md#draw_clear_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_clear_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_clear_ext.htm)

<a id="p-e297f1aa08e6"></a>

## draw_clear_stencil

Эта функция очищает буфер строения текущего доведения цели до указанного значения строения, целого значения от 0 до 255.

[Сигнатура и параметры draw_clear_stencil](../API/Drawing.md#draw_clear_stencil)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_clear_stencil.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_clear_stencil.htm)

<a id="p-21f648104cc0"></a>

## draw_enable_drawevent

С помощью функции можно использовать (true) или отключить (false) Draw события для всех объектов в игре, что дает вам контроль над тем, как и когда нарисованы вещи, что полезно, если вы хотите применить метод "фрейм-пропуск". Заметьте, что это не просто предотвращает случайный рисунок на экране, оно подавляет их Draw события, что полностью означает, что нужно проявлять осторожность, поскольку любая логика игры, которая присутствует в этих событиях, тоже не будет запущена.

[Сигнатура и параметры draw_enable_drawevent](../API/Drawing.md#draw_enable_drawevent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_enable_drawevent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_enable_drawevent.htm)

<a id="p-4b30f168ba03"></a>

## draw_flush

Эта функция смывает весь трубопровод.

[Сигнатура и параметры draw_flush](../API/Drawing.md#draw_flush)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/draw_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/draw_flush.htm)
