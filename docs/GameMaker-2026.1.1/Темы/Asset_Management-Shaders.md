# Asset Management / Shaders

[Все разделы](../Темы.md)

<a id="p-140bed3c68f6"></a>

## Built-In Shader Constants

Помимо функций и констант программы GPU, определенных в справочных страницах OpenGL ES Shading Language (GLSL ES), есть также ряд встроенных постоянных программ GPU, которые доступны вам, но уникальны для GameMaker.

Разделы страницы — Constants, Uniforms.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| MATRIX_VIEW | — | Этот индекс массива поддерживает индекс в текущей матрице обзора. |
| MATRIX_PROJECTION | — | Этот индекс массива поддерживает индекс в текущей таблице прогнозов. |
| MATRIX_WORLD | — | Этот индекс массива содержит индекс в текущей мировой матрице. |
| MATRIX_WORLD_VIEW | — | Этот индекс массива содержит индекс к результату мира и матрицы просмотра, умноженные вместе. |
| MATRIX_WORLD_VIEW_PROJECTION | — | Этот индекс массива содержит индекс к результату мира, умноженные вместе матрицы просмотра и прогнозирования. |
| MATRICES_MAX | — | Размер матрицы (gm_Matrices) в программе вершины GPU. |
| MAX_VS_LIGHTS | — | Максимальное число точек и указателей поворота, имеющихся в программе GPU вершины. |

В таблицах ниже указаны имена:

Нижеследующие константы (т.е. определения) могут использоваться в качестве индексов массива при использовании массива программ GPU, единообразного gm_Matrices:

Имеются также следующие постоянные данные:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/Shader_Constants.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/Shader_Constants.htm)

<a id="p-998f1a793e07"></a>

## Shaders

Программы GPU являются невероятно мощным инструментом для манипулирования тем, что и как вещи передаются на экран с помощью графической карты. Поскольку эти крошечные программы на самом деле работают на карте графики, это означает, что они чрезвычайно быстро обрабатываются, высвобождая ценные циклы процессора для большей логики игры.

Разделы страницы — Using Shaders, Uniforms, Shader Compilation, Compile Macros, Various, Built-in Functions, Uniforms and Constants, Precision, Function Reference.

Для создания программы GPU вам нужно будет написать как программу Vertex GPU, так и программу Fragment GPU (также известна как программа Pixel GPU) с использованием редактора программы GPU, и даже если (например), вы хотите изменить позиции вершины для нарисованного примера объекта, или если вы только хотите изменить цветовые значения для пикселей, вам все равно понадобятся обе программы для полной программы GPU для работы.

Обратите внимание, что программы GPU не позволяют вам изменять значение любых переменных, которые вы передаете в них, и поэтому они будут называться GPU константами программ (или форменной формой) во всей документации, которая относится к ним.

По умолчанию язык программы GPU - GLSL ES.

TIP Если вы новичок в программах GPU или хотите более полное руководство для создания и использования их в GameMaker, смотрите Guide to Use GPS программы.

Примечание программы GPU, как и все, что связано с рисованием, могут использоваться только в Draw событиях. Следует также отметить, что если вы пытаетесь использовать цветовое значение в программе GPU и объект не имеет текстуры, то результаты окажутся черными.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/Shaders.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/Shaders.htm)

<a id="p-8bdc2b4266ba"></a>

## shader_current

Эта функция возвращает идентификатор программы GPU, используемый в настоящее время для воспроизведения, или неверный идентификатор (-1), если программа GPU не используется.

[Сигнатура и параметры shader_current](../API/Asset_Management-Shaders.md#shader_current)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_current.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_current.htm)

<a id="p-1a1b5d1dbecd"></a>

## shader_enable_corner_id

Эта функция позволяет использовать угловые идентификаторы в программах GPU.

[Сигнатура и параметры shader_enable_corner_id](../API/Asset_Management-Shaders.md#shader_enable_corner_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_enable_corner_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_enable_corner_id.htm)

<a id="p-3e7829c50043"></a>

## shader_get_name

С помощью функции можно получить имя ресурса программы GPU. Вы предоставляете идентификатор программы GPU для получения имени, и функция возвращает имя ресурса как строку.

[Сигнатура и параметры shader_get_name](../API/Asset_Management-Shaders.md#shader_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_name.htm)

<a id="p-c52dc0685cdd"></a>

## shader_get_sampler_index

Эта функция получает идентификатор образца программы GPU с указанным именем.

[Сигнатура и параметры shader_get_sampler_index](../API/Asset_Management-Shaders.md#shader_get_sampler_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_sampler_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_sampler_index.htm)

<a id="p-a2b6053490f1"></a>

## shader_get_uniform

Эта функция получает идентификатор параметра программы GPU с указанным именем.

[Сигнатура и параметры shader_get_uniform](../API/Asset_Management-Shaders.md#shader_get_uniform)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_uniform.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_uniform.htm)

<a id="p-5ccd856e9752"></a>

## shader_is_compiled

Эта функция будет проверять программу GPU в рабочее время, чтобы убедиться, что она была успешно собрана. Если она имеет функцию возвратит true, в противном случае она возвращает false.

[Сигнатура и параметры shader_is_compiled](../API/Asset_Management-Shaders.md#shader_is_compiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_is_compiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_is_compiled.htm)

<a id="p-93e083abf965"></a>

## shader_reset

Эта функция перенастраивает программу GPU, используемую для рисования, и должна вызываться, когда вы больше не хотите использовать текущую программу GPU (нажмите с использованием shader_set()).

[Сигнатура и параметры shader_reset](../API/Asset_Management-Shaders.md#shader_reset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_reset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_reset.htm)

<a id="p-d4f5eb12f1b7"></a>

## shader_set

С помощью функции можно установить целевую цель для данной программы GPU, и все дальнейшие рисунки будут сделаны с помощью этой функции. Вы можете завершить использование программы GPU с функцией shader_reset().

[Сигнатура и параметры shader_set](../API/Asset_Management-Shaders.md#shader_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set.htm)

<a id="p-7675eb65b24e"></a>

## shader_set_uniform_f

С помощью функции можно установить значение (или значения) параметра программы GPU.

[Сигнатура и параметры shader_set_uniform_f](../API/Asset_Management-Shaders.md#shader_set_uniform_f)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f.htm)

<a id="p-9c8bd199fa49"></a>

## shader_set_uniform_f_array

С помощью функции можно установить параметр программы GPU к массиву значений плавучих точек.

[Сигнатура и параметры shader_set_uniform_f_array](../API/Asset_Management-Shaders.md#shader_set_uniform_f_array)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_array.htm)

<a id="p-1863fab0142e"></a>

## shader_set_uniform_f_buffer

С помощью функции можно установить значение параметра программы GPU для списка значений плавающей точки, которые хранятся в буфере.

[Сигнатура и параметры shader_set_uniform_f_buffer](../API/Asset_Management-Shaders.md#shader_set_uniform_f_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_buffer.htm)

<a id="p-43088021e736"></a>

## shader_set_uniform_i

Эта функция устанавливает значение (или значения) параметра программы GPU.

[Сигнатура и параметры shader_set_uniform_i](../API/Asset_Management-Shaders.md#shader_set_uniform_i)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i.htm)

<a id="p-02fcf995e481"></a>

## shader_set_uniform_i_array

Эта функция устанавливает параметр программы GPU для поддержания целого ряда значений.

[Сигнатура и параметры shader_set_uniform_i_array](../API/Asset_Management-Shaders.md#shader_set_uniform_i_array)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i_array.htm)

<a id="p-5b9e498c2bce"></a>

## shader_set_uniform_matrix

Эта функция устанавливает значение (или значения) параметра программы GPU к текущей матрице преобразования (как установлено с использованием функций матричной матрицы).

[Сигнатура и параметры shader_set_uniform_matrix](../API/Asset_Management-Shaders.md#shader_set_uniform_matrix)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix.htm)

<a id="p-a348c880fc80"></a>

## shader_set_uniform_matrix_array

Эта функция устанавливает программный параметр GPU для поддержания набора матричных значений.

[Сигнатура и параметры shader_set_uniform_matrix_array](../API/Asset_Management-Shaders.md#shader_set_uniform_matrix_array)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix_array.htm)

<a id="p-6f8f1f609746"></a>

## shaders_are_supported

Эта функция вернется, поддерживает ли нынешняя целевая платформа программы GPU, возвращая true, если это так, и false, если нет (что было бы в случае HTML5 без WebGL и старых устройств Android).

[Сигнатура и параметры shaders_are_supported](../API/Asset_Management-Shaders.md#shaders_are_supported)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shaders_are_supported.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shaders_are_supported.htm)
