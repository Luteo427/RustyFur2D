# Asset Management / Shaders

[Алфавитный указатель](../Функции.md)

## shader_current

`shader_current()` → `Asset.GMShader`

**Статус** — Pure=`true`.

Эта функция возвращает индексное ID-значение программы GPU, используемой в настоящее время для воспроизведения, или возвращает -1, если программа GPU не используется.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the index ID value of the shader currently being used for rendering, or it will return -1 if no shader is being used.

</details>

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-8bdc2b4266ba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_current.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_current.htm)

## shader_enable_corner_id

`shader_enable_corner_id(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет использовать угловые идентификаторы в программах GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить (true) или отключить (false) эту функцию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function enables the use of corner IDs in shaders.

`enable` — Enable (true) or disable (false) this function.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это не сработает при использовании буферов вершин и примитивов, поскольку данные о цвете каждой вершины обрабатываются пользователем.
- ПРИМЕЧАНИЕ Идентификационные номера углов последовательно нумеруются по часовой стрелке, начиная с 0 для левого верхнего угла.
- Он устанавливает глобальное состояние для всех используемых программ GPU, где программа GPU "крадёт" 2 бита от входных значений цвета; один от наименьшей части значения красного цвета и один от самой низкой части голубого цвета.
- Самый низкий бит синего компонента хранит самый значительный элемент, самый низкий элемент красного компонента - наименьший элемент.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-1a1b5d1dbecd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_enable_corner_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_enable_corner_id.htm)

## shader_get_name

`shader_get_name(shader)` → `String`

**Статус** — Pure=`true`.

С помощью функции можно получить имя актива программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `shader` | `Asset.GMShader` | Обязательный | Индекс программы GPU для получения имени. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the name of a shader asset.

`shader` — The index of the shader to get the name of.

</details>

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-3e7829c50043) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_name.htm)

## shader_get_sampler_index

`shader_get_sampler_index(shader, uniform)` → `Id.Sampler`

**Статус** — Pure=`true`.

Находит индекс сэмплера по имени в шейдере. Этот индекс позволяет привязать дополнительную текстуру через texture_set_stage.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `shader` | `Asset.GMShader` | Обязательный | Индекс программы GPU. |
| `uniform` | `String` | Обязательный | Пробоотборник программы GPU для получения идентификатора. |

Подсказка имён компилятора — `shader_get_sampler_index(shader,uniform_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the handle of the shader sampler with the given name.

`shader` — The index of the shader to use.

`uniform` — The shader sampler to get the handle of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Несмотря на то, что программа GPU состоит из двух секретных программ (вертекс и фрагмент), эта функция не будет проводить различия между ними и возвращать идентификатор программы GPU для отбора проб из любой из них.
- Поскольку в самой программе GPU невозможно изменить значение пробы программы GPU, вы должны установить его перед вызовом программы GPU с использованием функции texture_set_stage.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-c52dc0685cdd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_sampler_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_sampler_index.htm)

## shader_get_uniform

`shader_get_uniform(shader, uniform)` → `Id.Uniform`

**Статус** — Pure=`true`.

Возвращает идентификатор uniform-параметра указанного шейдера по имени. Имя должно соответствовать объявлению в шейдере. Этот идентификатор передают в функции семейства shader_set_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `shader` | `Asset.GMShader` | Обязательный | Индекс программы GPU. |
| `uniform` | `String` | Обязательный | Параметры программы GPU для получения идентификатора. |

Подсказка имён компилятора — `shader_get_uniform(shader,uniform_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the handle of the shader constant with the given name.

`shader` — The index of the shader to use.

`uniform` — The shader constant to get the handle of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Хотя программа GPU состоит из двух секретных программ (вертекс и фрагмент), эта функция не будет проводить различия между двумя и возвращает идентификатор программного параметра GPU из любого из них.
- Поскольку вы не можете изменить значение параметра программы GPU в самой программе GPU, вы должны установить его перед вызовом программы GPU с использованием одной из имеющихся единообразных функций.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-a2b6053490f1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_uniform.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_get_uniform.htm)

## shader_is_compiled

`shader_is_compiled(shader)` → `Bool`

**Статус** — Pure=`true`.

Проверяет результат компиляции шейдера на текущей платформе. Позволяет выбрать другой способ рисования при ошибке компиляции.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `shader` | `Asset.GMShader` | Обязательный | Проверь программу GPU. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will check a shader at runtime to make sure that it has been successfully compiled. This function should be used at the start of the game to make sure that the platform running your game has successfully compiled any shaders used.

`shader` — The shader to check.

</details>

**Особенности применения**

- Эта функция должна использоваться в начале игры, чтобы убедиться, что платформа, осуществляющая вашу игру, успешно компилировала любые используемые программы GPU (особенно на Windows, где некоторые компьютеры могут использовать DX9 с программой GPU уровня 2.0, а не в более поздней версии с использованием GPU уровня программы 3.0).
- Если ваша программа GPU не была составлена и вы вызываете shader_set, игра разрушится, так что стоит иметь какую-то проверку всякий раз, когда вы используете что-либо, кроме простых программ GLSL ES GPU.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-5ccd856e9752) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_is_compiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_is_compiled.htm)

## shader_reset

`shader_reset()` → `Undefined`

**Статус** — Pure=`false`.

Возвращает стандартный шейдер GameMaker для последующих команд рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function resets the shader used for drawing and should be called when you no longer wish to use the current shader (set using shader_set()).

</details>

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-93e083abf965) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_reset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_reset.htm)

## shader_set

`shader_set(shader)` → `Undefined`

**Статус** — Pure=`false`.

Активирует шейдер для следующих команд рисования. После отрисовки вызовите shader_reset(), чтобы следующие объекты снова рисовались штатным шейдером.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `shader` | `Asset.GMShader` | Обязательный | Индекс программы GPU. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the drawing target to the given shader and all further drawing will be done using that. You can end shader use with function shader_reset().

`shader` — The index of the shader to use.

</details>

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-d4f5eb12f1b7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set.htm)

## shader_set_uniform_f

`shader_set_uniform_f(handle, value1, [value2], [value3], [value4])` → `Undefined`

**Статус** — Pure=`false`.

Передаёт вещественные значения в uniform-параметр активного шейдера. Параметр указывается по идентификатору, полученному через shader_get_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |
| `value1` | `Real` | Обязательный | Значение плавающей точки (или значения) для настройки параметра программы GPU. |
| `value2` | `Real` | Необязательный | Значение плавающей точки (или значения) для настройки параметра программы GPU. |
| `value3` | `Real` | Необязательный | Значение плавающей точки (или значения) для настройки параметра программы GPU. |
| `value4` | `Real` | Необязательный | Значение плавающей точки (или значения) для настройки параметра программы GPU. |

Подсказка имён компилятора — `shader_set_uniform_f(uniform_id,val,....)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value (or values) of a shader constant. You must previously have gotten the "handle" of the constant using the function shader_get_uniform(), and you will have to know what type of constant it is to pass the correct number of floating point values through to it, i.e.: if you have a vec2 you will need to pass two values to the function.

`handle` — The handle of the shader constant to set.

`value1` — The floating point value (or values) to set the shader constant to.

`value2` — The floating point value (or values) to set the shader constant to.

`value3` — The floating point value (or values) to set the shader constant to.

`value4` — The floating point value (or values) to set the shader constant to.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Вы, должно быть, уже получили "идентификатор" константы, используя функцию shader_get_uniform, и вы должны знать, какой тип константы он должен передавать правильное число значений плавучих точек до него, т.е. если у вас есть Vec2, вам нужно передать два значения функции.
- Исключение из вышеуказанного правила касается 32-битных значений цвета.
- Заметьте также, что если вы хотите сделать сжатые нормальные и т.д. с использованием 4-байтного цвета, то вам также придется использовать тот же формат in_Colour, что и выше.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-7675eb65b24e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f.htm)

## shader_set_uniform_f_array

`shader_set_uniform_f_array(handle, array)` → `Undefined`

**Статус** — Pure=`false`.

Передаёт вещественные значения из массива в uniform-параметр активного шейдера. Параметр указывается по идентификатору, полученному через shader_get_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |
| `array` | `Array` | Обязательный | Ранее первоначальное множество значений в плавучих точках. |

Подсказка имён компилятора — `shader_set_uniform_f_array(uniform_id,array)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set a shader constant to hold an array of values. You must previously have gotten the "handle" of the constant using the function shader_get_uniform(), and you will have to have previously initialised the array.

`handle` — The handle of the shader constant to set.

`array` — A previously initialised array of floating point values.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Вы, должно быть, уже получили "идентификатор" константы с помощью функции shader_get_uniform, и вы должны будете предварительно инициализировать массив.
- Следует отметить, что число значений в массиве должно соответствовать общему числу значений униформы, которые вы устанавливаете: число компонентов типа данных умноженное на длину массива (в случае массивной однородности).

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-9c8bd199fa49) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_array.htm)

## shader_set_uniform_f_buffer

`shader_set_uniform_f_buffer(handle, buffer, offset, count)` → `Undefined`

**Статус** — Pure=`false`.

Передаёт вещественные значения из буфера в uniform-параметр активного шейдера. Параметр указывается по идентификатору, полученному через shader_get_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |
| `buffer` | `Id.Buffer` | Обязательный | Индекс буфера, который можно использовать. |
| `offset` | `Real` | Обязательный | Положение (в байтах) в буфере для чтения данных. |
| `count` | `Real` | Обязательный | Количество целых единиц, которые можно прочитать из буфера. |

Подсказка имён компилятора — `shader_set_uniform_f_buffer(uniform_id,buffer,offset,count)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set values of a shader constant from a buffer. You must previously have gotten the "handle" of the constant using the function shader_get_uniform(), and you will have to have previously initialised the buffer and filled it with buffer_f32 data.

`handle` — The handle of the shader constant to set.

`buffer` — The index of the buffer to use.

`offset` — The offset position (in bytes) within the buffer to read the data from.

`count` — The number of entires to read from the buffer.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Поскольку поплавки представлены в буфере с использованием типа данных buffer_f32, эта функция предполагает, что данные в диапазоне, полученном путем смещения и подсчета, будут оформлены в качестве последовательных значений этого типа.
- Следует отметить, что параметр подсчета должен соответствовать общему числу значений униформы, которые вы устанавливаете: число компонентов типа данных умножить на длину массива (в случае массивной однородности).

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-1863fab0142e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_f_buffer.htm)

## shader_set_uniform_i

`shader_set_uniform_i(handle, value1, [value2], [value3], [value4])` → `Undefined`

**Статус** — Pure=`false`.

Передаёт целочисленные значения в uniform-параметр активного шейдера. Параметр указывается по идентификатору, полученному через shader_get_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |
| `value1` | `Real` | Обязательный | Целое значение (или значения) для настройки параметра программы GPU. |
| `value2` | `Real` | Необязательный | Целое значение (или значения) для настройки параметра программы GPU. |
| `value3` | `Real` | Необязательный | Целое значение (или значения) для настройки параметра программы GPU. |
| `value4` | `Real` | Необязательный | Целое значение (или значения) для настройки параметра программы GPU. |

Подсказка имён компилятора — `shader_set_uniform_i(uniform_id,val,....)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value (or values) of a shader constant. You must previously have gotten the "handle" of the constant using the function shader_get_uniform(), and you will have to know what type of constant it is to pass the correct number of integer values through to it, i.e.: if you have a vec2 you will need to pass two values to the function.

`handle` — The handle of the shader constant to set.

`value1` — The integer value (or values) to set the shader constant to.

`value2` — The integer value (or values) to set the shader constant to.

`value3` — The integer value (or values) to set the shader constant to.

`value4` — The integer value (or values) to set the shader constant to.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Вы, должно быть, уже получили "идентификатор" постоянной функции shader_get_uniform, и вы должны знать, какой тип константы он должен передать правильное число целых значений, т.е. если у вас есть Vec2, вам нужно передать два значения функции.
- Следует отметить, что число значений, переданных на эту функцию, должно соответствовать общему числу значений униформы, которые вы устанавливаете: количеству компонентов типа данных умножить длину массива (в случае массивной однородности).

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-43088021e736) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i.htm)

## shader_set_uniform_i_array

`shader_set_uniform_i_array(uniform_id, array)` → `Undefined`

**Статус** — Pure=`false`.

Передаёт целочисленные значения из массива в uniform-параметр активного шейдера. Параметр указывается по идентификатору, полученному через shader_get_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `uniform_id` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |
| `array` | `Array[Real]` | Обязательный | Ранее инициализированный набор целых значений. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets a shader constant to hold an array of values.

`uniform_id` — The handle of the shader constant to set.

`array` — A previously initialised array of integer values.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Вы, должно быть, уже получили "идентификатор" константы с помощью функции shader_get_uniform, и вы должны будете предварительно инициализировать массив.
- Следует отметить, что число значений в массиве должно соответствовать общему числу значений униформы, которые вы устанавливаете: число компонентов типа данных умноженное на длину массива (в случае массивной однородности).

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-02fcf995e481) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_i_array.htm)

## shader_set_uniform_matrix

`shader_set_uniform_matrix(handle)` → `Undefined`

**Статус** — Pure=`false`.

Записывает текущую матрицу преобразования в uniform-параметр активного шейдера. Единственный аргумент выбирает uniform по идентификатору.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |

Подсказка имён компилятора — `shader_set_uniform_matrix(uniform_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the value (or values) of a shader constant to the current transform matrix. You must previously have gotten the "handle" of the constant using the function shader_get_uniform().

`handle` — The handle of the shader constant to set.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Ранее вы, должно быть, получили "идентификатор" константы, используя функцию shader_get_uniform.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-5b9e498c2bce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix.htm)

## shader_set_uniform_matrix_array

`shader_set_uniform_matrix_array(handle, array)` → `Undefined`

**Статус** — Pure=`false`.

Передаёт набор значений матриц в uniform-параметр активного шейдера. Параметр указывается по идентификатору, полученному через shader_get_uniform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `handle` | `Id.Uniform` | Обязательный | Идентификатор параметра программы GPU для установки. |
| `array` | `Array` | Обязательный | Ранее первоначальное множество значений в плавучих точках. |

Подсказка имён компилятора — `shader_set_uniform_matrix_array(uniform_id,array)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets a shader constant to hold an array of matrix values.

`handle` — The handle of the shader constant to set.

`array` — A previously initialised array of floating point values.

</details>

**Особенности применения**

- Все формы должны быть установлены после вызова функции shader_set и до вызова shader_reset.
- Ранее вы должны были получить "идентификатор" константы с использованием функции shader_get_uniform, и вы должны будете предварительно инициализировать массив как совокупность плавучих значений, где каждая последующая группа из 16 поплавков содержит содержимое матрицы 4x4.
- В программе GPU вы определяете форму следующим образом:
- Каждая группа из 16 поплавков в массиве становится непосредственно доступной в качестве элемента единообразного массива, т.е. первые 16 элементов массива соответствуют u_mTransforms[0], следующие 16 элементов - u_mTransforms[1] и т.д.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-a348c880fc80) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix_array.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shader_set_uniform_matrix_array.htm)

## shaders_are_supported

`shaders_are_supported()` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет проверять, поддерживает ли выбранная целевая платформа программы GPU, возвращая true, и false, если нет. Важно отметить, что на Android, если проект не имеет ресурсов программы GPU, то функция всегда возвращается false независимо от того, поддерживает ли устройство программы GPU или нет.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will do a check to see if the chosen target platform supports shaders, returning true if they do, and false if they do not. It is important to note that on Android, if the project does not have any shader resources defined, then the function will always return false, regardless of whether the device supports shaders or not.

</details>

**Особенности применения**

- Важно отметить, что на Android, если проект не имеет каких-либо активов программы GPU, то функция всегда возвращает false, независимо от того, поддерживает ли устройство программы GPU или нет.

[Карточка темы](../Темы/Asset_Management-Shaders.md#p-6f8f1f609746) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shaders_are_supported.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Shaders/shaders_are_supported.htm)
