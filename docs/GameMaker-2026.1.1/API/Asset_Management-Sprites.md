# Asset Management / Sprites

[Алфавитный указатель](../Функции.md)

## draw_enable_skeleton_blend_override

`draw_enable_skeleton_blend_override(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для обеспечения возможности (true) или отключения (false) при переключении по умолчанию на смеси, если в атласе скелетного изображения используется предварительно мультипликаемая альфа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Позволяет ли режим смешивания изменить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to enable (true) or disable (false) whether the default blendmode is overridden if a skeletal sprite atlas uses premultiplied alpha.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это применяется только в том случае, если режим смеси установлен по умолчанию, т.е. bm_normal.
- Скелетные анимационные спрайтные изображения, в которых используется предварительно мультипликаемая альфа, требуют правильного использования различных коэффициентов смеси, чем те, которые используются в режиме bm_normal.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-f6f65cfec07c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blend_override.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blend_override.htm)

## draw_enable_skeleton_blendmodes

`draw_enable_skeleton_blendmodes(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для обеспечения возможности (true) или отключения (false) одноразового смешивания для скелетных изображений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Запуск или отключение смешанных режимов |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to enable (true) or disable (false) per-slot blend modes for skeletal sprites.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-5ff74699621b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blendmodes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blendmodes.htm)

## draw_get_enable_skeleton_blend_override

`draw_get_enable_skeleton_blend_override()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает true, если режим смеси по умолчанию отменяется для скелетных спрайтов, в атласах которых используется предварительно многократная альфа или false в остальном.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns true if the default blend mode is overriden for skeletal sprites whose atlases use premultiplied alpha or false otherwise.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-ca5f81880cd0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blend_override.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blend_override.htm)

## draw_get_enable_skeleton_blendmodes

`draw_get_enable_skeleton_blendmodes()` → `Bool`

**Статус** — Pure=`true`.

Данная функция возвращает, включены ли режим одноразового смешивания для скелетных спрайтов (true) или отключены (false).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether per-slot blend modes for skeletal sprites are enabled (true) or disabled (false).

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-de49a5c5f834) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blendmodes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blendmodes.htm)

## draw_skeleton

`draw_skeleton(sprite, animname, skinname, frame, x, y, xscale, yscale, rot, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция рисует скелетную анимацию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `animname` | `String` | Обязательный | Название анимации, чтобы получить раму. |
| `skinname` | `String` | Обязательный | Название кожи, которую нужно использовать. |
| `frame` | `Real` | Обязательный | Анимационные рамки для рисования (от 0 до image_number - 1). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение спрайта. 0=нормальный, 90=повернулось против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

Подсказка имён компилятора — `draw_skeleton(sprite,animname,skinname,frame,x,y,xscale,yscale,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws a skeletal animation sprite.

`sprite` — The index of the sprite to draw.

`animname` — The name of the animation to get the frame from.

`skinname` — The name of the skin to use.

`frame` — The animation frame to draw (from 0 to image_number - 1).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the sprite. 0=normal, 90=turned 90 degrees counter-clockwise, etc.

`colour` — The colour with which to blend the sprite.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- ВРЕМЕННО, поскольку скелетные анимации интерполируются между различными «ключевыми» кадрами, существует дополнительная накладная, связанная с этим звонком, и поэтому рекомендуется избегать рисования скелетных изображений с помощью этого метода, если только это не является абсолютно необходимым.
- Эта функция предназначена только для использования с помощью спрайтных изображений, созданных с помощью программы анимации скелета, как Spine.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-3e199c0a88ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton.htm)

## draw_skeleton_collision

`draw_skeleton_collision(sprite, animname, frame, x, y, xscale, yscale, rot, colour)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет нарисовать маски столкновения, связанные с данной анимацией скелета.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `animname` | `String` | Обязательный | Название анимации, чтобы получить раму. |
| `frame` | `Real` | Обязательный | Анимационные рамки для рисования (от 0 до image_number - 1). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение спрайта. 0=нормальный, 90=повернулось против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок. |

Подсказка имён компилятора — `draw_skeleton_collision(sprite,animname,frame,x,y,xscale,yscale,rot,col)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw the collision masks associated with the given skeletal animation.

`sprite` — The index of the sprite to draw.

`animname` — The name of the animation to get the frame from.

`frame` — The animation frame to draw (from 0 to image_number - 1).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the sprite. 0=normal, 90=turned 90 degrees counter-clockwise, etc.

`colour` — The colour with which to blend the sprite.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-67c4210f15f6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_collision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_collision.htm)

## draw_skeleton_instance

`draw_skeleton_instance(instance, animname, skinname, frame, x, y, xscale, yscale, rot, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует скелетную анимацию, отнесённую к конкретному объекту.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `instance` | `Id.Instance` | Обязательный | Индекс объекта для рисования изображения спрайта. |
| `animname` | `String` | Обязательный | Название анимации, чтобы получить раму. |
| `skinname` | `String` | Обязательный | Название кожи, которую нужно использовать. |
| `frame` | `Real` | Обязательный | Анимационные рамки для рисования (от 0 до image_number - 1). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение спрайта. 0=нормальный, 90=повернулось против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок. |
| `alpha` | `Real` | Обязательный | Альфа спрайта (от 0 до 1, где 0 является прозрачным и 1 непрозрачным). |

Подсказка имён компилятора — `draw_skeleton_instance(instance, animname,skinname,frame,x,y,xscale,yscale,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function draws the skeletal animation sprite assigned to a particular instance.

`instance` — The index of the instance to draw the sprite from.

`animname` — The name of the animation to get the frame from.

`skinname` — The name of the skin to use.

`frame` — The animation frame to draw (from 0 to image_number - 1).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the sprite. 0=normal, 90=turned 90 degrees counter-clockwise, etc.

`colour` — The colour with which to blend the sprite.

`alpha` — The alpha of the sprite (from 0 to 1 where 0 is transparent and 1 opaque).

</details>

**Особенности применения**

- ВРЕМЕННО, поскольку скелетные анимации интерполируются между различными «ключевыми» кадрами, существует дополнительная накладная, связанная с этим звонком, и поэтому рекомендуется избегать рисования скелетных изображений с помощью этого метода, если только это не является абсолютно необходимым.
- Данная функция предназначена только для использования с помощью объектов, которые имеют спринтные изображения, созданные с помощью программы анимации скелета Spine.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-480dbfc2a0c2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_instance.htm)

## draw_skeleton_time

`draw_skeleton_time(sprite, animname, skinname, time, x, y, xscale, yscale, rot, colour, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует указанную анимацию с использованием данной кожи в определенное время в анимации. Значение времени должно быть от 0 (начало) до конечной продолжительности анимации, которую вы можете найти с помощью функции skeleton_animation_get_duration().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для рисования. |
| `animname` | `String` | Обязательный | Название анимации, чтобы получить раму. |
| `skinname` | `String` | Обязательный | Название кожи, которую нужно использовать для рисования. |
| `time` | `Real` | Обязательный | Время для нарисования анимации (от 0 до конечной продолжительности в секундах). |
| `x` | `Real` | Обязательный | Координаты х того, где рисовать спрайт. |
| `y` | `Real` | Обязательный | Координаты y того, где рисовать изображение спрайта. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения спрайта в качестве мультипликатора: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение спрайта. 0 = нормально, 90 = поворачивается против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Цвет, с которым можно смешивать рисунок. |
| `alpha` | `Real` | Обязательный | Прозрачность. |

Подсказка имён компилятора — `draw_skeleton_time(sprite, animname,skinname, time, x,y, xscale,yscale, rot, col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw the given animation using the given skin at a specific time in the animation. The time value should be between 0 (the beginning) and the end duration of the animation, which you can find using the function skeleton_animation_get_duration().

`sprite` — The index of the sprite to draw.

`animname` — The name of the animation to get the frame from.

`skinname` — The name of the skin to use for drawing.

`time` — The time-frame to draw the animation at (from 0 to the end duration, in seconds).

`x` — The x coordinate of where to draw the sprite.

`y` — The y coordinate of where to draw the sprite.

`xscale` — The horizontal scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the sprite, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the sprite. 0 = normal, 90 = turned 90 degrees counter-clockwise, etc.

`colour` — The colour with which to blend the sprite.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-23bfa01975ca) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_time.htm)

## skeleton_animation_clear

`skeleton_animation_clear(track, [reset], [duration])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция очистит от всех анимационных анимационных анимационных треков, готовых к перестановке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный путь, чтобы очистить. |
| `reset` | `Bool` | Необязательный | Перезапуск скелета для установки позы (задержка до false). |
| `duration` | `Real` | Необязательный | Сколько времени потребуется для анимации скелета, чтобы вернуть позу. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will clear the specified animation track of all animations, ready to be reassigned.

`track` — The animation track to clear.

`reset` — Whether to reset the skeleton to setup pose (defaults to false).

`duration` — How long animating the skeleton back to setup pose will take.

</details>

**Особенности применения**

- Он может факультативно переместить скелет на свою позу в определенное время.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-a36d49c5425b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_clear.htm)

## skeleton_animation_get

`skeleton_animation_get()` → `String`

**Статус** — Pure=`true`.

С помощью функции можно получить текущий набор анимации, используемый вашим скелетным анимационным изображением. Возвратное значение является струной, которое будет названием набора, как вы определили его в вашей скелетной анимации.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current animation set being used by your skeletal animation sprite. The return value is a string, which will be the name of the set as you defined it in your skeletal animation program.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-996501429f97) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get.htm)

## skeleton_animation_get_duration

`skeleton_animation_get_duration(animname)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает время, необходимое для работы данного анимации, прежде чем вернуть его в начало. Отчётное значение находится в секундах.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `animname` | `String` | Обязательный | Название анимации, которую нужно использовать. |

Подсказка имён компилятора — `skeleton_animation_get_duration(anim_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the time required for the given animation set to run before looping back to the beginning. The return value is in seconds.

`animname` — The name of the animation set to use.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-dc198202a298) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_duration.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_duration.htm)

## skeleton_animation_get_event_frames

`skeleton_animation_get_event_frames(anim_name, event_name)` → `Array[Real]`

**Статус** — Pure=`true`.

Функция служит для извлечения всех кадров данного события в данной анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `anim_name` | `String` | Обязательный | Имя анимации, чтобы получить рамки. |
| `event_name` | `String` | Обязательный | Имя события, чтобы получить рамки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve all the frames for the given event, in the given animation.

</details>

**Особенности применения**

- Если имени события не существует, функция возвращает массив с -1 в качестве первого (и единственного) элемента.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-9d548947a4ec) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_event_frames.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_event_frames.htm)

## skeleton_animation_get_ext

`skeleton_animation_get_ext(track)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает название набора анимации, используемого в настоящее время по указанному номеру трека (как установлено функцией skeleton_animation_set_ext).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Номер трека, чтобы получить название анимации. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name of the animation set currently used by the given track number (as set by the function skeleton_animation_set_ext).

`track` — The track number to get the animation set name of.

</details>

**Особенности применения**

- Один скелет анимации может иметь различные наборы анимации, и эти наборы могут быть отнесены к различным дорожкам, чтобы вы могли "смешать и совместить" анимационно-анимационные наборы.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-cf373531ea9f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_ext.htm)

## skeleton_animation_get_frame

`skeleton_animation_get_frame(track)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает рамное число анимации на заданной анимации. Функция возвращается -1, если анимация не установлена для конкретной анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный трек, чтобы получить раму. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the frame number of the animation on the specified animation track. The function will return -1 if no animation is assigned to the specific track given.

`track` — The animation track to get the frame of.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-68e6b37677a2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frame.htm)

## skeleton_animation_get_frames

`skeleton_animation_get_frames(anim_name)` → `Real`

**Статус** — Pure=`true`.

Функция служит для извлечения числа фреймов, которые есть у любой скелетной анимации. Функция возвратит 0, если конкретной анимации не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `anim_name` | `String` | Обязательный | Имя анимации, чтобы получить рамки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the number of frames that any given skeleton animation has. The function will return 0 if the specified animation does not exist.

`anim_name` — The animation name to get the frames of.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-04f5a017beff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frames.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frames.htm)

## skeleton_animation_get_position

`skeleton_animation_get_position(track)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее положение заданной анимации в диапазоне (0,0-1.0). Функция возвращается -1, если анимация не отнесена к конкретной анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный трек, чтобы получить раму. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current position of the specified animation track in the range (0.0 to 1.0). The function will return -1 if no animation is assigned to the specific track given.

`track` — The animation track to get the frame of.

</details>

**Особенности применения**

- Он возвращается -1, если анимация не отнесена к заданной конкретной дорожке или если объект не имеет набора спринтного изображения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-cb64f5b3f21d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_position.htm)

## skeleton_animation_is_finished

`skeleton_animation_is_finished(track)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если анимация на данной дорожке завершена.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный трек. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the animation on the given track has finished.

`track` — The animation track.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция всегда возвращает false, если анимация включена в петлю (skeleton_animation_is_looping), поскольку анимация не может закончиться, если она все еще вращается.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-1b5e3fcfc4ff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_finished.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_finished.htm)

## skeleton_animation_is_looping

`skeleton_animation_is_looping(track)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет возвращена true, если анимация на данной дорожке вращается.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный трек. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return true if the animation on the given track is looping.

`track` — The animation track.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-eba4bd9c3acf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_looping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_looping.htm)

## skeleton_animation_list

`skeleton_animation_list(sprite, list)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно записать (прежний) список DS со всеми именами анимаций, включёнными как часть скелетного изображения. Имена будут быть струнами и затем могут быть использованы в других анимационных функциях для этих типов спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения скелета Spine для получения списка. |
| `list` | `Id.DsList` | Обязательный | Идентификатор списка DS, который будет скопироваться с именами анимации. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can populate a (pre-created) DS list with all the names of the animations included as part of the skeletal animation sprite. The names will be strings and can then be used in the other animation functions for these types of sprite.

`sprite` — The sprite index of the Spine skeletal animation to get the list from.

`list` — The ID of the DS list to populate with the animation names.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-ff2dad6dc087) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_list.htm)

## skeleton_animation_mix

`skeleton_animation_mix(animfrom, animto, duration)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает значение смеси между двумя наборами анимации, которые скелетная анимация объекта будет интерполироваться между.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `animfrom` | `String` | Обязательный | Название первой анимации, которая должна быть интерполирована. |
| `animto` | `String` | Обязательный | Название второго анимации, чтобы интерполировать. |
| `duration` | `Real` | Обязательный | Продолжительность интерполяции (от 0 до 1) |

Подсказка имён компилятора — `skeleton_animation_mix(anim_from,anim_to,duration)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the mix value between two animation sets that the instance's skeletal animation sprite will interpolate between.

`animfrom` — The name of the first animation set to interpolate from.

`animto` — The name of the second animation set to interpolate to.

`duration` — The duration of the interpolation (from 0 to 1)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ 4.0 меняет порядок работы анимации вращения, поскольку она больше не интерполяции вращения с использованием самого короткого возможного пути, но использует абсолютные значения в ваших клавиатурах для интерполяции. Это может вызвать неожиданное поведение, если вы модернизируете вашу анимацию вращения с помощью более старой версии, и изменения в вашем проекте вращения могут потребоваться для того, чтобы вращение было необходимым.
- Вы можете легко переключать анимационные наборы с помощью функции skeleton_animation_set, но это может вызвать пропуск или заикание, когда одна анимация заменяется на другую.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-579cfd04d175) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_mix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_mix.htm)

## skeleton_animation_set

`skeleton_animation_set(animname, [loop])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет анимацию, используемую скелетной анимацией спрайта, присвоенной объекту.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `animname` | `String` | Обязательный | Название анимации, которую нужно использовать. |
| `loop` | `Bool` | Необязательный | Должна ли анимация вращаться (по умолчанию до true). |

Подсказка имён компилятора — `skeleton_animation_set(anim_name, [loop])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the animation set to be used by the skeletal animation sprite assigned to the instance.

`animname` — The name of the animation set to use.

`loop` — Whether the animation should loop (defaults to true).

</details>

**Особенности применения**

- После того, как вы присвоили скелетную анимацию спрайтету объекту, вы сможете определить, какую анимацию он должен использовать в любое время с этой функцией.
- Обратите внимание, что установка новой анимации таким образом перезагрузит image_index на 0, начиная с новой анимации с начала ее анимационных петлей.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-03ab5fa2b03d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set.htm)

## skeleton_animation_set_ext

`skeleton_animation_set_ext(animname, track, [loop])` → `Undefined`

**Статус** — Pure=`false`.

Эта функция присваивает данный анимационный набор скелетной анимации объекта данному номеру дорожки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `animname` | `String` | Обязательный | Название анимации, которую нужно использовать. |
| `track` | `Real` | Обязательный | Трек для анимации. |
| `loop` | `Bool` | Необязательный | Должна ли анимация вращаться (по умолчанию до true). |

Подсказка имён компилятора — `skeleton_animation_set_ext(anim_name, track, [loop])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function assigns the given animation set of the instance's skeletal animation sprite to the given track number.

`animname` — The name of the animation set to use.

`track` — The track for the animation set to use.

`loop` — Whether the animation should loop (defaults to true).

</details>

**Особенности применения**

- Когда вы устанавливаете анимационный набор для скелетной анимации спрайта, он присваивается дорожке 0 внутри.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-120c4c56cd48) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_ext.htm)

## skeleton_animation_set_frame

`skeleton_animation_set_frame(track, index)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция установит анимацию, выделенную для данного трека, к раме, которую вы поставляете. Индекс рамы должен быть реальным значением между 0 и числом кадров для анимации (что вы можете получить с помощью функции skeleton_animation_get_frames). Если вы предлагаете значение вне этого диапазона, анимация будет вращаться, чтобы восполнить разницу, например, если анимация имеет 5 кадра и вы устанавливаете раму до 8, то фактический рама будет показана 3.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный трек для установки рамы. |
| `index` | `Real` | Обязательный | Новый индекс для анимационных рамок. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the animation assigned to the given track to the frame you supply. The frame index should be an real value between 0 and the number of frames for the animation (which you can get using the function skeleton_animation_get_frames). If you supply a value outside of this range, the animation will be looped to make up the difference, for example if the animation has 5 frames and you set the frame to 8, the actual frame shown will be 3.

`track` — The animation track to set the frame of.

`index` — The new index for the animation frame.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-36261527b1e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_frame.htm)

## skeleton_animation_set_position

`skeleton_animation_set_position(track, position)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет устанавливать анимацию, отведенную данному треку, в пропорциональное положение, которое вы поставляете. Это положение должно быть реальным значением от 0,0 до 1,0. Если вы подаете значение вне этого диапазона, анимация будет вращаться, чтобы восполнить разницу, например, если данное положение 1,5, фактическое положение будет равно 0,5.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `track` | `Real` | Обязательный | Анимационный трек для установки рамы. |
| `position` | `Real` | Обязательный | Новая позиция для анимационных треков. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the animation assigned to the given track to the proportional position you supply. The position should be a real value between 0.0 and 1.0. If you supply a value outside of this range, the animation will be looped to make up the difference, for example if the given position is 1.5 the actual position will be 0.5.

`track` — The animation track to set the frame of.

`position` — The new position for the animation track.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-b7b13c31ac5c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_position.htm)

## skeleton_attachment_create

`skeleton_attachment_create(name, sprite, ind, xorigin, yorigin, xscale, yscale, rot)` → `Any`

**Статус** — Pure=`false`.

Эта функция создает соединение для изображения скелетной анимации объекта в режиме работы с использованием sprite applicate из вашей игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) вложения для создания. |
| `sprite` | `Asset.GMSprite` | Обязательный | sprite_index, чтобы получить изображение вложения. |
| `ind` | `Real` | Обязательный | image_index, чтобы получить изображение вложения. |
| `xorigin` | `Real` | Обязательный | Исходное значение изображения. |
| `yorigin` | `Real` | Обязательный | y - происхождение используемого изображения. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения в качестве множителя: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения в качестве множителя: 1 = обычное, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения. 0=нормально, 90=повернулось против часовой стрелки и т.д. |

Подсказка имён компилятора — `skeleton_attachment_create(name,sprite,ind,xo,yo,xs,ys,rot)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates an attachment for the instance's skeletal animation sprite at runtime using a sprite asset from your game.

`name` — The name (as a string) of the attachment to create.

`sprite` — The sprite_index to get the attachment image from.

`ind` — The image_index to get the attachment image from.

`xorigin` — The x origin for the image being used.

`yorigin` — The y origin for the image being used.

`xscale` — The horizontal scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the image. 0=normal, 90=turned 90 degrees counter-clockwise, etc.

</details>

**Особенности применения**

- Когда вы создаёте скелетную анимацию, вы можете присвоить крепежные слоты и вложения, чтобы войти в них.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-906971c44e9e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create.htm)

## skeleton_attachment_create_color

`skeleton_attachment_create_color(name, sprite, ind, xorigin, yorigin, xscale, yscale, rot, color, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция создает соединение для изображения скелетной анимации объекта в режиме работы с использованием sprite изображения из вашей игры, смешанного с данным цветом и альфа-значением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) вложения для создания. |
| `sprite` | `Asset.GMSprite` | Обязательный | sprite_index, чтобы получить изображение вложения. |
| `ind` | `Real` | Обязательный | image_index, чтобы получить изображение вложения. |
| `xorigin` | `Real` | Обязательный | Исходное значение изображения. |
| `yorigin` | `Real` | Обязательный | y - происхождение используемого изображения. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения в качестве множителя: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения в качестве множителя: 1 = обычное, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения: 0 = нормальное, 90 = поворачивается против часовой стрелки и т.д. |
| `color` | `Constant.Color` | Обязательный | Цветовое значение (константное, целое или гексическое значение). |
| `alpha` | `Real` | Обязательный | Используемое значение альфа (от 0 до 1). |

Подсказка имён компилятора — `skeleton_attachment_create_color(name,sprite,ind,xo,yo,xs,ys,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates an attachment for the instance's skeletal animation sprite at runtime using a sprite asset from your game, blended with the given color and alpha value.

`name` — The name (as a string) of the attachment to create.

`sprite` — The sprite_index to get the attachment image from.

`ind` — The image_index to get the attachment image from.

`xorigin` — The x origin for the image being used.

`yorigin` — The y origin for the image being used.

`xscale` — The horizontal scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the image: 0 = normal, 90 = turned 90° counter-clockwise, etc.

`color` — The color value to use (A constant, integer or hex value).

`alpha` — The alpha value to use (from 0 to 1).

</details>

**Особенности применения**

- Когда вы создаёте скелетную анимацию, вы можете присвоить крепежные слоты и вложения, чтобы войти в них.
- Следует отметить, что спрайтное изображение объекта может иметь смешанный цвет и альфа-установку (image_blend и image_alpha), так же как и слот вложения (см. функцию skeleton_slot_colour_set), и поэтому окончательный цвет и альфа, который будет установлен для считываемого среза, будет составным из всех этих значений.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-88f88eb752cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create_colour.htm)

## skeleton_attachment_create_colour

`skeleton_attachment_create_colour(name, sprite, ind, xorigin, yorigin, xscale, yscale, rot, colour, alpha)` → `Any`

**Статус** — британское написание, Pure=`false`.

Эта функция создает соединение для изображения скелетной анимации объекта в режиме работы с использованием sprite изображения из вашей игры, смешанного с данным цветом и альфа-значением.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) вложения для создания. |
| `sprite` | `Asset.GMSprite` | Обязательный | sprite_index, чтобы получить изображение вложения. |
| `ind` | `Real` | Обязательный | image_index, чтобы получить изображение вложения. |
| `xorigin` | `Real` | Обязательный | Исходное значение изображения. |
| `yorigin` | `Real` | Обязательный | y - происхождение используемого изображения. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения в качестве множителя: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения в качестве множителя: 1 = обычное, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения: 0 = нормальное, 90 = поворачивается против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Используемое значение цвета (постоянное, целое или гексовое значение). |
| `alpha` | `Real` | Обязательный | Используемое значение альфа (от 0 до 1). |

Подсказка имён компилятора — `skeleton_attachment_create_colour(name,sprite,ind,xo,yo,xs,ys,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates an attachment for the instance's skeletal animation sprite at runtime using a sprite asset from your game, blended with the given colour and alpha value.

`name` — The name (as a string) of the attachment to create.

`sprite` — The sprite_index to get the attachment image from.

`ind` — The image_index to get the attachment image from.

`xorigin` — The x origin for the image being used.

`yorigin` — The y origin for the image being used.

`xscale` — The horizontal scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the image: 0 = normal, 90 = turned 90° counter-clockwise, etc.

`colour` — The colour value to use (A constant, integer or hex value).

`alpha` — The alpha value to use (from 0 to 1).

</details>

**Особенности применения**

- Когда вы создаёте скелетную анимацию, вы можете присвоить крепежные слоты и вложения, чтобы войти в них.
- Следует отметить, что спрайтное изображение объекта может иметь смешанный цвет и альфа-установку (image_blend и image_alpha), так же как и слот вложения (см. функцию skeleton_slot_colour_set), и поэтому окончательный цвет и альфа, который будет установлен для считываемого среза, будет составным из всех этих значений.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-88f88eb752cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create_colour.htm)

## skeleton_attachment_destroy

`skeleton_attachment_destroy(name)` → `Any`

**Статус** — Pure=`false`.

Эта функция уничтожает заказное крепление, ранее созданное с использованием функций skeleton_attachment_create() или skeleton_attachment_replace(). Любые слоты с помощью крепежного устройства будут очищены.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) привязки к разрушению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function destroys a custom attachment previously created using the skeleton_attachment_create() or skeleton_attachment_replace() functions. Any slots using the attachment will be cleared.

`name` — The name (as a string) of the attachment to destroy.

</details>

**Особенности применения**

- После уничтожения вложения имя снова становится доступным и вы можете создать новое вложение с этим именем с использованием skeleton_attachment_create.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-3387a29b225d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_destroy.htm)

## skeleton_attachment_exists

`skeleton_attachment_exists(name)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет, было ли создано конкретное крепление с использованием функций skeleton_attachment_create() или skeleton_attachment_replace().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как строки) вложения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if a custom attachment has been created using the skeleton_attachment_create() or skeleton_attachment_replace() functions.

`name` — The name (as a string) of the attachment to check.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-36a24435d1e5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_exists.htm)

## skeleton_attachment_get

`skeleton_attachment_get(slot)` → `String`

**Статус** — Pure=`true`.

Используя эту функцию, вы можете получить имя (в виде строки) вложения для данного слота назначенного в настоящее время изображения скелетной анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота, чтобы получить вложение. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Using this function you can get the name (as a string) of the attachment for the given slot of the currently assigned skeletal animation sprite.

`slot` — The slot name to get the attachment of.

</details>

**Особенности применения**

- В скелетном анимированном образе могут быть добавлены другие скрипчатые изображения как вложения, и эти спрайтные изображения добавляются к названному слоту (имя дается, когда вы создаете слот приложения в вашей анимации), и они будут нарисованы вместе с анимацией текущего спрайта изображения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-3fbc2a2c7b7c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_get.htm)

## skeleton_attachment_replace

`skeleton_attachment_replace(name, sprite, ind, xorigin, yorigin, xscale, yscale, rot)` → `Any`

**Статус** — Pure=`true`.

Эта функция заменяет существующее конкретное соединение на скелетной анимации текущего объекта другим.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) вложения для создания. |
| `sprite` | `Asset.GMSprite` | Обязательный | sprite_index, чтобы получить изображение вложения. |
| `ind` | `Real` | Обязательный | image_index, чтобы получить изображение вложения. |
| `xorigin` | `Real` | Обязательный | Исходное значение изображения. |
| `yorigin` | `Real` | Обязательный | y - происхождение используемого изображения. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения в качестве множителя: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения в качестве множителя: 1 = обычное, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения. 0=нормально, 90=повернулось против часовой стрелки и т.д. |

Подсказка имён компилятора — `skeleton_attachment_replace(name,sprite,ind,xo,yo,xs,ys,rot)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function replaces an existing custom attachment on the current instance's skeletal animation sprite with another one.

`name` — The name (as a string) of the attachment to create.

`sprite` — The sprite_index to get the attachment image from.

`ind` — The image_index to get the attachment image from.

`xorigin` — The x origin for the image being used.

`yorigin` — The y origin for the image being used.

`xscale` — The horizontal scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the image. 0=normal, 90=turned 90 degrees counter-clockwise, etc.

</details>

**Особенности применения**

- Изменение вложения будет видно во всех слотах, которые имеют вложение.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-371a05d10f88) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace.htm)

## skeleton_attachment_replace_color

`skeleton_attachment_replace_color(name, sprite, ind, xorigin, yorigin, xscale, yscale, rot, color, alpha)` → `Any`

**Статус** — американское написание, Pure=`true`.

Эта функция заменяет существующее конкретное соединение на скелетном анимации текущего объекта на другой, а также устанавливает цвет смеси, используемый при рисовании этого вложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) вложения для создания. |
| `sprite` | `Asset.GMSprite` | Обязательный | sprite_index, чтобы получить изображение вложения. |
| `ind` | `Real` | Обязательный | Индекс изображения для получения изображения вложения. |
| `xorigin` | `Real` | Обязательный | Исходное значение изображения. |
| `yorigin` | `Real` | Обязательный | y - происхождение используемого изображения. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения в качестве множителя: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения в качестве множителя: 1 = обычное, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения: 0 = нормальное, 90 = поворачивается против часовой стрелки и т.д. |
| `color` | `Constant.Color` | Обязательный | Цветовое значение (константное, целое или гексическое значение). |
| `alpha` | `Real` | Обязательный | Используемое значение альфа (от 0 до 1). |

Подсказка имён компилятора — `skeleton_attachment_replace_color(name,sprite,ind,xo,yo,xs,ys,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function replaces an existing custom attachment on the current instance's skeletal animation sprite with another one and also sets the blend color to use when drawing this attachment.

`name` — The name (as a string) of the attachment to create.

`sprite` — The sprite_index to get the attachment image from.

`ind` — The image index to get the attachment image from.

`xorigin` — The x origin for the image being used.

`yorigin` — The y origin for the image being used.

`xscale` — The horizontal scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the image: 0 = normal, 90 = turned 90° counter-clockwise, etc.

`color` — The color value to use (A constant, integer or hex value).

`alpha` — The alpha value to use (from 0 to 1).

</details>

**Особенности применения**

- Изменение вложения будет видно во всех слотах, которые имеют вложение.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-3f0a8100d252) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace_colour.htm)

## skeleton_attachment_replace_colour

`skeleton_attachment_replace_colour(name, sprite, ind, xorigin, yorigin, xscale, yscale, rot, colour, alpha)` → `Any`

**Статус** — британское написание, Pure=`true`.

Эта функция заменяет существующее конкретное соединение на скелетном анимации текущего объекта на другой, а также устанавливает цвет смеси, который будет использоваться при рисовании этого крепежа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String` | Обязательный | Название (как струна) вложения для создания. |
| `sprite` | `Asset.GMSprite` | Обязательный | sprite_index, чтобы получить изображение вложения. |
| `ind` | `Real` | Обязательный | Индекс изображения для получения изображения вложения. |
| `xorigin` | `Real` | Обязательный | Исходное значение изображения. |
| `yorigin` | `Real` | Обязательный | y - происхождение используемого изображения. |
| `xscale` | `Real` | Обязательный | Горизонтальное масштабирование изображения в качестве множителя: 1 = обычное масштабирование, 0,5 равно половине и т.д. |
| `yscale` | `Real` | Обязательный | Вертикальное масштабирование изображения в качестве множителя: 1 = обычное, 0,5 равно половине и т.д. |
| `rot` | `Real` | Обязательный | Вращение изображения: 0 = нормальное, 90 = поворачивается против часовой стрелки и т.д. |
| `colour` | `Constant.Color` | Обязательный | Используемое значение цвета (постоянное, целое или гексовое значение). |
| `alpha` | `Real` | Обязательный | Используемое значение альфа (от 0 до 1). |

Подсказка имён компилятора — `skeleton_attachment_replace_colour(name,sprite,ind,xo,yo,xs,ys,rot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function replaces an existing custom attachment on the current instance's skeletal animation sprite with another one and also sets the blend colour to use when drawing this attachment.

`name` — The name (as a string) of the attachment to create.

`sprite` — The sprite_index to get the attachment image from.

`ind` — The image index to get the attachment image from.

`xorigin` — The x origin for the image being used.

`yorigin` — The y origin for the image being used.

`xscale` — The horizontal scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`yscale` — The vertical scaling of the image, as a multiplier: 1 = normal scaling, 0.5 is half, etc.

`rot` — The rotation of the image: 0 = normal, 90 = turned 90° counter-clockwise, etc.

`colour` — The colour value to use (A constant, integer or hex value).

`alpha` — The alpha value to use (from 0 to 1).

</details>

**Особенности применения**

- Изменение вложения будет видно во всех слотах, которые имеют вложение.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-3f0a8100d252) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace_colour.htm)

## skeleton_attachment_set

`skeleton_attachment_set(slot, attachment)` → `String`

**Статус** — Pure=`false`.

С помощью функции можно установить вложение в заданное слот, где вы должны указать имена (в виде струн) слота и вложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота, чтобы получить вложение. |
| `attachment` | `Asset.GMSprite,String` | Обязательный | Название (как струна или а sprite_index) изображения вложения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set an attachment to a given slot, where you are required to give the names (as strings) of the slot and the attachment.

`slot` — The slot name to get the attachment of.

`attachment` — The name (as a string or a sprite_index) of the attachment image.

</details>

**Особенности применения**

- В скелетном анимированном образе могут быть добавлены другие изображения в качестве вложений, причем эти изображения добавляются к названному слоту (название дается, когда вы создаете встроенный слот в вашей анимации), и они будут нарисованы вместе с анимацией текущего спрайта изображения.
- Обратите внимание, что вы также можете пройти в индексе спрайта в качестве вложения, и что спрайт будет использован, или вы можете использовать -1 для удаления вложения из слота.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-2a52e3ceda7a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_set.htm)

## skeleton_bone_data_get

`skeleton_bone_data_get(bone, map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция получает информацию о преобразовании названной кости изображения скелетной анимации объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bone` | `String` | Обязательный | Название (как струна) кости. |
| `map` | `Id.DsMap` | Обязательный | (ранее созданная) карта DS, в которой хранятся данные о костях. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets information on the transform of a named bone of the instance's skeletal animation sprite.

`bone` — The name (as a string) of the bone.

`map` — The (previously created) DS map that stores the bone data.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эти данные относятся к по умолчанию позы для скелета, а не к текущей позе, которая нарисуется. Если вам нужны данные из текущей позы, используйте skeleton_bone_state_get.
- Ваша скелетная анимация состоит из нескольких "боун", которые вы определите и назовете в своей анимации.
- Когда вы назовете эту функцию, карта будет населена следующими ключами:

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-bbe6416a0fb9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_get.htm)

## skeleton_bone_data_set

`skeleton_bone_data_set(bone, map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция позволяет преобразовывать данные по названной кости скелетного анимации объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bone` | `String` | Обязательный | Название (как струна) кости. |
| `map` | `Id.DsMap` | Обязательный | (ранее созданная) карта DS, в которой хранятся данные о костях. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets transform data for a named bone of the instance's skeletal animation sprite.

`bone` — The name (as a string) of the bone.

`map` — The (previously created) DS map that stores the bone data.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эти данные относятся к позе по умолчанию для скелета, а не к той позе, которая нарисуется (для этого используется функция skeleton_bone_state_set).
- Ваша скелетная анимация состоит из нескольких "боун", которые вы определите и назовете в своей анимации.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-9a101460f994) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_set.htm)

## skeleton_bone_list

`skeleton_bone_list(sprite, list)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно записать (предсозданный) список DS со всеми названиями костей, используемых как часть изображения скелетной анимации. Имена будут быть струнами и затем могут быть использованы в других скелетных анимационных функциях для этих типов спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения скелета Spine для получения списка. |
| `list` | `Id.DsMap` | Обязательный | Идентификатор списка сержантов, чтобы заполучить имена костей. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can populate a (pre-created) DS list with all the names of the bones used as part of the skeletal animation sprite. The names will be strings and can then be used in the other skeleton animation bone functions for these types of sprite.

`sprite` — The sprite index of the Spine skeletal animation to get the list from.

`list` — The ID of the DS list to populate with the bone names.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-0d944e57456c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_list.htm)

## skeleton_bone_state_get

`skeleton_bone_state_get(bone, map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция собирает данные, связанные с преобразованием названной кости изображения скелетной анимации объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bone` | `String` | Обязательный | Название (как струна) кости. |
| `map` | `Id.DsMap` | Обязательный | (ранее созданная) карта DS, в которой хранятся данные о костях. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets data related to the transform of a named bone of the instance's skeletal animation sprite.

`bone` — The name (as a string) of the bone.

`map` — The (previously created) DS map that stores the bone data.

</details>

**Особенности применения**

- Ваша скелетная анимация состоит из нескольких "ботин", которые вы определите и назовете в вашей анимации, и эта функция может быть использована для получения определенных данных по названной кости в любое время.
- Возвращаемые данные по карте аналогичны данным, которые были возвращены для позовой позы, когда вы используете skeleton_bone_data_get, только сейчас у вас есть дополнительные ключи от мира.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-033607916825) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_get.htm)

## skeleton_bone_state_set

`skeleton_bone_state_set(bone, map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция собирает данные, связанные с преобразованием названной кости изображения скелетной анимации объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `bone` | `String` | Обязательный | Название (как струна) кости. |
| `map` | `Id.DsMap` | Обязательный | (ранее созданная) карта DS, в которой хранятся данные о костях. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets data related to the transform of a named bone of the instance's skeletal animation sprite.

`bone` — The name (as a string) of the bone.

`map` — The (previously created) DS map that stores the bone data.

</details>

**Особенности применения**

- Ваша скелетная анимация состоит из нескольких "ботин", которые вы определите и назовете в вашей анимации, и эта функция может быть использована для установления определенных данных для названной кости в любое время.
- Эта функция предоставляется таким образом, чтобы вы могли "перехватить" анимационные данные и модифицировать их до того, как они будут нарисованы на экране, и поэтому вы хотели бы использовать их в мероприятии Other - Aimation Update, так как это событие было запущено непосредственно перед Draw.
- Заметьте, что вы можете использовать ту же карту, которую заполнили с помощью функции skeleton_bone_state_get, даже несмотря на то, что она содержит дополнительные ключи и значения "Мира".

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-f37a8c106143) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_set.htm)

## skeleton_collision_draw_set

`skeleton_collision_draw_set(flag)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно перемещаться (true) или выключаться (false), рисуя данные о столкновении для текущего скелетного изображения, используемого в объекте. Если это включено, то очерченный ящик и точная маска обнаружения столкновения будут нарисованы в виде контуров вокруг рисунка.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Bool` | Обязательный | Переключите на true, чтобы включить рисунок, и false, чтобы выключить его. |

Подсказка имён компилятора — `skeleton_collision_draw_set(val)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function, you can toggle on (true) or off (false) drawing the collision data for the current skeletal animation sprite being used by the instance. If this is switched on, the bounding box and the precise collision mask will be drawn as outlines around the sprite.

`flag` — Set to true to turn on drawing, and false to turn it off.

</details>

**Особенности применения**

- Эта функция работает только в том случае, когда скелетный рисунок изображения обрабатывается объектом.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-787aa405804e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_collision_draw_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_collision_draw_set.htm)

## skeleton_find_slot

`skeleton_find_slot(x, y, list)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно найти какие слоты в заданном положении комнатного пространства в спрайте Spine, связанном с текущим случаем объекта. Обратите внимание, что список всегда сортируется в нисходящем порядке начиная с самого верхнего слота.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место x в комнате, чтобы проверить. |
| `y` | `Real` | Обязательный | У в комнате для проверки. |
| `list` | `Id.DsList` | Обязательный | Идентификатор списка DS, который будет скопироваться с картами DS. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find which slots are at a specified room-space position in the Spine sprite associated with the current instance. Note that the list is always sorted in descending order starting from the top-most slot.

`x` — The x position in the room to check.

`y` — The y position in the room to check.

`list` — The ID of the DS list to populate with the DS maps.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-339f6aff2cc2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_find_slot.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_find_slot.htm)

## skeleton_get_bounds

`skeleton_get_bounds(index)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция будет возвращать набор значений, связанных с любой конкретной привязочной коробкой для текущего изображения скелетной анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Ограничивающий индекс коробки для получения значений. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return an array of values associated with any given bounding box for the currently assigned skeleton animation sprite.

`index` — The bounding box index to get the values of.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-657eb200339b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_bounds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_bounds.htm)

## skeleton_get_minmax

`skeleton_get_minmax()` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает массив с общим предельным значением рамки для всех отдельных соединенных коробок, отнесенных к скелетной анимации. Возвращенный массив будет иметь 4 элемента: [0] - минимальное x положение для всех определяемых ящиков [1] - минимальное положение y для всех решающих ящиков [2] - максимальное x положение для всех решетчатых ящиков [3] - максимальное положение y для всех решающих ящиков

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return an array with the total bounding box value for all the individual bounding boxes assigned to a skeleton animation sprite. The returned array will have 4 elements: [0] - the minimum x position for all bounding boxes [1] - the minimum y position for all bounding boxes [2] - the maximum x position for all bounding boxes [3] - the maximum y position for all bounding boxes

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-897e9a7c3ac5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_minmax.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_minmax.htm)

## skeleton_get_num_bounds

`skeleton_get_num_bounds()` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит число соединенных коробок, связанных с скелетным анимацией, присвоенным объектному случаю, осуществляющему код. Затем это может быть использовано вместе с функцией skeleton_get_bounds() для извлечения данных о каждом из решающих ящиков.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the number of bounding boxes associated with the skeleton animation sprite assigned to the instance running the code. This can then be used along with the function skeleton_get_bounds() to retrieve data about each of the bounding boxes.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-aa18eb2f26be) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_num_bounds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_num_bounds.htm)

## skeleton_skin_create

`skeleton_skin_create(skin_name, base_skins)` → `Struct.SkeletonSkin`

**Статус** — Pure=`false`.

Создаёт новую кожу путем сочетания одной или нескольких кожей, определенных в спрайте изображения. Это может использоваться (например) для комбинирования нескольких кожей, определяющих различные части одежды или вспомогательные элементы на образе персонажа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `skin_name` | `String` | Обязательный | Название кожи, чтобы создать. |
| `base_skins` | `Array[String]` | Обязательный | Обнаружить названия кожи, определенные в спринтном образе для комбинирования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Creates a new skin by combining one or more skins defined in the sprite. This can be used (for example) to combine multiple skins defining different pieces of clothing or accessories on a character sprite.

`skin_name` — The name of the skin to create.

`base_skins` — Array of skin names defined in the sprite to combine.

</details>

**Особенности применения**

- Для кожи, созданной с помощью этой функции, нужно пройти struct, что она возвращается к skeleton_skin_set вместо названия кожи.
- Новая кожа создается с именем, которое вы предлагаете, и принимает список существующих кожей в скелетном анимационном образе.
- Создание таким образом кожи соответствует визуальному определению сочетания существующих кожей в виде кожаного инструмента анимации.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-e35b8b40d13a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_create.htm)

## skeleton_skin_get

`skeleton_skin_get()` → `String`

**Статус** — Pure=`true`.

С помощью скелетных анимационных изображений вы можете присвоить анимации отдельные текстуры (называемые "кожами"), используя одну анимацию для множества различных вещей. Эта функция возвращает название кожи (в качестве строки), которое в настоящее время присвоено скелетной анимации, которую вы используете.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With skeletal animation sprites, you can assign separate textures (called "skins") to the animation, thereby using one animation for multiple different things. This function will return the name of the skin (as a string) that is currently assigned to the skeletal animation sprite your instance is using.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-00edd46cecc5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_get.htm)

## skeleton_skin_list

`skeleton_skin_list(sprite, list)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно записать (прежний) список DS со всеми названиями кожи, включёнными в образ скелетной анимации. Имена будут быть струнами и затем могут быть использованы в других скелетных анимационных функциях кожи для этих типов серита.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения скелета Spine для получения списка. |
| `list` | `Id.DsList` | Обязательный | Идентификатор списка DS, который будет скопироваться с именами анимации. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can populate a (pre-created) DS list with all the names of the skins included as part of the skeletal animation sprite. The names will be strings and can then be used in the other skeleton animation skin functions for these types of sprite.

`sprite` — The sprite index of the Spine skeletal animation to get the list from.

`list` — The ID of the DS list to populate with the animation names.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c2d55d68bc60) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_list.htm)

## skeleton_skin_set

`skeleton_skin_set(skinname)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет кожу, используемую для рисования скелетной анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `skinname` | `Any` | Обязательный | Название (строка) кожи, используемой (или ссылка, возвращенная функцией skeleton_skin_create(). |

Подсказка имён компилятора — `skeleton_skin_set(skin_name)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the skin used to draw a skeletal animation sprite.

`skinname` — The name (a string) of the skin to use (or a reference returned by the skeleton_skin_create() function).

</details>

**Особенности применения**

- Для кожей, добавленной с помощью skeleton_skin_create, вы должны пройти struct, возвращенный функцией, вместо имени.
- Изображение скелетной анимации можно нарисовать с помощью различных текстуров (называемых « кожаными»), позволяющих использовать одну анимацию для различных целей.
- Эти кожа должны были быть ранее созданы и названы в вашей анимации, и это имя переводится в функцию (в качестве строки), чтобы установить спринт для использования этой кожи при нарисовке.
- Вы также можете добавить кожу по коду с использованием skeleton_skin_create.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-632fdd9ff8d4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_set.htm)

## skeleton_slot_alpha_get

`skeleton_slot_alpha_get(slot)` → `Real`

**Статус** — Pure=`true`.

С этой функцией можно получить значение альфа-отрезка вложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота, чтобы проверить, струна |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get an attachment slot alpha value.

`slot` — The slot name to check, a string

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-b628e71fcc0f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_alpha_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_alpha_get.htm)

## skeleton_slot_color_get

`skeleton_slot_color_get(slot)` → `Real`

**Статус** — американское написание, Pure=`true`.

С этой функцией можно получить цвет слота вложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота, чтобы проверить, струна |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get an attachment slot color.

`slot` — The slot name to check, a string

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-88a9586ad19f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_get.htm)

## skeleton_slot_color_set

`skeleton_slot_color_set(slot, color, alpha)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

С помощью функции можно установить цвет слота вложения и альфа, чтобы все изображения, прикрепляемые к нему, были нарисованы с этими значениями смеси.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота для установки, струна |
| `color` | `Constant.Color` | Обязательный | Цвет для установки, либо целое, либо постоянное, либо жестокое значение. |
| `alpha` | `Real` | Обязательный | Альфа установлен от 0 до 1. |

Подсказка имён компилятора — `skeleton_slot_color_set(slot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set an attachment slot color and alpha so all sprites attached to it will be drawn with these blend values.

`slot` — The slot name to set, a string

`color` — The color to set, either an integer, a constant, or a hex value.

`alpha` — The alpha to set from 0 to 1.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c509e41e8917) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_set.htm)

## skeleton_slot_colour_get

`skeleton_slot_colour_get(slot)` → `Real`

**Статус** — британское написание, Pure=`true`.

С этой функцией можно получить цвет слота вложения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота, чтобы проверить, струна |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get an attachment slot colour.

`slot` — The slot name to check, a string

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-88a9586ad19f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_get.htm)

## skeleton_slot_colour_set

`skeleton_slot_colour_set(slot, colour, alpha)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

С помощью функции можно установить цвет слота вложения и альфа, чтобы все изображения, прикрепляемые к нему, были нарисованы с этими значениями смеси. Не забывайте, что изображение объекта может иметь смешанный цвет и альфа-установку (image_blend и image_alpha), как и вложение (см. функцию skeleton_attachment_create_colour()), и таким образом окончательный цвет и альфа, который прикрепляемое изображение стержня будет представлять собой состав всех этих значений.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `slot` | `String` | Обязательный | Имя слота для установки, струна |
| `colour` | `Constant.Color` | Обязательный | Цвет для установки, либо целого, либо постоянного, либо гексического значения. |
| `alpha` | `Real` | Обязательный | Альфа установлен от 0 до 1. |

Подсказка имён компилятора — `skeleton_slot_colour_set(slot,col,alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set an attachment slot colour and alpha so all sprites attached to it will be drawn with these blend values. Keep in mind that the instance's sprite can have a blend colour and alpha setting (image_blend and image_alpha), as can the attachment (see the function skeleton_attachment_create_colour()), and so the final colour and alpha that the assigned attachment sprite for the slot will have will be a composite of all these values.

`slot` — The slot name to set, a string

`colour` — The colour to set, either an integer, a constant, or a hex value.

`alpha` — The alpha to set from 0 to 1.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c509e41e8917) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_set.htm)

## skeleton_slot_data

`skeleton_slot_data(sprite, list)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно записать (предсозданный) список DS с данными для каждого из имеющихся встроенных слотов, которые содержит анимация. Эти данные возвращаются на форуме DS-карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения скелета Spine для получения данных. |
| `list` | `Id.DsList` | Обязательный | Идентификатор списка DS, который будет скопироваться с картами DS. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can populate a (pre-created) DS list with data for each of the available attachment slots that an animation contains. This data is returned in the forum of a DS map.

`sprite` — The sprite index of the Spine skeletal animation to get the data from.

`list` — The ID of the DS list to populate with the DS maps.

</details>

**Особенности применения**

- Значения для каждого ключа будут быть струнами, и затем они могут использоваться в других скелетных вложениях для этих типов изображения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-98623484b04f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data.htm)

## skeleton_slot_data_instance

`skeleton_slot_data_instance(list)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно заполучить (прежний) список DS с данными для каждого из имеющихся слотов вложения для изображения Spine sprite, связанного с текущим объектом (включая любые изменения вложения). Эти данные возвращаются на форуме DS-карты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `list` | `Id.DsList` | Обязательный | Идентификатор списка DS, который будет скопироваться с картами DS. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can populate a (pre-created) DS list with data for each of the available attachment slots for the Spine sprite associated with the current instance (including any attachment modifications). This data is returned in the forum of a DS map.

`list` — The ID of the DS list to populate with the DS maps.

</details>

**Особенности применения**

- Значения для каждого ключа будут быть струнами, и затем они могут использоваться в других скелетных вложениях для этих типов изображения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-eebfe8d87ba5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data_instance.htm)

## skeleton_slot_list

`skeleton_slot_list(sprite, list)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно записать (прежний) список DS со всеми названиями слотов, созданных как часть изображения скелетной анимации. Имена будут быть струнами и затем могут быть использованы в других скелетных слотах для этих типов спрайтного изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения скелета Spine для получения списка. |
| `list` | `Id.DsList` | Обязательный | Идентификатор списка сержантов, чтобы заполучить имена костей. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can populate a (pre-created) DS list with all the names of the slots created as part of the skeletal animation sprite. The names will be strings and can then be used in the other skeleton animation slot functions for these types of sprite.

`sprite` — The sprite index of the Spine skeletal animation to get the list from.

`list` — The ID of the DS list to populate with the bone names.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-a014bab7d7de) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_list.htm)

## sprite_add

`sprite_add(fname, imgnum, removeback, smooth, xorig, yorig)` → `Asset.GMSprite`

**Статус** — Pure=`false`.

Загружает изображение из внешнего источника и создаёт ресурс спрайта во время игры. Аргументы задают число кадров, обработку фона и положение начала координат. Для асинхронного варианта готовность данных обрабатывают в соответствующем событии загрузки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя (путь струн файла) файла, чтобы добавить. |
| `imgnum` | `Real` | Обязательный | Использовать для указания числа анимационных кадров (1 для одного изображения или *.gif). |
| `removeback` | `Bool` | Обязательный | Указать, должны ли все пиксели с цветом фона (слева-нижний пиксель) быть прозрачными. |
| `smooth` | `Bool` | Обязательный | Указать, следует ли сглаживать края, если они прозрачны. |
| `xorig` | `Real` | Обязательный | Укажите х место происхождения в спрайте. |
| `yorig` | `Real` | Обязательный | Укажите положение y происхождения в спрайте изображения. |

Подсказка имён компилятора — `sprite_add(fname,imgnumb,removeback,smooth,xorig,yorig)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can add an image as a sprite, loading it from an external source where the image file to be loaded should always be in either *.png, *.gif, *.jpg/jpeg or *.json format (*json files are used for loading skeleton animation sprites made with Spine). If you use this function with HTML5 or are getting an image from a URL, this function will also generate an Image Loaded asynchronous event.

`fname` — The name (a string file path) of the file to add.

`imgnum` — Use to indicate the number of sub-images (1 for a single image or for a *.gif).

`removeback` — Indicates whether to make all pixels with the background colour (left-bottom pixel) transparent.

`smooth` — Indicates whether to smooth the edges if transparent.

`xorig` — Indicate the x position of the origin in the sprite.

`yorig` — Indicate the y position of the origin in the sprite.

</details>

**Особенности применения**

- В зависимости от выбранной платформы вы можете сохранить и загрузить файлы. Дополнительная информация приведена в Файловой системе.
- ПРИМЕЧАНИЕ, когда вы загружаете изображение спрайта в GameMaker, вы должны помнить удалить его снова (с sprite_delete), когда в этом больше нет необходимости, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разрушит ее.
- TIP См. второй пример кода на странице buffer_base64_encode для примера о том, как преобразовать файл изображения в URL данных.
- В параметре имени изображение может быть определено двумя различными способами:
- Все изображения, которые должны быть превращены в анимированные спрайтные изображения, за исключением *.gif, должны иметь формат полоски:
- Изображение в этом формате будет разделено на число анимационных рам, указанных в аргументе имгнума, согласно правилу ширины изображения = ширина полосы/подснимки.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-af0936341d0c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add.htm)

## sprite_add_ext

`sprite_add_ext(fname, imgnum, xorig, yorig, prefetch)` → `Asset.GMSprite`

**Статус** — Pure=`false`.

С помощью функции можно асинхронно добавить изображение как спринтное изображение, загружая его из внешнего источника, где файл изображения должен всегда быть в либо *.png, *.gif, *.jpg/jpeg или *.json формат (*Json файлы используются для загрузки скелета анимации, сделанной с помощью Spine). Эта функция будет генерировать снимок загруженного асинхронного события при загрузке скрита.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя (путь струн файла) файла, чтобы добавить. |
| `imgnum` | `Real` | Обязательный | Использовать для указания числа анимационных кадров (1 для одного изображения или *.gif). |
| `xorig` | `Real` | Обязательный | Укажите х место происхождения в спрайте. |
| `yorig` | `Real` | Обязательный | Укажите положение y происхождения в спрайте изображения. |
| `prefetch` | `Bool` | Обязательный | Указывает, нужно ли загружать изображение спрайта в память GPU. |

Подсказка имён компилятора — `sprite_add_ext(fname,imgnumb,xorig,yorig,prefetch)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can asynchronously add an image as a sprite, loading it from an external source where the image file to be loaded should always be in either *.png, *.gif, *.jpg/jpeg or *.json format (*json files are used for loading skeleton animation sprites made with Spine). This function will generate an Image Loaded asynchronous event when the sprite has been loaded.

`fname` — The name (a string file path) of the file to add.

`imgnum` — Use to indicate the number of sub-images (1 for a single image or for a *.gif).

`xorig` — Indicate the x position of the origin in the sprite.

`yorig` — Indicate the y position of the origin in the sprite.

`prefetch` — Indicates whether the sprite should be loaded to GPU memory.

</details>

**Особенности применения**

- Примечание Файлы Spine JSON поддерживаются только для локальных файлов, а не для файлов, запрашиваемых через HTTP (так же, как и для sprite_add).
- Это асинхронная версия sprite_add; вместо того, чтобы блокировать исполнение кода и тем самым заморозить игру, она продолжает выполнять код игры после вызова функции и запускает асинхронное событие с загруженным изображением после полной загрузки.
- Поддержанные форматы файлов изображений - PNG, JPEG, GIF, QOIF и Spine JSON (в файлах Spine JOSN требуется, чтобы их атлас и файлы изображений были размещены рядом с ними).

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c03eaa7a0783) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_ext.htm)

## sprite_add_from_surface

`sprite_add_from_surface(index, surface, x, y, w, h, removeback, smooth)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция работает точно так же, как sprite_create_from_surface() только вместо создания нового спрайта из области индексированной поверхности, которую вы выбираете, она добавляет определенную площадь поверхности как новую анимацию рамы к ранее созданному спрайте.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для добавления нового изображения. |
| `surface` | `Id.Surface` | Обязательный | Индекс поверхности, с которой получается изображение. |
| `x` | `Real` | Обязательный | Место, из которого можно скопировать x. |
| `y` | `Real` | Обязательный | У, из которого можно скопировать. |
| `w` | `Real` | Обязательный | Ширина зоны, подлежащей копированию (с точки x). |
| `h` | `Real` | Обязательный | Высота зоны, подлежащей копированию (с точки зрения y). |
| `removeback` | `Bool` | Обязательный | Указать, должны ли все пиксели с цветом фона (слева-нижний пиксель) быть прозрачными. |
| `smooth` | `Bool` | Обязательный | Указал, следует ли сглаживать края. |

Подсказка имён компилятора — `sprite_add_from_surface(ind,id,x,y,w,h,removeback,smooth)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function works in exactly the same way as sprite_create_from_surface() only instead of creating a new sprite from the area of the indexed surface that you select, it adds the defined area of the surface as a new sub-image to a previously created sprite.

`index` — The index of the sprite to add the new image to.

`surface` — The index of the surface from which the get the image.

`x` — The x position to copy from.

`y` — The y position to copy from.

`w` — The width of the area to be copied (from the x position).

`h` — The height of the area to be copied (from the y position).

`removeback` — Indicates whether to make all pixels with the background colour (left-bottom pixel) transparent.

`smooth` — Indicates whether to smooth the edges.

</details>

**Особенности применения**

- Эта функция будет работать только с поверхностями, использующими формат surface_rgba8unorm (по умолчанию).
- Следует отметить, что память, использованная при добавлении такого изображения, будет больше, чем вы можете ожидать.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-3f0e4958a033) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_from_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_from_surface.htm)

## sprite_assign

`sprite_assign(index, sprite)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция принимает два ранее созданных (или включённых) индексов изображения и копирует изображение от одного к другому. Таким образом вы можете копировать (или "клан") одно изображение в другой индекс. Заметьте, что вы не можете скопировать в игровой актив. Вы должны были создать спрайте для копирования ранее с использованием функций sprite_add() или sprite_duplicate().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта, который должен быть скопирован (т.е. переписаны). |
| `sprite` | `Asset.GMSprite` | Обязательный | Скопировать изображение спрайта. |

Подсказка имён компилятора — `sprite_assign(ind,source)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function takes two previously created (or included) sprite indexes, and copies the image from one to the other. In this way you can copy (or "clone") one sprite into another index. Note that you cannot copy to a game asset. You have to have created the sprite to be copied to previously using the sprite_add() or sprite_duplicate() functions.

`index` — The index of the sprite to be copied to (i.e.: overwritten).

`sprite` — The sprite to be copied from.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-527dd8dab918) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_assign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_assign.htm)

## sprite_collision_mask

`sprite_collision_mask(ind, sepmasks, bboxmode, bbleft, bbtop, bbright, bbbottom, kind, tolerance)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить свойства маски обнаружения столкновения, которую должен иметь спринт. Если вы выбираете либо автоматический (0) или полный образ (1) в качестве режима ограниченного шаблона, то отдельные значения в блоке могут быть установлены на 0. Однако для определённой пользователем маски (2) вам придется установить эти значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта, чтобы установить ограничивающую коробку. |
| `sepmasks` | `Bool` | Обязательный | Создавать ли маски для каждого подвида спрайта (т.е. |
| `bboxmode` | `Real` | Обязательный | Какой режим должен использоваться. 0 = автоматически, 1 = полный образ, 2 = определенный пользователем. |
| `bbleft` | `Real` | Обязательный | Максимальное левое положение регулирующего ящика. |
| `bbtop` | `Real` | Обязательный | Максимальное верхнее положение регулирующего ящика. |
| `bbright` | `Real` | Обязательный | Максимальное правое положение регулирующего ящика. |
| `bbbottom` | `Real` | Обязательный | Максимальное нижнее положение регулирующего ящика. |
| `kind` | `Constant.CollisionMask` | Обязательный | Тип маски, постоянная. |
| `tolerance` | `Real` | Обязательный | Указал допуск в значении транспарентности (0 = нет допуска, 255 = полный допуск). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the properties of the collision mask that a sprite should have. If you select either automatic (0) or full image (1) as the bounding box mode then the individual bounding box values can be set to 0. However, for a user-defined mask (2) you will have to set these values.

`ind` — The index of the sprite to set the bounding box of.

`sepmasks` — Whether to create collision masks for each sub-image of the sprite (true), or one mask for all (false).

`bboxmode` — What kind of bounding box to use. 0 = automatic, 1 = full image, 2 = user-defined.

`bbleft` — The maximum left position of the bounding box.

`bbtop` — The maximum top position of the bounding box.

`bbright` — The maximum right position of the bounding box.

`bbbottom` — The maximum bottom position of the bounding box.

`kind` — The kind of mask, a constant.

`tolerance` — Indicates the tolerance in the transparency value (0 = no tolerance, 255 = full tolerance).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не позволяет использовать маску для обнаружения удара с помощью вращенного прямоугольника.
- ПРИМЕЧАНИЕ Спринтные изображения могут использоваться только в bboxmode_fullimage и bboxmode_manual режимах, используя bboxkind_rectangular в любом режиме или bboxkind_spine только в режиме полного изображения.
- ПРИМЕЧАНИЕ Эта функция будет работать только над добавленными спрайтными изображениями или дублированными спрей изображениями, а не непосредственно с предпроизводимыми активами. Вы можете дублировать скрипчатые изображения с помощью функции sprite_duplicate().
- Вы можете предложить один из следующих режимов bbox для аргументации bboxmode:
- Если вы выбираете автоматический или полный образ в качестве режима ограниченного блока, то отдельные значения рамочки могут быть установлены на 0.
- Установление маски такого типа устанавливает общую форму самой маски, но при этом следует отметить, что для решения проблемы столкновений потребуется больше мощности по обработке, чем прямоугольная маска, с последующим снижением эффективности.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-d8d46e948847) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_collision_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_collision_mask.htm)

## sprite_create_from_surface

`sprite_create_from_surface(index, x, y, w, h, removeback, smooth, xorig, yorig)` → `Asset.GMSprite`

**Статус** — Pure=`false`.

С помощью функции можно создать изображение спермы с ранее инициализированной поверхности (идентификационное значение индекса поверхности возвращается, когда вы создаете поверхность с использованием surface_create()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Id.Surface` | Обязательный | Индекс поверхности, который должен быть создан. |
| `x` | `Real` | Обязательный | Место, из которого можно скопировать x. |
| `y` | `Real` | Обязательный | У, из которого можно скопировать. |
| `w` | `Real` | Обязательный | Ширина зоны, подлежащей копированию (с точки x). |
| `h` | `Real` | Обязательный | Высота зоны, подлежащей копированию (с точки зрения y). |
| `removeback` | `Bool` | Обязательный | Указать, должны ли все пиксели с цветом фона (слева-нижний пиксель) быть прозрачными. |
| `smooth` | `Bool` | Обязательный | Указал, следует ли сглаживать края. |
| `xorig` | `Real` | Обязательный | Указывает х место происхождения в спрайте. |
| `yorig` | `Real` | Обязательный | Указывает y место происхождения в спрайте изображения. |

Подсказка имён компилятора — `sprite_create_from_surface(id,x,y,w,h,removeback,smooth,xorig,yorig)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a sprite from a previously initialised surface (the surface index ID value is returned when you create the surface using surface_create()).

`index` — The index of the surface to create from.

`x` — The x position to copy from.

`y` — The y position to copy from.

`w` — The width of the area to be copied (from the x position).

`h` — The height of the area to be copied (from the y position).

`removeback` — Indicates whether to make all pixels with the background colour (left-bottom pixel) transparent.

`smooth` — Indicates whether to smooth the edges.

`xorig` — Indicates the x position of the origin in the sprite.

`yorig` — Indicates the y position of the origin in the sprite.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, когда вы создаёте спринтное изображение в GameMaker с помощью этого метода, вы должны помнить удалить его снова (с sprite_delete()), если в этом больше нет необходимости, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разрушит ее.
- Эта функция будет работать только с поверхностями, использующими формат surface_rgba8unorm (по умолчанию).
- При включении возврата альфа-канал исходной поверхности игнорируется и GameMaker выбирает цвет нижней левой пикселя на поверхности в качестве "бокового цвета".
- Если вы позволите убрать аргумент, вы также можете захотеть GameMaker чтобы сгладить края спрайта, установив аргумент "скромный" до true.
- Наконец вы можете также указать происхождение x и y для изображения спрайта.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-30fca019ad77) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_create_from_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_create_from_surface.htm)

## sprite_delete

`sprite_delete(index)` → `Bool`

**Статус** — Pure=`false`.

Эта функция удалит спрайт из игры, освободив любую память, которая была зарезервирована для нее. Это не может быть использовано для удаления спрайтных изображений, которые включены в игру как часть активов в Asset Browser.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта подлежит исключению. |

Подсказка имён компилятора — `sprite_delete(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will delete a sprite from the game, freeing any memory that was reserved for it. This cannot be used to delete sprites that are included in the game as part of the assets in the Asset Browser.

`index` — The index of the sprite to be deleted.

</details>

**Особенности применения**

- Это не может быть использовано для удаления спрайтных изображений, которые включены в игру как часть активов Asset Browser.
- ПРИМЕЧАНИЕ Удаление изображения спрайта в одном и том же случае после рисования изображения спрайта может привести к тому, что изображение спрайта не будет рисовать эту раму. Работайте вокруг этого, удаляя изображение спрайта в более позднем случае или в другой рамке, где изображение спрайта не нарисовано.
- Эта функция будет возвращена true, если изображение спрайта было успешно удалено, или false в случае неправильного изображения спрайта (например, оно уже было удалено).

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-cf106b695446) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_delete.htm)

## sprite_duplicate

`sprite_duplicate(index)` → `Asset.GMSprite`

**Статус** — Pure=`false`.

Эта функция возвращает индекс вновь созданного спрайта, который является дубликатом (копией) одного ввода в качестве аргумента "индекс". Если функция не работает, -1 возвращается.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта должен дублироваться. |

Подсказка имён компилятора — `sprite_duplicate(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the index of a newly created sprite that is a duplicate (copy) of the one input as the "index" argument. If the function fails, -1 is returned.

`index` — The index of the sprite to duplicate.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, когда вы дублируете изображение спрайта в GameMaker, вы должны помнить удалить его снова (с sprite_delete), когда в нем больше нет необходимости, в противном случае существует риск утечки памяти, которая замедлит вашу игру и в конечном итоге разрушит ее.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-92333a24bf0e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_duplicate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_duplicate.htm)

## sprite_exists

`sprite_exists(index)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, существует ли в рамках осуществляемого проекта изображение sprite с указанным индексом или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для проверки. |

Подсказка имён компилятора — `sprite_exists(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether a sprite with the specified index exists or not in the project being run.

`index` — The index of the sprite to check.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-fa49804d5f1f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_exists.htm)

## sprite_flush

`sprite_flush(ind)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно удалить указанную страницу текстуры для данного спрайтного изображения из памяти текстуры. Обратите внимание, что функция будет возвращена -1, если смыв не поддерживается выбранным активом, или она возвратит 0, если все работает правильно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс (наименование активов) актива спрайта изображения для промывки |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can remove the given texture page for the given sprite from texture memory. Note that the function will return -1 if flush is not supported for the chosen asset, or it will return 0 if all worked correctly.

`ind` — The index (asset name) of the sprite asset to flush

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если страница текстуры используется в другом месте комнаты (с помощью другого примера объекта, фона и т.д.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.
- Вы подаете спрайт (как определено при создании спрайта), и страница текстуры, которую она будет отведена, будет удалена из памяти текстуры.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-618c9cdef14a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush.htm)

## sprite_flush_multi

`sprite_flush_multi(array)` → `Real`

**Статус** — Pure=`false`.

Эта функция удаляет любое количество страниц текстуры для данных спрайтных изображений из памяти текстуры. Обратите внимание, что функция будет возвращена -1, если флеш не поддерживается для выбранных ресурсов, или она возвратит 0, если все работает правильно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array[Asset.GMSprite]` | Обязательный | Распечатка с помощью спрайтных индексов изображений, чтобы смыть |

Подсказка имён компилятора — `sprite_flush_multi(indarray)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes any number of texture pages for the given sprites from texture memory. Note that the function will return -1 if flush is not supported for the chosen resources, or it will return 0 if all worked correctly.

`array` — Array with the sprite indices to flush

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если одна из страниц текстуры используется в другом месте комнаты (в другом объектном примере рисунок, фон и т.д.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.
- Вы поставляете спрайтные изображения в виде массива, и страницы текстуры, для которых они предназначены, будут удалены из памяти текстуры.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-cc89923df680) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush_multi.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush_multi.htm)

## sprite_get_bbox_bottom

`sprite_get_bbox_bottom(ind)` → `Real`

**Статус** — Pure=`true`.

Данная функция возвращает относительное положение нижней части окна, связывающего изображение sprite. Это значение указывается как относительное значение, основанное на верхнем левом углу актива изображения спрайта основания (0, 0). Это то же значение, что и в редакторе sprite изображения для свойств маски обнаружения столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the relative position of the bottom of the sprite bounding box. This value is given as a relative value based on the upper left corner of the base sprite asset being (0, 0). it is the same value as can be found in the sprite editor for the collision mask properties.

`ind` — The index of the sprite to check.

</details>

**Особенности применения**

- Это значение приводится в качестве относительного значения, основанного на верхнем левом углу актива спрайта основания (0, 0). Это то же значение, которое можно найти в Sprite Editor для характеристик маски обнаружения столкновения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-a1370c6e3916) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_bottom.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_bottom.htm)

## sprite_get_bbox_left

`sprite_get_bbox_left(ind)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает относительное положение левой части решетчатого окна изображения. Это значение указывается как относительное значение, основанное на верхнем левом углу спрайта (0, 0). Это то же значение, что и в редакторе sprite изображения для характеристик маски обнаружения столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the relative position of the left of the sprite bounding box. This value is given as a relative value based on the upper left corner of the base sprite asset being (0, 0). it is the same value as can be found in the sprite editor for the collision mask properties.

`ind` — The index of the sprite to check.

</details>

**Особенности применения**

- Значение указывается как относительное значение, основанное на верхнем левом углу основного спрайта (0, 0). Это то же значение, которое можно найти в Sprite Editor для характеристик маски обнаружения столкновения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-2fb1d692fb09) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_left.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_left.htm)

## sprite_get_bbox_mode

`sprite_get_bbox_mode(ind)` → `Constant.BBoxMode`

**Статус** — Pure=`true`.

Эта функция возвращает текущий "режим" для расчетов в определяемом ящике.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current "mode" for the bounding box calculations.

`ind` — The index of the sprite to check.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-5a15a0dac08a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_mode.htm)

## sprite_get_bbox_right

`sprite_get_bbox_right(ind)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает относительное положение справа от решетчатого окна изображения. Это значение указывается как относительное значение, основанное на верхнем левом углу актива спрайта основания (0, 0). Это то же значение, которое можно найти в редакторе спрайте изображения для свойств маски обнаружения столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the relative position of the right of the sprite bounding box. This value is given as a relative value based on the upper left corner of the base sprite asset being (0, 0). it is the same value as can be found in the sprite editor for the collision mask properties.

`ind` — The index of the sprite to check.

</details>

**Особенности применения**

- Это значение приводится в качестве относительного значения, основанного на верхнем левом углу актива спрайта основания (0, 0). Это то же значение, которое можно найти в Sprite Editor для характеристик маски обнаружения столкновения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-dc912b037645) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_right.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_right.htm)

## sprite_get_bbox_top

`sprite_get_bbox_top(ind)` → `Real`

**Статус** — Pure=`true`.

Данная функция возвращает относительное положение верхнего окна спрайтного изображения. Это значение указывается как относительное значение, основанное на верхнем левом углу спрайта снимка основания (0, 0). Это то же значение, которое можно найти в редакторе спрайте изображения для свойств маски обнаружения столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для проверки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the relative position of the top of the sprite bounding box. This value is given as a relative value based on the upper left corner of the base sprite asset being (0, 0). it is the same value as can be found in the sprite editor for the collision mask properties.

`ind` — The index of the sprite to check.

</details>

**Особенности применения**

- Это значение приводится в качестве относительного значения, основанного на верхнем левом углу актива спрайта основания (0, 0). Это то же значение, которое можно найти в Sprite Editor для характеристик маски обнаружения столкновения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-80bb6464f9fb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_top.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_top.htm)

## sprite_get_convex_hull

`sprite_get_convex_hull(index, [max_pts], [subimg])` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция используется для создания точек выпуклого корпуса для данного спрайта изображения. Функция возвращает набор реальных значений, определяющих точки выпуклого корпуса.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для создания выпуклого корпуса. |
| `max_pts` | `Real` | Необязательный | Используйте этот параметр для указания максимального числа точек, которые могут быть возвращены. (Если вы намерены создать форму физики многоугольника из точек, то максимум 32) |
| `subimg` | `Real` | Необязательный | Использовать этот параметр для указания конкретного подиндекса изображения sprite для использования (по умолчанию до 0) |

Подсказка имён компилятора — `sprite_get_convex_hull(ind,[max_pts],[subimg])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to generate the points of a convex hull for the given sprite. The function returns an array of reals defining the points of the convex hull.

`index` — The index of the sprite to generate the convex hull of.

`max_pts` — Use this parameter to specify the maximum number of points that can be returned. (If you are intending to generate a physics polygon shape from the points the maximum is 32)

`subimg` — Use this parameter to specify a specific sprite sub-index to use (defaults to 0)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Функция возвращает точки в порядке против часовой стрелки. Если вы используете эти точки для создания многоугольного крепления для использования с двигателем физики, вам нужно пройти их в обратном направлении, чтобы указать их в порядке часовой стрелки.
- Изображение может быть добавлено с помощью "The Asset Browser", или с помощью одной из функций в режиме работы, используя sprite_add или одну из других функций для создания спрайтных изображений в режиме работы.
- Выпуклый корпус — это набор точек, которые как можно ближе окружают пиксели спрайта.
- Возвращенный массив содержит координаты (x, y) точек попарными, например элемент 0 содержит координаты х первой точки и элемент 1 его координаты y, элемент 2 содержит координаты х второй точки и элемент 3 его координаты y и т.д.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-9abccc71b19c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_convex_hull.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_convex_hull.htm)

## sprite_get_height

`sprite_get_height(index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти высоту спрайтного актива, без трансформаций, в пикселях.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для определения высоты. |

Подсказка имён компилятора — `sprite_get_height(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the height of the base sprite asset, with no transforms, in pixels.

`index` — The index of the sprite to find the height of.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-54ce2cb267a4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_height.htm)

## sprite_get_info

`sprite_get_info(index)` → `Struct.SpriteInfo`

**Статус** — Pure=`true`.

Эта функция используется для извлечения информации для данного спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для получения информации. |

Подсказка имён компилятора — `sprite_get_info(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve information for the given sprite.

`index` — The index of the sprite to get the information for.

</details>

**Особенности применения**

- Эта дополнительная переменная доступна только для (обычных) спрайтов Bitmap:
- Эти дополнительные переменные имеются только для изображений соусом:
- ПРИМЕЧАНИЕ для спрайтных изображений, не содержащих растягиваемых рам, frame_info будет undefined, что означает отсутствие массива.
- ПРИМЕЧАНИЕ: Просьба ознакомиться с документацией по спайну для получения дополнительной информации о внутренних переменных Спины.
- * ПРИМЕЧАНИЕ Темно-цветные переменные доступны только в том случае, если слот установлен на Tint Black.
- Функция возвращает struct со следующими переменными:

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-fac8996d6386) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_info.htm)

## sprite_get_name

`sprite_get_name(index)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя как строку указанного спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта, чтобы получить название. |

Подсказка имён компилятора — `sprite_get_name(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name as a string of the specified sprite.

`index` — The index of the sprite to get the name of.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c19312e01e61) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_name.htm)

## sprite_get_nineslice

`sprite_get_nineslice(ind)` → `Struct`

**Статус** — Pure=`true`.

Эта функция возвращает Nine Slice struct для спрайтного изображения, содержащего все его свойства, установленные в Sprite Editor или используя sprite_set_nineslice().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения, из которого будет извлечена девятая строка struct |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the Nine Slice struct for a sprite, containing all its Nine Slice properties as set in the Sprite Editor or using sprite_set_nineslice().

`ind` — The index of the sprite from which the Nine Slice struct will be retrieved

</details>

**Особенности применения**

- Если в поставляемом спрайте нет 9-ой строчки struct, то новый struct с свойствами по умолчанию будет создан для спрайтного изображения и возвращен.
- Изменение любых значений в этом struct изменит свойства 9-ой скрипки оригинального спрайта, что повлияет на любые будущие команды, сделанные с помощью этого спрайтного изображения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-42aa78a8d8bd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_nineslice.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_nineslice.htm)

## sprite_get_number

`sprite_get_number(index)` → `Real`

**Статус** — Pure=`true`.

Спрайт должен иметь по крайней мере одну анимацию, и эта функция вернет как раз то количество, которое у него есть.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта. |

Подсказка имён компилятора — `sprite_get_number(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

A sprite has to have at least one sub-image and this function will return just how many it has.

`index` — The index of the sprite.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-0863b96ba950) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_number.htm)

## sprite_get_speed

`sprite_get_speed(index)` → `Real`

**Статус** — Pure=`true`.

Функция служит для извлечения скорости спрайта изображения, как она определена для sprite applicate в Sprite Editor. Обратите внимание, что значение возврата будет различным в зависимости от типа скорости, который был применен в Sprite Editor, либо в рамках на вторую, либо в рамках на одну игру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для получения скорости |

Подсказка имён компилятора — `sprite_get_speed(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the sprite speed as defined for the sprite asset in the Sprite Editor. Note that the return value will be different depending on the type of speed that was applied in the Sprite Editor, either Frames Per Second, or Frames Per Game Frame.

`index` — The index of the sprite to get the speed of

</details>

**Особенности применения**

- Вы можете узнать, какой тип скорости анимации использовался при определении спрайта изображения с использованием функции sprite_get_speed_type(), и вы можете установить скорость и тип анимации с помощью функции sprite_set_speed().

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-49acb6391416) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed.htm)

## sprite_get_speed_type

`sprite_get_speed_type(index)` → `Constant.SpriteSpeed`

**Статус** — Pure=`true`.

Функция служит для извлечения спрайтного типа анимации изображения, определенного для спрайта в Sprite Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для получения типа анимации |

Подсказка имён компилятора — `sprite_get_speed_type(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the sprite animation type as defined for the sprite asset in the Sprite Editor.

`index` — The index of the sprite to get the animation type of

</details>

**Особенности применения**

- Следующие два примера иллюстрируют разницу, которую это может внести при расчете скорости анимации для спрайта:
- Вы можете выяснить, какое значение скорости, используемое для спрайта изображения, использовало функцию sprite_get_speed(), и вы можете установить скорость и тип анимации с помощью функции sprite_set_speed().

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-d9461a42bb63) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed_type.htm)

## sprite_get_texture

`sprite_get_texture(spr, subimg)` → `Pointer.Texture`

**Статус** — Pure=`true`.

Эта функция возвращает специальный указатель для страницы спрайтной текстуры изображения. Это значение может быть использовано для других функций рисования, в частности для 2D примитивных функций, а также функций программы GPU.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `spr` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для использования. |
| `subimg` | `Real` | Обязательный | Анимационный рамок спрайта для использования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a special pointer for the sprite texture page. This value can then be used in other draw functions, particularly in the 2D primitive functions, as well as the Shader functions.

`spr` — The index of the sprite to use.

`subimg` — The sub-image of the sprite to use.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-6fb10e9fc36d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_texture.htm)

## sprite_get_tpe

`sprite_get_tpe(sprite, index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает особое значение, которое относится к положению данного спрайта изображения и анимации на странице текстуры, используемой вашей игрой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Указатель рисунка для поиска строки текстуры. |
| `index` | `Real` | Обязательный | Индекс изображения спрайта. |

Подсказка имён компилятора — `sprite_get_tpe(index,subindex)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return a special value that relates to the position of the given sprite and sub-image on the texture page used by your game.

`sprite` — The index of the sprite to find the texture page entry of.

`index` — The image index of the sprite.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-0a1d3ef85d43) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_tpe.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_tpe.htm)

## sprite_get_uvs

`sprite_get_uvs(sprite, subimage)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает массив с координатами ультрафиолетового излучения и другими данными для текстуры спрайтной анимации на странице текстуры. Функция возвращает массив со следующими 8 элементами: [0] = левый [1] = верхний [2] = правый [3] = нижний [4] = количество пикселей, которые компилятор актива вырезал из левой стороны изображения [5] = количество пикселей, которые составитель актива вырезал с верхней стороны изображения спрайта [6] = нормализованный процент пикселей данных от ширины оригинального спрайта, которые были сохранены на странице текстуры [7] = нормализованная процентная доля пиксельных данных от высоты оригинального спрайта изображения которые были сохранены на странице текстуры

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `sprite` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для использования. |
| `subimage` | `Real` | Обязательный | Анимационный рамок спрайта для использования. |

Подсказка имён компилятора — `sprite_get_uvs(spr,subimg)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns an array with the UV coordinates and other data for the texture of the sprite sub-image on the texture page. The function returns an array with the following 8 elements: [0] = left [1] = top [2] = right [3] = bottom [4] = amount of pixels the asset compiler has trimmed from the sprite's left side [5] = amount of pixels the asset compiler has trimmed from the sprite's top side [6] = normalised percentage of pixel data from the original sprite's width that has been saved to the texture page [7] = normalised percentage of pixel data from the original sprite's height that has been saved to the texture page

`sprite` — The index of the sprite to use.

`subimage` — The sub-image of the sprite to use.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не будет работать с изображениями серита векторов или скелетной анимации.
- Затем этот массив может использоваться в других производных функциях, особенно при работе в 3D или с использованием примитивных функций, а также при работе с функциями программы GPU.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-673e1460a48e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_uvs.htm)

## sprite_get_width

`sprite_get_width(index)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно найти ширину изображения базового актива, без трансформаций, в пикселях.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для определения ширины. |

Подсказка имён компилятора — `sprite_get_width(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the width of the base asset sprite, with no transforms, in pixels.

`index` — The index of the sprite to find the width of.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-a87bd1977be8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_width.htm)

## sprite_get_xoffset

`sprite_get_xoffset(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает x выравнивание происхождения данного спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для поиска xoffset. |

Подсказка имён компилятора — `sprite_get_xoffset(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the x offset of the origin of the given sprite.

`index` — The index of the sprite to find the xoffset of.

</details>

**Особенности применения**

- Когда вы определяете спрайт в Sprite Editor, вам нужно установить происхождение этого спрайта.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-2c323949a99d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_xoffset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_xoffset.htm)

## sprite_get_yoffset

`sprite_get_yoffset(index)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает y выравнивание происхождения данного спрайта изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для поиска яффсета. |

Подсказка имён компилятора — `sprite_get_yoffset(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the y offset of the origin of the given sprite.

`index` — The index of the sprite to find the yoffset of.

</details>

**Особенности применения**

- Когда вы определяете спрайт в Sprite Editor, вам нужно установить происхождение этого спрайта.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c17cb2e868ff) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_yoffset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_yoffset.htm)

## sprite_merge

`sprite_merge(ind1, ind2)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция объединит спрайт, индексируемый в аргументе 1 ("ind2"), с тем, который индексируется в аргументе 0 ("ind1"). Сами изображения не объединены, но скорее индексы изображений объединены, и подснимки из спрайта "ind2" приложены к изображениям "ind1", т.е. они добавляются в конце. Заметьте, что если спрайтные изображения различны по размерам, то приложенные спрайтные изображения растягиваются для размера изображения "ind1".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind1` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для слияния. |
| `ind2` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения, который ind1 должен быть объединен с. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will merge the sprite indexed in argument 1 ("ind2") with that which is indexed in argument 0 ("ind1"). The images themselves are NOT merged together, but rather the image indices are merged, with the sub images from sprite "ind2" appended onto those of sprite "ind1", i.e.: they are added on at the end. Note that if the sprites are different sizes, then the appended sprites are stretched to fit the image size for "ind1".

`ind1` — The index of the sprite to merge.

`ind2` — The index of the sprite that ind1 is to be merged with.

</details>

**Особенности применения**

- Обратите внимание, что ни интегрируемый в игровой актив, ни фотографический актив, предназначенный для слияния, не могут быть одним из оригинальных игровых ресурсов. Вы должны использовать sprite_duplicate() сначала для создания двух новых ресурсов (если вы объединяете в себя игровые активы), а затем объединить их.
- ПРИМЕЧАНИЕ Эта функция полезна только для биткартографических изображений и не будет работать с SWF или JSPON (Spine) спрайтных изображений.
- Это изменение является постоянным, и с момента, когда вы используете эту функцию, пока игра не будет закрыта или спрайте изображения удалены, спрайт, который сливается, будет изменен, однако спрайт, с которым он сливается, останется неизменным.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-ba1bed880614) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_merge.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_merge.htm)

## sprite_nineslice_create

`sprite_nineslice_create()` → `Struct`

**Статус** — Pure=`false`.

Эта функция используется для создания Nine Slice struct, которая может быть изменена и затем применена к спрайтному имиджу.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to create a Nine Slice struct which can be modified and then applied to a sprite.

</details>

**Особенности применения**

- Девять срезов — это метод, используемый для масштабирования прямоугольных изображений для сохранения деталей, чтобы они сохраняли свою оригинальную форму после масштабирования.
- Содержание возвращенных struct подробно изложено на этой странице.
- Вы можете сохранить это struct в переменной, изменить его свойства и применить его к любым спринтным изображениям с использованием sprite_set_nineslice().

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-8b13dbc9166f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_nineslice_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_nineslice_create.htm)

## sprite_prefetch

`sprite_prefetch(ind)` → `Real`

**Статус** — Pure=`false`.

Функция служит для предварительного оформления (поместить в текстурную память) страницы текстуры с данным спрайтным изображением. Обратите внимание, что функция будет возвращена -1, если предварительная установка не поддерживается для выбранного актива или целевая платформа HTML5, или она возвратит 0, если все работает правильно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения для получения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to prefetch (place into texture memory) a texture page with the given sprite. Note that the function will return -1 if prefetch is not supported for the chosen asset or the target platform is HTML5, or it will return 0 if all worked correctly.

`ind` — The sprite index to fetch

</details>

**Особенности применения**

- Существует хит по производительности, когда текстура загружается в текстурную память на большинстве устройств, поэтому рекомендуется звонить Note_Sprite_Prefetch_To_Avoid_Performance_Hit на любой требуемой графике в начале уровня, чтобы избежать любых лотков.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-cd27d1cd933f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch.htm)

## sprite_prefetch_multi

`sprite_prefetch_multi(array)` → `Real`

**Статус** — Pure=`false`.

Функция служит для предварительного оформления (поместить в текстурную память) ряда страниц текстуры, которые содержат данные спрайтных изображений. Обратите внимание, что функция будет возвращена -1, если предварительная версия не поддерживается для выбранного актива или целевая платформа HTML5, или она возвратит 0, если все работает правильно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `array` | `Array[Asset.GMSprite]` | Обязательный | Распечатка с помощью спрайтных индексов изображений для получения |

Подсказка имён компилятора — `sprite_prefetch_multi(indarray)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to prefetch (place into texture memory) a number of texture pages that contain the sprites given. Note that the function will return -1 if prefetch is not supported for the chosen asset or the target platform is HTML5, or it will return 0 if all worked correctly.

`array` — Array with the sprite indices to fetch

</details>

**Особенности применения**

- Существует хит по производительности, когда текстура загружается в текстурную память на большинстве устройств, поэтому рекомендуется звонить Note_Sprite_Prefetch_To_Avoid_Performance_Hit на любой требуемой графике в начале уровня, чтобы избежать любых лотков.
- Это не работает на HTML5 в случае отключения WebGL или отсутствия поддержки со стороны браузера. В HTML можно или установить, что требуется в HTML5 Game Опционах в графических параметрах.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-bad40f2d1f99) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch_multi.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch_multi.htm)

## sprite_replace

`sprite_replace(ind, fname, imgnumb, removeback, smooth, xorig, yorig)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция работает почти точно так же, как sprite_add(), только вместо того, чтобы возвращать индекс спрайта, который вы импортируете, она перезаписывает ранее созданный индекс спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс спрайта для постоянной замены. |
| `fname` | `String` | Обязательный | Имя файла изображения для создания нового спрайта. |
| `imgnumb` | `Real` | Обязательный | Количество рам спрайтного изображения будет разрезано на горизонтальное. 1 = одно изображение *.gif. |
| `removeback` | `Bool` | Обязательный | Указать, должны ли все пиксели с цветом фона (слева-нижний пиксель) быть прозрачными. |
| `smooth` | `Bool` | Обязательный | Указал, следует ли сглаживать края. |
| `xorig` | `Real` | Обязательный | Координаты x происхождения по отношению к верхнему левому углу изображения. |
| `yorig` | `Real` | Обязательный | Координаты y происхождения по отношению к верхнему левому углу изображения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function works in almost the exact same manner as sprite_add(), only instead of returning the index of the sprite you are importing, it overwrites a previously created sprite index.

`ind` — The index of the sprite to permanently replace.

`fname` — The filename of the image to make the new sprite.

`imgnumb` — The number of frames the sprite will be cut up into horizontally. 1 = one single image / *.gif.

`removeback` — Indicates whether to make all pixels with the background colour (left-bottom pixel) transparent.

`smooth` — Indicates whether to smooth the edges.

`xorig` — The x coordinate of the origin, relative to the sprite's top-left corner.

`yorig` — The y coordinate of the origin, relative to the sprite's top-left corner.

</details>

**Особенности применения**

- В зависимости от выбранной платформы вы можете сохранить и загрузить файлы. Дополнительная информация приведена в Файловой системе.
- При использовании этой функции вы должны использовать индекс спрайта изображения, который был создан и хранится в переменной с использованием других функций, таких как sprite_add или sprite_create_from_surface, или даже sprite_duplicate, а не ресурсного спрайта.
- Вы можете заменить спрайте из игровых активов, используя эту функцию, но это означает, что вы потеряете ID для спрайта, который вы заменяете, независимо от того, звоните вы game_restart или нет, и поэтому это не рекомендуется.
- Независимо от замены рисунка спрей, эта функция создаст новую страницу текстуры для изображения спрайта, и поэтому следует проявлять осторожность при его использовании, поскольку оно может отрицательно сказаться на эффективности за счет увеличения числа требуемых выключателей текстуры для трансляции.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-039eb71d170c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_replace.htm)

## sprite_save

`sprite_save(ind, subimg, fname)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для сохранения любой анимации спрайта изображения для диска, придавая ему конкретное имя файла. Спрайте изображение должно быть добавлено во время работы (вы не можете сохранить спрайт изображения, добавленные через IDE), и файл должен быть сохранен с расширением *.png.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта, чтобы сохранить. |
| `subimg` | `Real` | Обязательный | Анимационный рамок спрайта для сохранения. |
| `fname` | `String` | Обязательный | Имя файла для сохраненного изображения спрайта. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to save any sub-image of a sprite to disc, giving it the specified filename. The sprite must have been added at runtime (you cannot save sprites added through the IDE) and the file must be saved with a *.png extension.

`ind` — The index of the sprite to save.

`subimg` — The sub-image of the sprite to save.

`fname` — The filename for the saved sprite.

</details>

**Особенности применения**

- В зависимости от выбранной платформы вы можете сохранить и загрузить файлы. Дополнительная информация приведена в Файловой системе.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-fdabcfd36a0b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save.htm)

## sprite_save_strip

`sprite_save_strip(ind, filename)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет создавать полосатое изображение из всех анимационных рам в спрайте, сохраняя его на диске с указанным именем файла. Спрайтное изображение должно быть добавлено во время работы (вы не можете сохранить спрайт изображения, добавленные через IDE), и файл должен быть сохранен *.png расширение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения карты транспарентности. |
| `filename` | `String` | Обязательный | Имя файла сохранённой полоски спрайта. |

Подсказка имён компилятора — `sprite_save_strip(ind,fname)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a strip image from all the sub-images in a sprite, saving it to disc with the specified filename. The sprite must have been added at runtime (you cannot save sprites added through the IDE) and the file must be saved with a *.png extension.

`ind` — The index of the sprite to change the transparency map of.

`filename` — The filename for the saved sprite strip.

</details>

**Особенности применения**

- В зависимости от выбранной платформы вы можете сохранить и загрузить файлы. Дополнительная информация приведена в Файловой системе.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-06edc9614245) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save_strip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save_strip.htm)

## sprite_set_alpha_from_sprite

`sprite_set_alpha_from_sprite(ind, spr)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция использует значение/насыщение одного спрайтного изображения и умножает его на альфа изображения объекта. В идеале серое изображение, используемое для создания новой альфа-карты, должно быть серым, причем белые участки должны иметь эквивалентное альфа-значение 1 (ораке), темные зоны равны альфа 0 (транспарентно), а серые зоны должны быть альфа в пределах от 0 до 1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения карты транспарентности. |
| `spr` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для получения данных карты транспарентности. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function uses the value/saturation of one sprite and multiplies it with the alpha of the target sprite. Ideally the sprite being used to generate the new alpha map should be grey-scale, with the white areas having an equivalent alpha value of 1 (opaque), the black areas being equivalent to alpha 0 (transparent), and the grey areas being an alpha in between 0 and 1.

`ind` — The index of the sprite to change the transparency map of.

`spr` — The index of the sprite to take the transparency map data from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция полезна только для биткартографических изображений и не будет работать с векторными или SSPON (Spine) спрайтными изображениями.
- Ниже приводится изображение, иллюстрирующее, как эта функция работает:
- В этом расширенном примере мы показываем, как вы можете создать специальный эффект sprite изображения из двух спрайтных ресурсов изображения.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-664a01142251) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_alpha_from_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_alpha_from_sprite.htm)

## sprite_set_bbox

`sprite_set_bbox(ind, left, top, right, bottom)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установления предельных значений для спрайта. Позиции являются абсолютными значениями, где (0, 0) положение соответствует верхнему левому углу спрайтного изображения, независимо от смещения для рисунка спрайта, любой "пустый" пиксель, который может иметь изображение спрайта, или где он нарисован в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Указатель изображения спрайта, чтобы установить ограничивающую коробку. |
| `left` | `Real` | Обязательный | Левую сторону коробки, по которой проходит граница |
| `top` | `Real` | Обязательный | Верхняя часть коробки. |
| `right` | `Real` | Обязательный | Правая сторона коробки |
| `bottom` | `Real` | Обязательный | В нижней части коробки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the bounding box values for a sprite. The positions are absolute values, where the (0, 0) position corresponds to the top-left corner of the sprite, regardless of the offset for the sprite, any "empty" pixels the sprite may have, or where it is being drawn in the room.

`ind` — The index of the sprite to set the bounding box on.

`left` — The left side of the bounding box

`top` — The top of the bounding box.

`right` — The right side of the bounding box

`bottom` — The bottom of the bounding box.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция влияет на актив изображения спрайта, так что все другие примеры объекта с этим спринтным изображением будут иметь один и тот же очерченный ящик.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-8a1bd866baf9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox.htm)

## sprite_set_bbox_mode

`sprite_set_bbox_mode(ind, mode)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки ограниченного режима для спрайтного изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения режима. |
| `mode` | `Constant.BBoxMode` | Обязательный | Режим установки (константа). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the bounding box mode for a sprite.

`ind` — The index of the sprite to change the mode of.

`mode` — The mode to set (a constant).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция влияет на актив изображения спрайта, так что все другие примеры объекта с этим спрайтным изображением будут иметь один и тот же режим маркера.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-23441ca08787) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox_mode.htm)

## sprite_set_cache_size

`sprite_set_cache_size(ind, max)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется на HTML5 для определения количества смешанных копий данного спрайта для кэша до перезаписи старых (по умолчанию - это 4).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения размера кэша. |
| `max` | `Real` | Обязательный | Максимальное количество скрытых копий спрайта, которое может храниться. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used on HTML5 to set how many blended copies of the given sprite to cache before old ones are overwritten (default is 4). This is applied to all sub-images of the sprite.

`ind` — The index of the sprite to change the cache size of.

`max` — The maximum number of cached copies of the sprite that can be stored.

</details>

**Особенности применения**

- При смешивании изображений HTML5 не может делать это динамическо таким же образом, как можно выполнить выполнение.
- Это задаст спрайтный кэш всех анимационных рам от sprite0 до 2 копий.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-6ab4c788a904) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size.htm)

## sprite_set_cache_size_ext

`sprite_set_cache_size_ext(ind, index, max)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется на HTML5 для определения того, сколько смешанных копий данного спрайта может быть схвачено до перезаписи старых (по умолчанию 4).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения размера кэша. |
| `index` | `Real` | Обязательный | Анимационный календарь для изменения размера кэша. |
| `max` | `Real` | Обязательный | Максимальное количество скрытых копий спрайта, которое может храниться. |

Подсказка имён компилятора — `sprite_set_cache_size_ext(ind, image, max)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used on HTML5 to set how many blended copies of the given sprite can be cached before old ones are overwritten (default is 4). This is applied to the given sub-image of the sprite.

`ind` — The index of the sprite to change the cache size of.

`index` — The sub-image of ind to change the cache size of.

`max` — The maximum number of cached copies of the sprite that can be stored.

</details>

**Особенности применения**

- При смешивании изображений HTML5 не может делать это динамическо таким же образом, как можно выполнить выполнение.
- Это позволит установить кэш спрайта первого анимационного рама от sprite0 до 2 копий.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-ee9996af1ab5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size_ext.htm)

## sprite_set_nineslice

`sprite_set_nineslice(ind, nineslice)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция используется для приложения 9-ой строки struct к спрайте изображения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения |
| `nineslice` | `Struct.NineSlice` | Обязательный | Девять срезов struct для применения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to apply a Nine Slice struct to a sprite.

`ind` — The index of the sprite to modify

`nineslice` — The Nine Slice struct to apply

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция влияет на актив изображения спрайта, так что любые изменения, которые вы делаете с этой функцией, будут влиять на все экземпляры объекта, которые используют этот спрайт, и все будущие примеры объекта тоже.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-2b9617907b7e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_nineslice.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_nineslice.htm)

## sprite_set_offset

`sprite_set_offset(ind, xoff, yoff)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения происхождения х и y изображения спрайта, а также для определения относительных значений, основанных на положении (0, 0), которое является верхним левым углом изображения спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Asset.GMSprite` | Обязательный | Индекс изображения спрайта для изменения смещения. |
| `xoff` | `Real` | Обязательный | Положение x происхождения. |
| `yoff` | `Real` | Обязательный | Положение y в месте происхождения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the x and y origin of a sprite, and takes relative values based on the (0, 0) position being the upper left corner of the sprite.

`ind` — The index of the sprite to change the offset of.

`xoff` — The x position of the origin.

`yoff` — The y position of the origin.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция влияет на актив изображения спрайта, так что все другие примеры объекта с этим спринтным изображением будут иметь такое же смещение.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-078a6e5384cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_offset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_offset.htm)

## sprite_set_speed

`sprite_set_speed(index, speed, type)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения скорости и типа базовой анимации для актива спрайта. Обычно она установлена в Sprite Editor, но могут существовать моменты, когда вы должны установить её вручную для данного спрайта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMSprite` | Обязательный | Индекс спрайта изображения для получения типа анимации |
| `speed` | `Real` | Обязательный | Значение скорости для установки |
| `type` | `Constant.SpriteSpeed` | Обязательный | Тип используемой скорости |

Подсказка имён компилятора — `sprite_set_speed(ind,speed,type)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the base animation speed and type for the sprite asset. This is normally set in the Sprite Editor, but there may be moments when you are required to set this manually for a given sprite.

`index` — The index of the sprite to get the animation type of

</details>

**Особенности применения**

- Эта функция повлияет на актив спрайта, так что любые изменения, которые вы делаете с этой функцией, будут влиять на все экземпляры объекта, которые используют спрайт и все будущие примеры объекта тоже.
- Выбор типа скорости для расчета анимации очень важен, поскольку между двумя вариантами существует огромная разница.
- Вы можете выяснить, какое значение скорости, использованное для анимации спрайта, использовало функцию sprite_get_speed, и вы можете получить анимационный тип скорости с использованием sprite_get_speed_type.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-71fa3d307907) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_speed.htm)

## vector_sprite_cache_get_limit

`vector_sprite_cache_get_limit()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущий максимальный размер SWF и SVG векторных спрайтов.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current maximum size of the SWF and SVG vector sprite cache.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-f190c8fad054) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_limit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_limit.htm)

## vector_sprite_cache_get_max_used

`vector_sprite_cache_get_max_used()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает максимальное количество памяти, которое использовалось SWF и SVG векторного кэша. Это значение перезапускается, если размер кэша изменяется на vector_sprite_get_cache_limit().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the maximum amount of memory which has been used by the SWF and SVG vector sprite cache. This value is reset if the cache size is changed by vector_sprite_get_cache_limit().

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-45b8e77de941) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_max_used.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_max_used.htm)

## vector_sprite_cache_get_oldest_entry_age

`vector_sprite_cache_get_oldest_entry_age()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает, как давно старейшая запись в SWF и SVG векторного кэша была использована в последний раз. Это может быть полезно для определения того, установлен ли кэш под соответствующий размер.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns how long ago the oldest entry in the SWF and SVG vector sprite cache was last used. This can be useful for determining if the cache is set to an appropriate size.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-59d0828643d1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_oldest_entry_age.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_oldest_entry_age.htm)

## vector_sprite_cache_get_prune_age

`vector_sprite_cache_get_prune_age()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает количество фреймов, которые могут существовать в спрайте векторного изображения SWF и SVG, не будучи использованы до того, как они будут рассмотрены на предмет исключения.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the number of frames an entry in the SWF and SVG vector sprite cache can exist without being used before it is considered for deletion.

</details>

**Особенности применения**

- Кодовый пример получает текущий возраст чернослива для входа в вектор спрайте изображения и хранит его во временной переменной.

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-c91709d62946) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_age.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_age.htm)

## vector_sprite_cache_get_prune_fraction

`vector_sprite_cache_get_prune_fraction()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает часть векторного спрайта SWF и SVG, которую пытаются очистить от каждой рамы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the fraction of the SWF and SVG vector sprite cache that is attempted to be cleared each frame.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-6b9dd5953100) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_fraction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_fraction.htm)

## vector_sprite_cache_get_used

`vector_sprite_cache_get_used()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает текущее количество памяти, используемое SWF и SVG вектор спрайте изображения.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the current amount of memory used by the SWF and SVG vector sprite cache.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-fb6df08337c4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_used.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_used.htm)

## vector_sprite_cache_limit

`vector_sprite_cache_limit(limit)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения максимального размера кэша, используемого для ускорения рисунка векторных спрайтов формата SWF и SVG. Это может быть значение 0 или более. Значение 0 отключит кэш. Изменение этого значения изменит обратный показатель vector_sprite_get_cache_max_used().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `limit` | `Real` | Обязательный | Размер кэша в байтах. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the maximum size of the cache used to accelerate the drawing of SWF and SVG format vector sprites. This can be a value of 0 or greater. A value of 0 will disable the cache. Changing this value will reset the return value of vector_sprite_get_cache_max_used().

`limit` — The cache size in bytes.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-b8691a02e8f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_limit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_limit.htm)

## vector_sprite_cache_prune_age

`vector_sprite_cache_prune_age(frames)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция определяет, как долго записи в спрайте SWF и SVG должны быть не использованы до того, как они будут удалены с помощью логики автоматической обрезки. Это значение измеряется в кадрах и должно быть 0 или больше.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `frames` | `Real` | Обязательный | Количество кэш-кафе может быть неиспользовано до рассмотрения вопроса об исключении. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets how long entries in the SWF and SVG vector sprite cache must not have been used for before being deleted by the automatic pruning logic. This value is measured in frames and should be 0 or greater.

`frames` — The number of frames a cache entry can be unused for before being considered for deletion.

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-f7a847be30bb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_age.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_age.htm)

## vector_sprite_cache_prune_fraction

`vector_sprite_cache_prune_fraction(fraction)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет, какую часть векторного спрайта SFP и SVG попробуют очистить от каждого каша. Это может быть значение от 0,0 до 1,0 (значение 0,0 будет отключено автоматическим стиранием). Это лишь будет пытаться очистить записи кэша, которые старше числа кашей, указанного в пункте vector_sprite_cache_prune_age().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fraction` | `Real` | Обязательный | Доля кэша в очищении (значение от 0,0 до 1,0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets what fraction of the SWF and SVG vector sprite cache is attempted to be cleared each frame. This can be a value between 0.0 and 1.0 (a value of 0.0 will disabled automatic pruning). This will only attempt to clear cache entries that are older than the number of frames specified by vector_sprite_cache_prune_age().

`fraction` — The fraction of the cache size to clear (a value between 0.0 and 1.0).

</details>

[Карточка темы](../Темы/Asset_Management-Sprites.md#p-d2229fa2812a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_fraction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_fraction.htm)
