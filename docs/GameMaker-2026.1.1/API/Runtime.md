# Runtime

[Алфавитный указатель](../Функции.md)

## display_set_gui_maximize

`display_set_gui_maximize([xscale], [yscale], [xoffset], [yoffset])` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция определяет разрешение слоя GUI по размеру окна с факультативными параметрами масштабирования и смещения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xscale` | `Real` | Необязательный | Коэффициент горизонтального масштабирования (использование -1 для перезагрузки в по умолчанию). |
| `yscale` | `Real` | Необязательный | Коэффициент вертикального масштабирования (использование -1 для перестановки в по умолчанию). |
| `xoffset` | `Real` | Необязательный | Положение о компенсации расходов на рисование. |
| `yoffset` | `Real` | Необязательный | У-у-смещение рисования. |

Подсказка имён компилятора — `display_set_gui_maximize(xscale,yscale,xoffset,yoffset,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the GUI layer's resolution to the size of the window, with optional scaling and offset parameters.

`xscale` — The horizontal scaling factor (use -1 to reset to default).

`yscale` — The vertical scaling factor (use -1 to reset to default).

`xoffset` — The x offset position for drawing.

`yoffset` — The y offset position for drawing.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_maximise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_maximise.htm)

## draw_get_circle_precision

`draw_get_circle_precision()` → `Real`

**Статус** — Pure=`false`.

Эта функция получает точность GameMaker, используемую при рисовании кругов.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the precision GameMaker uses when drawing circles.

</details>

## flexpanel_get_rounding_scale

`flexpanel_get_rounding_scale()` → `Real`

**Статус** — Pure=`true`.

Получает коэффициент текущей шкалы, используемый при округлении значений компоновки.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Gets the current scale factor used when rounding layout values.

</details>

## flexpanel_node_set_data

`flexpanel_node_set_data(node,dataStruct)`

**Статус** — объявление только в fnames.

Запись в перечне имён компилятора относится к данным узла Flex Panel. Точное поведение этого имени и формат данных в проверенной XML-спецификации не заданы.

| Аргумент fnames | Назначение |
| --- | --- |
| `node` | Целевой узел Flex Panel. |
| `dataStruct` | Структура данных, указанная в объявлении fnames. Отдельная публичная спецификация полей для этого вызова в проверенных источниках отсутствует. |

## flexpanel_set_rounding_scale

`flexpanel_set_rounding_scale(scaleFactor)` → `Undefined`

**Статус** — Pure=`false`.

Устанавливает коэффициент шкалы, используемый при округлении значений макета. Значение 0 отключает округление.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `scaleFactor` | `Real` | Обязательный | Коэффициент округления. По умолчанию 1. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets the scale factor used when rounding layout values. A value of 0 disables rounding.

`scaleFactor` — Rounding scale factor. Default is 1.

</details>

## gpu_get_blendequation_sepalpha

`gpu_get_blendequation_sepalpha()` → `Array[Constant.BlendModeEquation]`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения нынешних уравнений смеси и альфа-смеси, используемых для рисования.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the current blend and alpha blend equations being used for drawing.

</details>

## gpu_get_tex_filter

`gpu_get_tex_filter()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включена ли фильтрация текстуры (линейная интерполяция) (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture filtering (linear interpolation) is enabled (returns true) or not (returns false).

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter.htm)

## gpu_get_tex_filter_ext

`gpu_get_tex_filter_ext(sampler_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включена ли интерполяция текстуры (линейная интерполяция) (возвращение true) или нет (возвращение false) для данной структуры образца программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Индекс сэмплера, настройки которого меняются. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture interpolation (linear interpolation) is enabled (returns true) or not (returns false) for a given shader sampler texture.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_get_texfilter_ext.htm)

## gpu_get_tex_repeat

`gpu_get_tex_repeat()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включена ли текстура повторно (возвращение true) или нет (возвращение false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture repeating is enabled (returns true) or not (returns false).

</details>

## gpu_get_tex_repeat_ext

`gpu_get_tex_repeat_ext(sampler_id)` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно проверить, включено ли повторение текстуры (возвращается true) или нет (возвращается false) для данной модели GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Индекс сэмплера, настройки которого меняются. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can check to see whether texture repeating is enabled (returns true) or not (returns false) for a given shader sampler texture.

</details>

## gpu_set_tex_filter

`gpu_set_tex_filter(linear)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки фильтрации текстуры (линейная интерполяция) всех изображений, сделанных на экране игры. При включении (true) все текстуры будут сглаживаться при нарисовке (это включает в себя спрайтные изображения, которые также считаются текстурами), что означает, что при масштабировании или движении, если нет соотношения пикселя 1:1, будет происходить "смешание" по различным пикселям, что может привести к размытости изображений в зависимости от используемого стиля искусства. Если это отключается (false), то изображения будут нарисованы на основе ближайшего пикселя при масштабировании или движении, что может привести к "блокированию" изображений. По умолчанию значение составляет false, и это также может быть изменено в Глобальной игре опционов для отдельных целевых платформ.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `linear` | `Bool` | Обязательный | Переключает линейную фильтрацию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the texture filtering (linear interpolation) of all images drawn on the game screen. When this is enabled (true) all textures will be smoothed when drawn (this includes sprites as they too are considered textures), meaning that when scaled or moved if there is not a 1:1 pixel ratio then there will be a "smudging" across various pixels which may make images appear blurry depending on the art style used. If this is disabled (false) then images will be drawn based on the nearest pixel when scaled or moving which may lead to "blocky" images. The default value is false, and this can also be changed in the Global Game Options for individual target platforms.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter.htm)

## gpu_set_tex_filter_ext

`gpu_set_tex_filter_ext(sampler_id, linear)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки линейной интерполяции для одного пробоотборника "Slot" при использовании программ GPU в GameMaker. Когда она включена (true), текстура пробоотборника будет сглажена, и если она отключена (false), то изображения будут нарисованы на основе ближайшего пикселя. По умолчанию значение является значением, установленным в Global Game Operations для вашей игры, или значением, использующим функцию gpu_set_texfilter().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Индекс сэмплера, настройки которого меняются. |
| `linear` | `Bool` | Обязательный | Переключает линейную фильтрацию. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the linear interpolation for a single sampler "slot" when using Shaders in GameMaker. When this is enabled (true) the sampler texture will be smoothed and if this is disabled (false) then images will be drawn based on the nearest pixel. The default value is that set by the Global Game Options for your game, or that set using the function gpu_set_texfilter().

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texfilter_ext.htm)

## gpu_set_tex_repeat

`gpu_set_tex_repeat(repeat)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для указания на GameMaker, должны ли текстуры повторяться (true) или нет (false), когда они используются для моделей и примитивных веществ. Как правило, ширина текстуры и ее высота находятся в диапазоне 0-1, но если вы указываете значение, превышающее 1 по умолчанию, остальная часть не наносится (вся текстура будет нарисована с "пустым" сечением, соответствующим процентной доле более 1, которая используется. Таким образом, значение 2 для ширины текстуры или высоты нарисует текстуру в половине пространства и оставит другую половину пустой). Однако, используя эту функцию для повторения true, текстура повторяется автоматически по всем моделям и примитивам. Вероятное использование этих функций заключается в повторении текстуры в 3D, но для того, чтобы она работала, а не вытягивала изображения из остальной страницы текстуры, использованное изображение необходимо будет помещать как на "раздельной текстовой странице" в Sprite Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `repeat` | `Bool` | Обязательный | Управляет повторением. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to indicate to GameMaker whether textures should repeat (true) or not (false) when used for models and primitives. Normally texture widths and heights lie in the range 0 - 1, but if you specify a value larger than 1 by default the rest is not drawn (the entire texture will be drawn with an "empty" section corresponding to the percentage over 1 that is used. So a value of 2 for a texture width or height would draw the texture in half the space and leave the other half empty). However, by using this function to set repeat to true the texture is repeated automatically over all models and primitives. The likely use case for these functions is for repeating a texture in 3D but in order for it to work and not pull images from the rest of the texture page, the sprite used will need to be marked as being on a "Separate Texture Page" in the Sprite Editor.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat.htm)

## gpu_set_tex_repeat_ext

`gpu_set_tex_repeat_ext(sampler_id, repeat)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения того, повторяет ли один образец "разборка" указанную текстуру при использовании программ GPU в GameMaker. Установка его на true повторит текстуру, если координаты uv удалены от диапазона 0-1, тогда как настройка на false будет означать отсутствие повторения. Вероятное использование этих функций для повторения текстуры в 3D, но для того, чтобы она работала, а не вытаскивала изображения из остальной страницы текстуры, использованное изображение необходимо будет помещать как на "раздельной текстовой странице" в Sprite Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sampler_id` | `Id.Sampler` | Обязательный | Индекс сэмплера, настройки которого меняются. |
| `repeat` | `Bool` | Обязательный | Управляет повторением. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set whether a single sampler "slot" repeats the given texture when using Shaders in GameMaker. Setting it to true will repeat the texture if the uv coordinates are out with the 0-1 range, while a setting of false will mean no repeating. The likely use case for these functions is for repeating a texture in 3D but in order for it to work and not pull images from the rest of the texture page, the sprite used will need to be marked as being on a "Separate Texture Page" in the Sprite Editor.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Drawing/GPU_Control/gpu_set_texrepeat_ext.htm)

## gxc_input_playback

`gxc_input_playback(filename)`

**Статус** — объявление только в fnames, модуль Opera GX.

Запрашивает воспроизведение записи ввода из указанного файла в модуле Opera GX.

| Аргумент fnames | Назначение |
| --- | --- |
| `filename` | Имя файла записи ввода для воспроизведения. |

## gxc_record_input_playback

`gxc_record_input_playback(devices)`

**Статус** — объявление только в fnames, модуль Opera GX.

Управляет записью пользовательского ввода в модуле Opera GX.

| Аргумент fnames | Назначение |
| --- | --- |
| `devices` | Набор записываемых устройств ввода. В модуле объявлены константы gxc_input_record_mouse, gxc_input_record_touch, gxc_input_record_keyboard и gxc_input_record_gamepad. |

## gxc_save_input_playback

`gxc_save_input_playback(filename)`

**Статус** — объявление только в fnames, модуль Opera GX.

Сохраняет запись ввода в файл в модуле Opera GX.

| Аргумент fnames | Назначение |
| --- | --- |
| `filename` | Имя файла для сохранения записанных данных ввода. |

## layer_background_change

`layer_background_change(background_element_id, sprite)` → `Undefined`

**Статус** — Pure=`false`.

Используя эту функцию, вы можете установить индекс изображения фонового элемента.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `background_element_id` | `Id.BackgroundElement` | Обязательный | Идентификатор фонового элемента. |
| `sprite` | `Asset.GMSprite` | Обязательный | Ресурс спрайта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can set the sprite index of the background element.

</details>

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_sprite.htm)

## layer_sequence_get_alpha

`layer_sequence_get_alpha(sequence_element_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее альфа-значение данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current alpha value of the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

## layer_sequence_get_blend

`layer_sequence_get_blend(sequence_element_id)` → `Constant.Color`

**Статус** — Pure=`true`.

Эта функция возвращает текущее значение смеси данного элемента последовательности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sequence_element_id` | `Id.SequenceElement` | Обязательный | Единственное идентификационное значение элемента последовательности для цели |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current blend value of the given sequence element.

`sequence_element_id` — The unique ID value of the sequence element to target

</details>

## os_respect_silent_switch

`os_respect_silent_switch(enable)` → `Undefined`

**Статус** — Pure=`false`.

Определяет реакцию игры на аппаратный переключатель беззвучного режима iOS. При true система может заглушить звук игры. При false звук игры продолжает воспроизводиться. По умолчанию действует false.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Настроить на true, чтобы тихий переключатель выключил игру, или false, чтобы проиграть через нее. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets whether game audio is muted by the device's hardware ring/silent switch. This is 'false' by default. Note that this function only works on the iOS target. See Apple's guidelines on when the silence switch should be respected at: https://developer.apple.com/design/human-interface-guidelines/playing-audio#Best-practices

`enable` — Set to true to have the silent switch mute the game, or false to play through it.

</details>

[Описание изменения для iOS](https://releases.gamemaker.io/release-notes/2026/1)

## window_minimize

`window_minimize()` → `Undefined`

**Статус** — американское написание, Pure=`true`.

Эта функция сводит к минимуму окно игры. Вы можете восстановить его с помощью window_restore().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function minimizes the game window. You can restore it with window_restore().

</details>
