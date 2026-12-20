# Cameras And Display

[Алфавитный указатель](../Функции.md)

## camera_apply

`camera_apply(camera_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция немедленно приводит настройки данной камеры в соответствие с текущим видом камеры, который передается, и устанавливает ее как активную камеру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |

Подсказка имён компилятора — `camera_apply(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function immediately applies the given camera's settings to the current camera view being rendered and sets it as the active camera.

`camera_id` — The unique camera ID value returned when you created the camera.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы называете эту функцию в точке ничьего цикла, где камера по умолчанию (т.е. внутренняя камера GameMaker, когда камеры не активированы), является активной камерой, изменения будут перезаписаны следующей игровой рамой внутренними настройками для рисования комнаты.
- В то время как вы можете изменить настройки любой камеры с помощью конкретных функций camera_set_*, новые настройки не будут использоваться для отображения до следующей платформы игры, но с этой функцией вы можете сделать эти изменения немедленно.

[Карточка темы](../Темы/Cameras_And_Display.md#p-8b793299e5cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_apply.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_apply.htm)

## camera_copy_transforms

`camera_copy_transforms(dest_camera_id, src_camera_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет копировать трансформации с одной камеры на другую.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `dest_camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры, к которому будут скопированы эти значения. |
| `src_camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры, с которого будут скопированы эти значения. |

Подсказка имён компилятора — `camera_copy_transforms(dest_camera,src_camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will copy the transforms from one camera to another.

`dest_camera_id` — The unique camera ID value for the camera the values will be copied to.

`src_camera_id` — The unique camera ID value for the camera the values will be copied from.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция предназначена главным образом для внутреннего использования в GameMaker году, когда вы работаете с фильтрами и эффектами, хотя вы можете использовать ее как удобный способ копирования изменений одной камеры в другую.
- Функция не копирует начало, конец и обновление скриптов.
- В частности, он копирует матрицы обзора и проекции истоков, а также значения местоположения, размера, скорости, границы и угла.

[Карточка темы](../Темы/Cameras_And_Display.md#p-fdc14f33367c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_copy_transforms.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_copy_transforms.htm)

## camera_create

`camera_create()` → `Id.Camera`

**Статус** — Pure=`false`.

Эта функция создаст "пустый" камеру, т.е. камеру без определения параметров обзора или проекции. После создания камеры вы сможете использовать различные матричные функции для установления матриц обзора и проекции.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create an "empty" camera, i.e.: a camera with no view or projection settings defined. Once you have created the camera you can then use the different matrix functions to set the view and projection matrices.

</details>

**Особенности применения**

- Обратите внимание, что камеры - это как все динамичные ресурсы и будут занимать память, когда они будут созданы.

[Карточка темы](../Темы/Cameras_And_Display.md#p-0f4408f76984) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create.htm)

## camera_create_view

`camera_create_view(room_x, room_y, width, height, [angle], [object], [x_speed], [y_speed], [x_border], [y_border])` → `Id.Camera`

**Статус** — Pure=`false`.

Эта функция создаст новую камеру и затем установит свой вид в комнату, прежде чем вернуть уникальное идентификационное значение для идентификации камеры в будущих ссылках функции. Камера будет создана с использованием значений, которые вы установили в этой функции для местоположения, размера и других деталей, которые соотносятся с значениями, установленными в Room Editor. Заметьте, что эта функция может принимать переменное число аргументов и любые непредставленные аргументы будут использовать их по умолчанию значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `room_x` | `Real` | Обязательный | Положение x (в помещении) с левой стороны зоны, в которой виден фотоаппарат. |
| `room_y` | `Real` | Обязательный | Положение y (в пределах комнаты) верхней части зоны, которую запечатлел вид камеры. |
| `width` | `Real` | Обязательный | Ширина зоны, которую вид видит, запечатлела. |
| `height` | `Real` | Обязательный | Высота зоны, которую вид запечатлел. |
| `angle` | `Real` | Необязательный | Угол для установки видеокамерного обзора (от 0 до 360°, по умолчанию 0). |
| `object` | `Id.Instance,Asset.GMObject` | Необязательный | Идентификатор объекта (или идентификатор объекта) для просмотра камеры (по умолчанию -1, нет объекта). |
| `x_speed` | `Real` | Необязательный | Максимальная горизонтальная скорость, которую можно видеть, может меняться на (в случае "мгновенного" значения, следующего за по умолчанию, -1). |
| `y_speed` | `Real` | Необязательный | Максимальная вертикальная скорость, которую можно переместить на (в случае "мгновенного" при по умолчанию -1). |
| `x_border` | `Real` | Необязательный | Минимальное горизонтальное пространство между краем зоны обзора и образцом объекта, за которым оно должно следовать (до начала движения вида и если оно установлено по объекту, то по умолчанию 0). |
| `y_border` | `Real` | Необязательный | Минимальное вертикальное пространство между краем зоны обзора и образцом объекта, за которым оно должно следовать (до того как вид начнет двигаться и если он установлен по объекту, по умолчанию будет 0). |

Подсказка имён компилятора — `camera_create_view(room_x,room_y,width,height,[angle,object,x_speed,y_speed,x_border,y_border])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will create a new camera and then set its view into the room, before returning the unique ID value to identify the camera in future function calls. The camera will be created using the values that you set in this function for position, size and other details which correlate to the values you set in the Room Editor. Note that this function can take a variable number of arguments and any arguments not supplied will use their default values.

`room_x` — The x position (within the room) of the left side of the area the camera view captures.

`room_y` — The y position (within the room) of the top of the area the camera view captures.

`width` — The width of the area the view captures.

`height` — The height of the area the view captures.

`angle` — The angle to set the for the camera view(from 0° - 360°, default is 0).

`object` — The object ID (or instance ID) for the camera view to follow (default is -1, no object).

`x_speed` — The maximum horizontal speed the view can move at (set to -1 for "instant" following, default is -1).

`y_speed` — The maximum vertical speed the view can move at (set to -1 for "instant" following, default is -1).

`x_border` — The minimum horizontal space between the edge of the view area and the instance it is set to follow (before the view begins moving and if it is set to follow an instance, default is 0).

`y_border` — The minimum vertical space between the edge of the view area and the instance it is set to follow (before the view begins moving and if it is set to follow an instance, default is 0).

</details>

**Особенности применения**

- Обратите внимание, что камеры - это как все динамичные ресурсы и будут занимать память, когда они будут созданы.

[Карточка темы](../Темы/Cameras_And_Display.md#p-2d9849f565c0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create_view.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create_view.htm)

## camera_destroy

`camera_destroy(camera_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция разрушает указанную камеру.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |

Подсказка имён компилятора — `camera_destroy(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function destroys the given camera.

`camera_id` — The unique camera ID value returned when you created the camera.

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-54df9ed1d386) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_destroy.htm)

## camera_get_active

`camera_get_active()` → `Id.Camera`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения уникального идентификационного значения камеры, используемого в настоящее время.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique camera ID value of the currently active camera.

</details>

**Особенности применения**

- Активная камера только первая автоматически включена во время первого события Draw, и значение, возвращенное этой функцией, не обязательно является действительным вне Draw события.
- Активная камера представляет собой камеру, используемую в GameMaker для рисования.

[Карточка темы](../Темы/Cameras_And_Display.md#p-b87d6b5f2667) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_active.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_active.htm)

## camera_get_begin_script

`camera_get_begin_script(camera_id)` → `Function`

**Статус** — Pure=`true`.

Функция служит для извлечения идентификатора функции сценария, выделенного как стартовый скрипт для данной камеры. Если функция скрипта не установлена, то функция возвращает неверный идентификатор (-1).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_begin_script(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the ID of the script function assigned as the begin script for the given camera. If no script function is assigned then the function will return an invalid handle (-1).

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-bd67b335348d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_begin_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_begin_script.htm)

## camera_get_default

`camera_get_default()` → `Id.Camera`

**Статус** — Pure=`true`.

Функция служит для извлечения уникального идентификационного значения камеры по умолчанию (камера, которую использует GameMaker, когда в комнате игры нет просмотра камер или портов).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique camera ID value of the default camera (the camera that GameMaker uses when no camera views or ports are active in a game room).

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-cfb6926de3b6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_default.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_default.htm)

## camera_get_end_script

`camera_get_end_script(camera_id)` → `Function`

**Статус** — Pure=`true`.

Функция служит для извлечения идентификатора функции сценария, назначенной в качестве конечной функции данной камеры. Если функция сценария не установлена, то функция возвращается -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_end_script(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the ID of the script function assigned as the end function for the given camera. If no script function is assigned then the function will return -1.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-7344faa73fd2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_end_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_end_script.htm)

## camera_get_proj_mat

`camera_get_proj_mat(camera_id)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает матрицу проекции данной камеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_proj_mat(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the projection matrix of the given camera.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-488b7b1b105c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_proj_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_proj_mat.htm)

## camera_get_update_script

`camera_get_update_script(camera_id)` → `Function`

**Статус** — Pure=`true`.

Функция служит для извлечения идентификатора функции сценария, выделенного в качестве обновленного сценария для данной камеры. Если не будет присвоен сценарий, функция вернется -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_update_script(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the ID of the script function assigned as the update script for the given camera. If no script is assigned then the function will return -1.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-7fa1bfa06dc9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_update_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_update_script.htm)

## camera_get_view_angle

`camera_get_view_angle(camera_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения угла данной камеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_angle(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the angle of the given camera.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Эта функция распространяется только на камеры, созданные с использованием camera_create_view или добавленных в Room Editor.

[Карточка темы](../Темы/Cameras_And_Display.md#p-985640ac55a4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_angle.htm)

## camera_get_view_border_x

`camera_get_view_border_x(camera_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения пограничного значения для объекта/объекта после данной камеры вдоль оси x (горизонтальная граница).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_border_x(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the border value for object/instance following of the given camera along the x axis (horizontal border). The return value will be in pixels.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-4dc6b0e0e718) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_x.htm)

## camera_get_view_border_y

`camera_get_view_border_y(camera_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения пограничного значения для объекта/объекта после данной камеры вдоль оси y (вертикальная граница).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_border_y(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the border value for object/instance following of the given camera along the y axis (vertical border). The return value will be in pixels.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-24e32b614879) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_y.htm)

## camera_get_view_height

`camera_get_view_height(camera_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для извлечения высоты (в пикселях) данной камеры. Обратите внимание, что эта функция применима только для камер, созданных с использованием camera_create_view() или для камер, добавленных в Room Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_height(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the height (in pixels) of the given camera view. Note that this function is only valid for cameras created using camera_create_view() or for those added in the Room Editor.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Эта функция распространяется только на камеры, созданные с использованием camera_create_view или добавленных в Room Editor.

[Карточка темы](../Темы/Cameras_And_Display.md#p-274936dec581) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_height.htm)

## camera_get_view_mat

`camera_get_view_mat(camera_id)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает матрицу просмотра данной камеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_mat(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the view matrix of the given camera.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Функция возвращает матрицу, которую затем можно использовать в других матричных функциях или для установки матрицы просмотра другой камеры (используя camera_set_view_mat).

[Карточка темы](../Темы/Cameras_And_Display.md#p-1c45621aa504) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_mat.htm)

## camera_get_view_speed_x

`camera_get_view_speed_x(camera_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения скорости движения данной камеры по оси x (горизонтальное движение). Возвращение будет в пикселях на рамку игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_speed_x(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the movement speed of the given camera along the x axis (horizontal movement). The return value will be in pixels per game frame.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-21f62f676d56) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_x.htm)

## camera_get_view_speed_y

`camera_get_view_speed_y(camera_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для получения скорости движения данной камеры по оси y (вертикальное движение). Отправное значение будет составлять пиксели на рамку игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_speed_y(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the movement speed of the given camera along the y axis (vertical movement). The return value will be in pixels per game frame.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-7e0f373db87c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_y.htm)

## camera_get_view_target

`camera_get_view_target(camera_id)` → `Id.Instance`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения следующей цели данной камеры, которая может быть установлена в свойствах комнаты или с camera_set_view_target().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_target(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the follow target of the given camera, which can be set in the room properties or with camera_set_view_target().

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-2c4527bbd604) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_target.htm)

## camera_get_view_width

`camera_get_view_width(camera_id)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения ширины (в пикселях) данной камеры. Обратите внимание, что эта функция применима только для камер, созданных с использованием camera_create_view() или для камер, добавленных в Room Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_width(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the width (in pixels) of the given camera view. Note that this function is only valid for cameras created using camera_create_view() or for those added in the Room Editor.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Эта функция распространяется только на камеры, созданные с использованием camera_create_view или добавленных в Room Editor.

[Карточка темы](../Темы/Cameras_And_Display.md#p-42c3b1e11f18) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_width.htm)

## camera_get_view_x

`camera_get_view_x(camera_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для извлечения x положения обзора для данной камеры. Заметьте, что эта функция действительны только для камер, созданных с использованием camera_create_view() или для камер, добавленных в Room Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_x(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the x position of the view for a given camera. Note that this function is only valid for cameras created using camera_create_view() or for those added in the Room Editor.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Эта функция распространяется только на камеры, созданные с использованием camera_create_view или добавленных в Room Editor.

[Карточка темы](../Темы/Cameras_And_Display.md#p-dacfe13d1993) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_x.htm)

## camera_get_view_y

`camera_get_view_y(camera_id)` → `Real`

**Статус** — Pure=`true`.

Функция служит для извлечения y положения вида для данной камеры. Заметьте, что эта функция действительна только для камер, созданных с использованием camera_create_view() или добавленных в Room Editor.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_get_view_y(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the y position of the view for a given camera. Note that this function is only valid for cameras created using camera_create_view() or for those added in the Room Editor.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Эта функция распространяется только на камеры, созданные с использованием camera_create_view или добавленных в Room Editor.

[Карточка темы](../Темы/Cameras_And_Display.md#p-10e7afef5787) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_y.htm)

## camera_set_begin_script

`camera_set_begin_script(camera_id, script)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки функции сценария, которая будет названа в начале каждой игровой рамки, которую камера отведена для видимого и активного портала просмотра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `script` | `Function,Real` | Обязательный | Функция сценария для запуска каждой игровой рамки |

Подсказка имён компилятора — `camera_set_begin_script(camera,script)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a script function that will be called at the beginning of every game frame that the camera is assigned to a visible and active viewport.

`camera_id` — The unique camera ID value returned when you created the camera.

`script` — The script function to run each game frame

</details>

**Особенности применения**

- Вы даете уникальное идентификационное значение камеры (в ответ на различные функции camera_create) и функцию, которая будет названа.

[Карточка темы](../Темы/Cameras_And_Display.md#p-f88c42264a87) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_begin_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_begin_script.htm)

## camera_set_default

`camera_set_default(camera_id)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установки камеры по умолчанию для использования заказной камеры, которую вы ранее создали с помощью одной из функций camera_create(). Когда вы создаете комнату без активных обзорных порталов или видеокамер, GameMaker все еще использует камеру для показа действия в игре. Эта камера называется камера по умолчанию и может быть установлена и манипулирована (и даже уничтожена), как и любая другая камера.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `camera_set_default(camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the default camera to use a custom camera that you have previously created using one of the camera_create() functions. When you create a room with no active viewports or view cameras, GameMaker still uses a camera to show the action in the game. This camera is called the default camera and can be set and manipulated (and even destroyed) just like any other camera.

`camera_id` — The unique camera ID value returned when you created the camera

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-dcf2e008a2f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_default.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_default.htm)

## camera_set_end_script

`camera_set_end_script(camera_id, script)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки функции сценария, которая будет названа в конце каждой игровой рамки, которую камера отведена к видеому и активному порталу просмотра, после того как все для этой камеры просмотра будет переведено.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `script` | `Function,Real` | Обязательный | Сценарий для каждого рамки игры |

Подсказка имён компилятора — `camera_set_end_script(camera,script)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a script function that will be called at the end of every game frame that the camera is assigned to a visible and active viewport, after everything for that view camera has been rendered.

`camera_id` — The unique camera ID value returned when you created the camera.

`script` — The script to run each game frame

</details>

**Особенности применения**

- Вы даете уникальное идентификационное значение камеры (в ответ на различные функции camera_create) и функцию, которая будет названа.

[Карточка темы](../Темы/Cameras_And_Display.md#p-69394aaacc92) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_end_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_end_script.htm)

## camera_set_proj_mat

`camera_set_proj_mat(camera_id, matrix)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет устанавливать матрицу проекции для данной камеры. Вы можете узнать больше о создании матриц проекции из матриц секции, в частности matrix_build_projection_perspective() и matrix_build_projection_ortho().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `matrix` | `Array` | Обязательный | Уникальный матрица ID вернулся, когда вы создали матрицу. |

Подсказка имён компилятора — `camera_set_proj_mat(camera,matrix)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the projection matrix for a given camera. You can find out more about creating projection matrices from the section Matrix Functions, specifically matrix_build_projection_perspective() and matrix_build_projection_ortho().

`camera_id` — The unique camera ID value returned when you created the camera.

`matrix` — The unique matrix ID returned when you created the matrix.

</details>

**Особенности применения**

- При использовании этой функции нужно помнить о некоторых вещах:

[Карточка темы](../Темы/Cameras_And_Display.md#p-39e9ff3c6d3b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_proj_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_proj_mat.htm)

## camera_set_update_script

`camera_set_update_script(camera_id, script)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для установки функции сценария, которая будет называться каждой игровой рамой, которую камера посвящает видимому и активному порталу просмотра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `script` | `Function,Real` | Обязательный | Функция сценария для запуска каждой игровой рамки |

Подсказка имён компилятора — `camera_set_update_script(camera,script)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a script function that will be called every game frame that the camera is assigned to a visible and active viewport.

`camera_id` — The unique camera ID value returned when you created the camera.

`script` — The script function to run each game frame

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Применить функцию обновления данных по заказу к фотоаппарату переключает его поведение по умолчанию. Например, если вы установите камеру для наблюдения за объектом (например, obj_player), когда вызовете camera_create_view, или установите ее таким образом в Свойствах комнаты, она прекратит следовать за этим объектом, как только будет установлен специальный сценарий обновления.
- Вы даете уникальное идентификационное значение камеры (в ответ на различные функции camera_create) и функцию, которая будет названа.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c58d330d600b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_update_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_update_script.htm)

## camera_set_view_angle

`camera_set_view_angle(camera_id, angle)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для обновления угла камеры обзора в помещении. По умолчанию значение 0 градусов с положительными значениями, вращающимися против часовой стрелки камеры, т.е. установка значения до 90 повернет камеру на 90 градусов влево.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |
| `angle` | `Real` | Обязательный | Новый угол для установки видеокамеры |

Подсказка имён компилятора — `camera_set_view_angle(camera,angle)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to update the angle of the view camera within the room. The default value is 0 degrees with positive values rotating the camera counter-clockwise, i.e.: setting the value to 90 will rotate the camera 90 degrees to the left.

`camera_id` — The unique camera ID value returned when you created the camera

`angle` — The new angle to set the camera view to

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-d6080790abc0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_angle.htm)

## camera_set_view_border

`camera_set_view_border(camera_id, x_border, y_border)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы установить размер камеры в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `x_border` | `Real` | Обязательный | Граница (в пикселях) камеры обзора вдоль горизонтальной оси |
| `y_border` | `Real` | Обязательный | Граница (в пикселях) для камеры обзора по вертикальной оси |

Подсказка имён компилятора — `camera_set_view_border(camera,x_border,y_border)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to set the border size of the camera within the room.

`camera_id` — The unique camera ID value returned when you created the camera.

`x_border` — The border (in pixels) for the view camera along the horizontal axis

`y_border` — The border (in pixels) for the view camera along the vertical axis

</details>

**Особенности применения**

- Эти значения будут использоваться только в том случае, если видеокамере будет присвоена объектная мишень (либо в Room Editor - см. камеры и виупорты, либо с использованием функции camera_set_view_target) и связаны с тем, насколько далеко от границы вида объект должен находиться до того, как вид обновит свою позицию.
- Точная точка, которая проверяется по этой буферной зоне, является точкой в положении x и y для этого объекта, и она не использует свою маску.
- Вы даете уникальное идентификационное значение камеры (в соответствии с различными функциями camera_create) и затем даете размер границы x и размер границы y (горизонтальный и вертикальный).

[Карточка темы](../Темы/Cameras_And_Display.md#p-10a2011eb93e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_border.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_border.htm)

## camera_set_view_mat

`camera_set_view_mat(camera_id, matrix)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает матрицу обзора для данной камеры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `matrix` | `Array` | Обязательный | Уникальный матрица ID вернулся, когда вы создали матрицу. |

Подсказка имён компилятора — `camera_set_view_mat(camera,matrix)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the view matrix for a given camera.

`camera_id` — The unique camera ID value returned when you created the camera.

`matrix` — The unique matrix ID returned when you created the matrix.

</details>

**Особенности применения**

- Обратите внимание, что если ваша камера автоматически отслеживает объект - т.е. она была создана с использованием camera_create_view с индексом объекта/индексом объекта, который не является -1, или вы устанавливаете камеру, определенную в Room Editor, или вы устанавливаете камеру по умолчанию, то эта матрица перезаписывает следующую игровую рамку.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c3f368d66ac5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_mat.htm)

## camera_set_view_pos

`camera_set_view_pos(camera_id, x, y)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для обновления положения камеры в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `x` | `Real` | Обязательный | Положение x для размещения обзора в (в комнате) |
| `y` | `Real` | Обязательный | Положение у для размещения вида в (в комнате) |

Подсказка имён компилятора — `camera_set_view_pos(camera,x,y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to update the position of the camera view within the room.

`camera_id` — The unique camera ID value returned when you created the camera.

`x` — The x position to place the view at (in the room)

`y` — The y position to place the view at (in the room)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-fb73af1e5998) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_pos.htm)

## camera_set_view_size

`camera_set_view_size(camera_id, width, height)` → `Undefined`

**Статус** — Pure=`false`.

Эту функцию можно использовать для обновления размера камеры обзора в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `width` | `Real` | Обязательный | Ширина обзора камеры в пикселях |
| `height` | `Real` | Обязательный | Высота обзора камеры в пикселях |

Подсказка имён компилятора — `camera_set_view_size(camera,width,height)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to update the size of the view camera within the room.

`camera_id` — The unique camera ID value returned when you created the camera.

`width` — The width of the camera view in pixels

`height` — The height of the camera view in pixels

</details>

**Особенности применения**

- Вы даете уникальное идентификационное значение камеры (в ответ на различные функции camera_create) и затем предоставляете ширину и высоту (в пикселях) для установки камеры.

[Карточка темы](../Темы/Cameras_And_Display.md#p-ab3704ea0819) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_size.htm)

## camera_set_view_speed

`camera_set_view_speed(camera_id, xspeed, yspeed)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию для обновления скорости камеры обзора внутри комнаты. Скорость рассчитывается как пиксели на шаг и может быть установлена на -1, чтобы заставить камеру двигаться мгновенно, но если камера не предназначена для любого случая объекта, то значения, установленные здесь, не будут иметь видимого эффекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру. |
| `xspeed` | `Real` | Обязательный | Скорость (число пикселей на рамку игры), которую вид должен перемещаться по горизонтальной оси (x) |
| `yspeed` | `Real` | Обязательный | Скорость (число пикселей на рамку игры), которую вид должен перемещаться по вертикальной оси (y) |

Подсказка имён компилятора — `camera_set_view_speed(camera,x_speed,y_speed)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to update the speed of the view camera within the room. The speed is calculated as pixels per step and can be set to -1 to make the camera move instantly, but if the camera is not set to follow any instance then the values set here will have no visible effect.

`camera_id` — The unique camera ID value returned when you created the camera.

`xspeed` — The speed (number of pixels per game frame) that the view should move on the horizontal (x) axis

`yspeed` — The speed (number of pixels per game frame) that the view should move on the vertical (y) axis

</details>

**Особенности применения**

- Вы даете уникальное идентификационное значение камеры (в ответ на различные функции camera_create) и затем предоставляете скорость x и y (горизонтальная и вертикальная), которую она должна двигаться, когда она установлена для данного объекта.

[Карточка темы](../Темы/Cameras_And_Display.md#p-bb1312a21698) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_speed.htm)

## camera_set_view_target

`camera_set_view_target(camera_id, id)` → `Undefined`

**Статус** — Pure=`false`.

Вы можете использовать эту функцию, чтобы установить последующую цель камеры обзора в комнате. Заметьте, что если вы установите идентификатор объекта и в комнате будет несколько образцов объекта, то в GameMaker году не будет возможности узнать, какой объект вы хотите следовать, и поэтому это может быть любой из них.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |
| `id` | `Id.Instance,Asset.GMObject` | Обязательный | Пример объекта или объект, имеющий цель камеры для следующего: |

Подсказка имён компилятора — `camera_set_view_target(camera,object)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

You can use this function to set the follow target of the view camera within the room. Note that if you set an object ID and there is more than one instance of that object in the room, there is no way for GameMaker to know which instance you wish to follow and so it could be any of them.

`camera_id` — The unique camera ID value returned when you created the camera

`id` — Instance or object to have the camera target for following

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы предлагаете объект и в комнате имеется несколько образцов объекта, то GameMaker не может знать, какой объект вы хотите следовать, и поэтому это может быть любой из них.
- Вы даете уникальное идентификационное значение камеры (в соответствии с различными функциями camera_create) и затем предоставляете объекту случай или объект Assessment, который вы хотите установить видеокамеру для просмотра.

[Карточка темы](../Темы/Cameras_And_Display.md#p-d95b034706cc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_target.htm)

## display_get_dpi_x

`display_get_dpi_x()` → `Real`

**Статус** — Pure=`true`.

Эта функция получает ДОИ устройства дисплея вдоль оси x (это значение также зависит от ориентации устройства).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the DPI of the device display along the x axis (this value is also dependent on the orientation of the device).

</details>

**Особенности применения**

- Примечание Мак и iOS не возвращают конкретные параметры ДОИ, но, похоже, возвращают те же значения, что и OS, которые неверны (но должны будут) так как Apple не дает правильные значения.
- Точка на дюйм (DPI) представляет собой показатель плотности пространственного печатания или видеоконцентрации, в частности числа отдельных точек, которые могут быть установлены в линии в пределах 1 дюйма (2,54 см).
- Это позволит установить переменную dpx на значение ДОИ оси x.

[Карточка темы](../Темы/Cameras_And_Display.md#p-0ded25cf582c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_x.htm)

## display_get_dpi_y

`display_get_dpi_y()` → `Real`

**Статус** — Pure=`true`.

Эта функция получает ДОИ устройства дисплея по оси y (это значение также зависит от ориентации устройства).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the DPI of the device display along the y axis (this value is also dependent on the orientation of the device).

</details>

**Особенности применения**

- Примечание Мак и iOS не возвращают конкретные параметры ДОИ, но, похоже, возвращают те же значения, что и OS, которые неверны (но должны будут) так как Apple не дает правильные значения.
- Точка на дюйм (DPI) представляет собой показатель плотности пространственного печатания или видеоконцентрации, в частности числа отдельных точек, которые могут быть установлены в линии в пределах 1 дюйма (2,54 см).
- Это позволит установить переменную dipy к значению ДОИ оси y.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c0b038cdfa3e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_y.htm)

## display_get_frequency

`display_get_frequency()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает частоту (или скорость обновления) дисплея, на котором играет игра. Она возвращает реальное значение как рам-в-секунду, так что, например, если ваш монитор равен 60hz вы получите 60, если он работает на 144hz, то вы получите 144 и так далее.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the frequency (or refresh rate) of the display that the game is being played on. It will return a real value as frames-per-second, so for example if your monitor is 60hz you will get 60, if it's running at 144hz then you will get 144, and so on.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не поддерживается на HTML5.

[Карточка темы](../Темы/Cameras_And_Display.md#p-845521125714) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_frequency.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_frequency.htm)

## display_get_gui_height

`display_get_gui_height()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить высоту (в пикселях) GUI, используемую в Draw GUI события.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the height (in pixels) of the GUI as used in the Draw GUI Event.

</details>

**Особенности применения**

- Когда ваш application_surface больше размера дисплея (примерно), и вы называете эту функцию до завершения инициализации текущего зала, например в глобальном сценарии, коде создания комнаты или объекте Create события, то возвращаемое значение может быть неверным. Для точных результатов в таких случаях назовите это в Draw случае.

[Карточка темы](../Темы/Cameras_And_Display.md#p-a0e1c94b346a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_height.htm)

## display_get_gui_width

`display_get_gui_width()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить ширину (в пикселях) GUI, используемую в Draw GUI событии.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the width (in pixels) of the GUI as used in the Draw GUI Event.

</details>

**Особенности применения**

- Когда ваш application_surface больше размера дисплея (примерно), и вы называете эту функцию до завершения инициализации текущего зала, например в глобальном сценарии, коде создания комнаты или объекте Create события, то возвращаемое значение может быть неверным. Для точных результатов в таких случаях назовите это в Draw случае.

[Карточка темы](../Темы/Cameras_And_Display.md#p-25d24545f315) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_width.htm)

## display_get_height

`display_get_height()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает высоту дисплея (в пикселях). Обратите внимание, что на цели HTML5 это значение представляет собой высоту окна браузера, а не физический размер дисплея.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the height of the display (in pixels). Note that on the HTML5 target, this value is the height of the browser window, rather than the physical display size.

</details>

**Особенности применения**

- Это задаст переменную "михайм" на высоту дисплея.

[Карточка темы](../Темы/Cameras_And_Display.md#p-1256f8291d34) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_height.htm)

## display_get_orientation

`display_get_orientation()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает одну из двух констант GameMaker должна сказать вам, удерживается ли устройство игры в пейзаже или портретном режиме. Заметьте, что эта функция может неправильно обнаружить ориентацию устройства, когда она используется в целевом модуле HTML5.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return one of two constants GameMaker has to tell you whether the device running the game is being held in landscape or portrait mode. Note that this function may not correctly detect the orientation of the device when used in the HTML5 target module.

</details>

**Особенности применения**

- Такая функция могла бы вернуть true для портрета и false для ландшафта.

[Карточка темы](../Темы/Cameras_And_Display.md#p-86b77a2dae92) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_orientation.htm)

## display_get_sleep_margin

`display_get_sleep_margin()` → `Real`

**Статус** — Pure=`true`.

Функция служит для получения текущего значения сна, используемого для воспроизведения времени игры, и возвратит миллисекундное значение. Более подробную информацию о времени отображения см. в пункте display_set_timing_method().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to get the current sleep margin value used for the render timing of your game, and will return a millisecond value. For more information on display timing, please see display_set_timing_method().

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-9879f8ef1570) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_sleep_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_sleep_margin.htm)

## display_get_timing_method

`display_get_timing_method()` → `Constant.TimingMethod`

**Статус** — Pure=`true`.

Функция служит для извлечения метода времени, используемого для создания игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the timing method to be used for rendering your game.

</details>

**Особенности применения**

- Данный метод может быть одним из перечисленных ниже постоянных значений:
- Более подробную информацию о различных методах определения сроков см. в документе display_set_timing_method.

[Карточка темы](../Темы/Cameras_And_Display.md#p-edfe74d672dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_timing_method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_timing_method.htm)

## display_get_width

`display_get_width()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает ширину дисплея (в пикселях). Обратите внимание, что на цели HTML5 это значение представляет собой ширину окна браузера, а не физический размер дисплея.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the width of the display (in pixels). Note that on the HTML5 target, this value is the width of the browser window, rather than the physical display size.

</details>

**Особенности применения**

- Это задаст переменную "мьвидт" ширине дисплея.

[Карточка темы](../Темы/Cameras_And_Display.md#p-44a8c55b5154) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_width.htm)

## display_mouse_get_x

`display_mouse_get_x()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает мышь x положение внутри экрана. Следует отметить, что эта функция работает правильно только тогда, когда она используется на цели Windows. Она может быть использована также для HTML5, но только для возврата значения относительно (0, 0) самого холста и не будет возвращать никакого значения, пока мышь находится вне холста. Для других устройств она возвращает 0, и вместо этого вы должны использовать функции device_mouse_raw_x() и device_mouse_raw_y().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the mouse x position within the screen. It should be noted that this function only works properly when used on the Windows target. It can be used for HTML5 too, but will only return a value relative to the (0, 0) of the canvas itself, and will not return any value while the mouse is outside of the canvas. For other devices it will return 0, and you should use the device_mouse_raw_x()and device_mouse_raw_y() functions instead.

</details>

**Особенности применения**

- Он может быть использован и для HTML5, но будет возвращать значение только относительно 0,0 самого холста и не будет возвращать никакого значения, пока мышь находится вне холста.
- Для других устройств он возвращает 0, и вместо этого вы должны использовать функции device_mouse_raw_x() и device_mouse_raw_y().
- Это установило бы my_x координаты х мыши относительно дисплея.

[Карточка темы](../Темы/Cameras_And_Display.md#p-33cb8b356f79) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_x.htm)

## display_mouse_get_y

`display_mouse_get_y()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение мыши y внутри экрана. Следует отметить, что эта функция работает правильно только при использовании на Windows мишени. Она также может быть использована для HTML5, но будет возвращена только значение относительно (0, 0) самого холста и не будет возвращать никакого значения, пока мышь находится вне холста. Для других устройств она возвратит 0, и вместо этого вы должны использовать функции device_mouse_raw_x() и device_mouse_raw_y().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the mouse y position within the screen. It should be noted that this function only works properly when used on the Windows target. It can be used for HTML5 too, but will only return a value relative to the (0, 0) of the canvas itself, and will not return any value while the mouse is outside of the canvas. For other devices it will return 0, and you should use the device_mouse_raw_x() and device_mouse_raw_y() functions instead.

</details>

**Особенности применения**

- Он может быть использован и для HTML5, но будет возвращать значение только относительно 0,0 самого холста и не будет возвращать никакого значения, пока мышь находится вне холста.
- Это установило бы my_y координаты y мыши относительно дисплея.

[Карточка темы](../Темы/Cameras_And_Display.md#p-8747dabd3860) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_y.htm)

## display_mouse_set

`display_mouse_set(x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить или установить положение мыши в игровом дисплее.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты в дисплее. |
| `y` | `Real` | Обязательный | Координаты y в дисплее. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change or set the position of the mouse within the game display.

`x` — The x coordinate in the display.

`y` — The y coordinate in the display.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция используется на рабочих платформах Windows, Ubuntu и macos.
- Эта функция не работает на Убунту, если Вэйланд включен.
- TIP Вы можете запереть мышь в окне, позвонив window_mouse_set_locked, что устраняет необходимость вручную установить положение мыши.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c56264023015) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_set.htm)

## display_reset

`display_reset(aa, vsync)` → `Real`

**Статус** — Pure=`false`.

Эта функция перенастраивает настройки дисплея на те, которые были установлены при начале игры, и также позволяет изменить текущий уровень использования полного экрана противолевых параметров и использовать вертикальную синхронизацию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `aa` | `Real` | Обязательный | Уровень фильтрации против аналогов (0, 2, 4 или 8). |
| `vsync` | `Bool` | Обязательный | Вертикальная синхронизация (на самом деле) или выключена (нарушение). |

Подсказка имён компилятора — `display_reset(aa_level, vsync)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function resets the display settings to those that were set when the game was started and also allows you to change the current level of fullscreen anti-aliasing being used and whether to use vertical synchronisation.

`aa` — The level of anti-aliasing filtering (0, 2, 4 or 8).

`vsync` — Toggle vertical synchronisation to on (true) or off (false).

</details>

**Особенности применения**

- Имеющиеся уровни противопоказания: 0, 2, 4 и 8, значение запуска по умолчанию устанавливается на 0, а по умолчанию v-синк - на false (выключено).
- Поскольку не все целевые устройства одинаковы, некоторые могут не поддерживать 8x или 4x противо-аляционную, например, и поэтому существует только переменная для чтения, доступная для получения различных уровней AA, которые устройство, осуществляющее игру, может отображать:
- Эта переменная сохраняет целое значение, основанное на настройке бит для различных уровней.

[Карточка темы](../Темы/Cameras_And_Display.md#p-e45638bf56f1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_reset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_reset.htm)

## display_set_gui_maximise

`display_set_gui_maximise([xscale], [yscale], [xoffset], [yoffset])` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция определяет разрешение слоя GUI по размеру окна с факультативными параметрами масштабирования и смещения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xscale` | `Real` | Необязательный | Коэффициент горизонтального масштабирования (использование -1 для перезагрузки в по умолчанию). |
| `yscale` | `Real` | Необязательный | Коэффициент вертикального масштабирования (использование -1 для перестановки в по умолчанию). |
| `xoffset` | `Real` | Необязательный | Положение о компенсации расходов на рисование. |
| `yoffset` | `Real` | Необязательный | У-у-смещение рисования. |

Подсказка имён компилятора — `display_set_gui_maximise(xscale,yscale,xoffset,yoffset,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the GUI layer's resolution to the size of the window, with optional scaling and offset parameters.

`xscale` — The horizontal scaling factor (use -1 to reset to default).

`yscale` — The vertical scaling factor (use -1 to reset to default).

`xoffset` — The x offset position for drawing.

`yoffset` — The y offset position for drawing.

</details>

**Особенности применения**

- По умолчанию, слой ГУИ составляет 1:1 с разрешением на заявочную поверхность и также нарисован в положении (0,0) поверхности.
- Простое вызовение функции без каких-либо аргументов установит слоё ГУИ, которое будет нарисовано в положении (0,0) экрана или игрового окна, причем ширина и высота будут увеличены для привязки к поверхности окна:
- Однако, вы можете установить коэффициент масштабирования для слоя GUI, и ширина и высота будут деляться на это количество.

[Карточка темы](../Темы/Cameras_And_Display.md#p-33293ac52966) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_maximise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_maximise.htm)

## display_set_gui_size

`display_set_gui_size(width, height)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет влиять только на вещи, набранные в Draw GUI события, и может быть использована для установления конкретной ширины и высоты для всех компонентов GUI в этом случае, и независимо от размера дисплея или окна, используемого для отображения GUI, она будет увеличена до правильного уровня.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `width` | `Real` | Обязательный | Ширина ГУИ |
| `height` | `Real` | Обязательный | Высота ГУИ |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will only affect things drawn in the Draw GUI Event and can be used to set a specific width and height for all GUI components in that event, and no matter what size of display or window is used to display the GUI, it will be scaled to fit correctly.

`width` — The width of the GUI

`height` — The height of the GUI

</details>

**Особенности применения**

- Вы можете перенастроить размер GUI в любое время в конфигурацию по умолчанию, назвав эту функцию как -1 как ширину и высоту, что переназначит их на 1:1 с окном игры.
- Эта функция отменит шкалу GUI и зачет будет установлен на display_set_gui_maximise.

[Карточка темы](../Темы/Cameras_And_Display.md#p-8db41c901251) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_size.htm)

## display_set_sleep_margin

`display_set_sleep_margin(milliseconds)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения значения сна, используемого для очерчивания времени игры, и требует миллисекундного значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `milliseconds` | `Real` | Обязательный | Количество миллисекунд для запястья |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the sleep margin value used for the render timing of your game, and requires a millisecond value.

`milliseconds` — The number of milliseconds for the sleep margin

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ В дополнение к спячей маргине, вы можете еще больше контролировать свои показатели и потребление энергии на Windows, корректируя разрешение нитей в режиме работы.
- Обратите внимание, что даже если метод времени установлен для использования всхожего времени, зазор сна будет иметь некоторое влияние на трансформацию игры, и поэтому вы должны быть осторожны при установлении этого значения.

[Карточка темы](../Темы/Cameras_And_Display.md#p-b3585dc27586) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_sleep_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_sleep_margin.htm)

## display_set_timing_method

`display_set_timing_method(method)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения метода времени, используемого для создания игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `method` | `Constant.TimingMethod` | Обязательный | Метод определения сроков |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the timing method to be used for rendering your game.

`method` — The timing method to use

</details>

**Особенности применения**

- Этот метод может быть одним из следующих постоянных значений:
- По умолчанию на всех платформах, кроме PS4, Ubuntu и HTML5, GameMaker будет использоваться метод vsync control, в то время как на неподдерживаемых платформах можно использовать только время сна.
- При установлении режима для сна будет предпринята попытка обеспечить, чтобы каждая рамка длилась правильное время (например, 1/30 или 1/60 секунды) в ожидании или спя, в то время как метод vsync control использует поддержку целевой платформы для вертикальной синхронизации, чтобы обеспечить якорь для расчета времени игры.

[Карточка темы](../Темы/Cameras_And_Display.md#p-95b81f44c60e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_timing_method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_timing_method.htm)

## display_set_ui_visibility

`display_set_ui_visibility(flags)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для показа или сокрытия системы UI только на Android и iOS.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flags` | `Real` | Обязательный | Флаги системы Android, которые можно использовать (в качестве целого значения). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to show or hide the system UI on Android and iOS only.

`flags` — The Android SYSTEM flags to use (as an integer value).

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-ba630e79ccf1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_ui_visibility.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_ui_visibility.htm)

## gif_add_surface

`gif_add_surface(gif_index, surface, delay_time, [xoffset], [yoffset], [quantization])` → `Real`

**Статус** — Pure=`false`.

С этой функцией можно сохранить рамку в файл GIF с поверхности. Время задержки рассчитывается в 1/100 секунды, но при этом следует отметить, что после создания GIF различные браузеры могут интерпретировать задержку рам слегка по-другому.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `gif_index` | `Id.Gif` | Обязательный | Идентификатор гиф для добавления данных о поверхности |
| `surface` | `Id.Surface` | Обязательный | Идентификационный номер поверхности, используемой в качестве дополнительной рамы |
| `delay_time` | `Real` | Обязательный | Время задержки для рамы (в 100 секундах) |
| `xoffset` | `Real` | Необязательный | [Факультативно] Смещение вдоль оси Х поверхности, с тем чтобы добавить: |
| `yoffset` | `Real` | Необязательный | [Факультативно] Смещение вдоль оси Y поверхности, добавляемое из |
| `quantization` | `Real` | Необязательный | [Вариант] Сумма квантизации от 0 до 3 (0 - низкое качество, 3 - самое высокое качество, по умолчанию - 2) |

Подсказка имён компилятора — `gif_add_surface(gifindex,surfaceindex,delaytime,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can save a frame to a GIF file from a surface. The delay time is calculated in 1/100ths of a second, but note that once the GIF has been created different browsers may interpret the frame delay slightly differently.

`gif_index` — The ID of gif to add the surface data to

`surface` — The ID of the surface to use as the added frame

`delay_time` — The delay time for the frame (in 100ths of a second)

`xoffset` — [Optional] The offset along the X axis of the surface to add from

`yoffset` — [Optional] The offset along the Y axis of the surface to add from

`quantization` — [Optional] The quantization amount from 0 to 3 (0 lowest quality, 3 highest quality, default is 2)

</details>

**Особенности применения**

- Эта функция будет работать только с поверхностями, использующими формат surface_rgba8unorm (по умолчанию).
- Вы подаете ID файла GIF (в соответствии с функцией gif_open) и поверхность (в соответствии с функцией surface_create), а также время задержки между рамами.
- Обратите внимание, что в вашем GIF не существует встроенных ограничений на количество или размер этих рамок, но если вы используете слишком много памяти, функция будет неверна и возвратна -1, иначе она возвратит 0.

[Карточка темы](../Темы/Cameras_And_Display.md#p-251bce5b8885) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_add_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_add_surface.htm)

## gif_open

`gif_open(width, height, [clear_colour])` → `Id.Gif`

**Статус** — Pure=`false`.

С помощью функции можно создать пустой формат GIF, готовый к добавлению данных. Функция возвращает уникальное идентификационное значение, используемое для идентификации GIF в последующих функциях, или оно вернется -1, если GIF не может быть инициализирован (например, если ширина/высота слишком велика для памяти).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `width` | `Real` | Обязательный | Ширина GIF для создания |
| `height` | `Real` | Обязательный | Высота GIF для создания |
| `clear_colour` | `Constant.Color` | Необязательный | Цвет (RGB) для очистки GIF (недостаток чёрного цвета) |

Подсказка имён компилятора — `gif_open(width,height,...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create an empty GIF format image, ready to have data added to it. The function will return the unique ID value used to identify the GIF in subsequent functions, or it will return -1 if the GIF could not be initialized (for example, if the width/height are too big for the memory available).

`width` — The width of the GIF to create

`height` — The height of the GIF to create

`clear_colour` — [Optional] The colour (RGB) to clear the GIF to (defaults to black)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При использовании этой функции вы должны позвонить gif_save, чтобы прекратить создание GIF, прежде чем открыть другой файл для записи (так что на каждые gif_open должен иметься сопровождающий gif_save).
- Когда вы называете функцию, вам нужно указать ширину и высоту GIF (в пикселях, и нет верхнего предела размера, кроме доступной памяти), и функция возвращает уникальное идентификационное значение, используемое для идентификации GIF в последующих функциях, или оно возвращается -1, если GIF не может быть инициализирован (например, если ширина/высота слишком велика для памяти).

[Карточка темы](../Темы/Cameras_And_Display.md#p-7116d2b0a63f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_open.htm)

## gif_save

`gif_save(gif_index, fname)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно сохранить анимацию GIF. Заметьте, что GameMaker не автоматически добавляете расширение файла .gif, так что вы должны включить это как часть строки имени файла, если вы хотите, чтобы сохранённый файл был идентифицирован как GIF. Созданный GIF будет скомпонован с помощью Universal 884 Palette.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `gif_index` | `Id.Gif` | Обязательный | Идентификатор GIF для сохранения |
| `fname` | `String` | Обязательный | Имя файла, которое будет использоваться для GIF |

Подсказка имён компилятора — `gif_save(gif, filename)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can save out a GIF animation. Note that GameMaker does not automatically append the .gif file extension, so you should include this as part of the filename string if you wish the saved file to be identified as a GIF. The created GIF will be palletised using the Universal 884 Palette.

`gif_index` — The ID of the GIF to save

`fname` — The filename to use for the GIF

</details>

**Особенности применения**

- Эта функция закрывает идентификатор к снимку GIF. Это означает, что после сохранения вы не можете использовать этот идентификатор GIF снова и вам нужно открыть новый GIF с помощью gif_open.
- Обратите внимание, что если функция успешно функционирует и GIF сохранена правильно, то она возвратит 0, а в противном случае возвратится -1.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c380a30ca677) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save.htm)

## gif_save_buffer

`gif_save_buffer(gif_index)` → `Real`

**Статус** — Pure=`false`.

С помощью функции можно сохранить анимацию GIF. Обратите внимание, что окончательные данные GIF будут скомпонованы с помощью Palette Universal 884.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `gif_index` | `Id.Gif` | Обязательный | Идентификатор GIF для сохранения |

Подсказка имён компилятора — `gif_save_buffer(gif)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can save out a GIF animation. Note that the final GIF data will be palletised using the Universal 884 Palette.

`gif_index` — The ID of the GIF to save

</details>

**Особенности применения**

- Эта функция закрывает идентификатор к снимку GIF. Это означает, что после сохранения вы не можете использовать этот идентификатор GIF снова и вам нужно открыть новый GIF с помощью gif_open.

[Карточка темы](../Темы/Cameras_And_Display.md#p-4131fb52b4b7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save_buffer.htm)

## screen_save

`screen_save(fname)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сохранить скриншот игры, как она сейчас появляется в окне игры. Файл будет сохранен в рабочем справочнике игры, который в окнах находится по адресу &lt;drive&gt;:/Users/YURUSERNAME/AppData/Local/[Game Name]/, и на Mac будет ~/Library/Application Support/[Game Name]/. Запечатанное изображение будет последним отражателем поверхности приложения в игре, или (если поверхность приложения отключена) это будет изображение всего дисплея или окна. Важно отметить, что эта функция предназначена для использования в Draw GUI конечном событии, которое должно дать последовательные результаты по всем платформам.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла для скриншота для сохранения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can save a screenshot of the game as it currently appears in the game window. The file will be saved to the working directory of the game, which in windows is located at &lt;drive&gt;:/Users/YOURUSERNAME/AppData/Local/[Game Name]/ and on Mac it would be ~/Library/Application Support/[Game Name]/. The image captured will be the final render of the application surface of the game, or (if the app surface has been disabled) it will be an image of the whole display or window. It is important to note that the function is designed to be called in the Draw GUI End Event, which should give consistent results across all platforms.

`fname` — The filename for the screenshot to save

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не работает над целевым показателем HTML5.
- Если вам нужно больше контроля над тем, что сберегается, вы должны использовать функцию screen_save_part.

[Карточка темы](../Темы/Cameras_And_Display.md#p-ea71d631f269) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save.htm)

## screen_save_part

`screen_save_part(fname, x, y, w, h)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сохранить скриншот части игры, как он сейчас появляется в игровом дисплее. Координаты выбора основаны на абсолютном размере экрана (или окна, если не полного экрана), так что (0, 0) всегда является левым верхним углом экрана (или окна).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fname` | `String` | Обязательный | Имя файла для скриншота для сохранения |
| `x` | `Real` | Обязательный | Х координаты верхнего левого угла зоны экрана для захвата |
| `y` | `Real` | Обязательный | Координаты y верхнего левого угла зоны экрана для захвата |
| `w` | `Real` | Обязательный | Ширина площади экрана для захвата |
| `h` | `Real` | Обязательный | Высота поверхности экрана для захвата |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can save a screenshot of a part of the game as it currently appears in the game display. The selection coordinates are based on the absolute size of the display (or window if not fullscreen), so (0, 0) is always the top-left hand corner of the screen (or window).

`fname` — The filename for the screenshot to save

`x` — The x coordinate of the top left corner of the area of the screen to capture

`y` — The y coordinate of the top left corner of the area of the screen to capture

`w` — The width of the area of the screen to capture

`h` — The height of the area of the screen to capture

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не работает над целевым показателем HTML5.
- Координаты выбора основаны на абсолютном размере экрана (или окна, если не полного экрана), поэтому (0, 0) всегда является верхним левым углом экрана (или окна).
- Сохранить часть экрана, в котором будет снят пример. Файл будет сохранен в рабочем каталоге игры.

[Карточка темы](../Темы/Cameras_And_Display.md#p-1ac07d161919) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save_part.htm)

## sphere_is_visible

`sphere_is_visible(x, y, z, r)` → `Bool`

**Статус** — Pure=`true`.

Эта функция проверяет сферу радиуса r в положении x,y,z по отношению к текущему виду frustum. Возвращается true, если сфера пересекается или содержится в виде frustum, и false, если сфера полностью выходит за пределы обзора frustum.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Место для проверки. |
| `y` | `Real` | Обязательный | Положение у, которое нужно проверить. |
| `z` | `Real` | Обязательный | Место z проверить. |
| `r` | `Real` | Обязательный | Радиус сферы проверить. |

Подсказка имён компилятора — `sphere_is_visible(x,y,z,radius)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks a sphere of radius r at position x,y,z against the current view frustum. Returns true if the sphere intersects or is contained in the view frustum and false if the sphere is completely outside the view frustum.

`x` — The x position to check.

`y` — The y position to check.

`z` — The z position to check.

`r` — The radius of the sphere to check.

</details>

**Особенности применения**

- Фрустум обзора определяется в настоящее время установленными матрицами просмотра и проекции, которые обычно являются активными матрицами просмотра и проекции камеры.

[Карточка темы](../Темы/Cameras_And_Display.md#p-bf3ddcdf0af0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/sphere_is_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/sphere_is_visible.htm)

## view_get_camera

`view_get_camera(viewport)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения уникального идентификационного значения камеры, выделенной данному смотровому порталу (от 0 до 7).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_camera(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique camera ID value for the camera assigned to the given viewport (from 0 - 7). If no camera is assigned, the function will return -1.

`viewport` — The viewport to target (0 - 7)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-7c71919b5bda) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_camera.htm)

## view_get_hport

`view_get_hport(viewport)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения высоты данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_hport(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the height of the given viewport.

`viewport` — The viewport to target (0 - 7)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-d1109e4c5aac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_hport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_hport.htm)

## view_get_surface_id

`view_get_surface_id(viewport)` → `Id.Surface`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения уникального идентификационного значения поверхности, отведенной данному смотровому порту (если эта поверхность не была выделена, то она возвращается -1).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_surface_id(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the unique ID value for the surface assigned to the given viewport (will return -1 if no surface has been assigned).

`viewport` — The viewport to target (0 - 7)

</details>

**Особенности применения**

- Он возвращает неверный идентификатор (-1) в случае, если не назначена поверхность.

[Карточка темы](../Темы/Cameras_And_Display.md#p-9f4367408062) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_surface_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_surface_id.htm)

## view_get_visible

`view_get_visible(viewport)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки видимости данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_visible(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check the visibility of the given viewport.

`viewport` — The viewport to target (0 - 7)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-a529bb30db2e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_visible.htm)

## view_get_wport

`view_get_wport(viewport)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения ширины данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_wport(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the width of the given viewport.

`viewport` — The viewport to target (0 - 7)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-202515982684) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_wport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_wport.htm)

## view_get_xport

`view_get_xport(viewport)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения x позиции данного портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_xport(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the x position of the given viewport.

`viewport` — The viewport to target (0 - 7)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-a6abff46e4b3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_xport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_xport.htm)

## view_get_yport

`view_get_yport(viewport)` → `Real`

**Статус** — Pure=`true`.

Эта функция может использоваться для извлечения позиции y данного портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |

Подсказка имён компилятора — `view_get_yport(view)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to retrieve the y position of the given viewport.

`viewport` — The viewport to target (0 - 7)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-38a111413349) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_yport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_yport.htm)

## view_set_camera

`view_set_camera(viewport, camera_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция отбирает указанную камеру к данному смотровому порту.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `camera_id` | `Id.Camera` | Обязательный | Уникальное идентификационное значение камеры вернулось, когда вы создали камеру |

Подсказка имён компилятора — `view_set_camera(view,camera)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function assigns the given camera to the given viewport.

`viewport` — The viewport to target (0 - 7)

`camera_id` — The unique camera ID value returned when you created the camera

</details>

**Особенности применения**

- Вы даете смотровой порт для установки (от 0 до 7) и поставляете уникальную камеру (в ответ на camera_create функцию или когда вы используете view_get_camera).

[Карточка темы](../Темы/Cameras_And_Display.md#p-75efaecec902) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_camera.htm)

## view_set_hport

`view_set_hport(viewport, h)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения высоты данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `h` | `Real` | Обязательный | Новая высота (в пикселях) |

Подсказка имён компилятора — `view_set_hport(view,hport)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the height of the given viewport.

`viewport` — The viewport to target (0 - 7)

`h` — The new height (in pixels)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-f197760eb0d9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_hport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_hport.htm)

## view_set_surface_id

`view_set_surface_id(viewport, surface_id)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет поверхность для того, чтобы нарисовать содержимое данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `surface_id` | `Id.Surface` | Обязательный | Идентификатор поверхности. |

Подсказка имён компилятора — `view_set_surface_id(view,surface_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the surface to draw the contents of the given viewport to.

`viewport` — The viewport to target (0 - 7)

</details>

**Особенности применения**

- При работе с поверхностями часто требуется запечатлеть всю видимую область экрана на поверхности, и поэтому вы отправите ее на обзорную панель с использованием этой функции.
- При использовании этой функции вы даете индекс просмотра (от 0 до 7) и поверхность (либо application_surface, либо идентификатор, возвращенный функцией surface_create) или, если ранее была установлена поверхность и вы хотите удалить ее, значение -1.

[Карточка темы](../Темы/Cameras_And_Display.md#p-436e6c1b6d16) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_surface_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_surface_id.htm)

## view_set_visible

`view_set_visible(viewport, visible)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения видимости данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `visible` | `Bool` | Обязательный | Видимость (true видна, а false невидима) |

Подсказка имён компилятора — `view_set_visible(view,visible)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the visibility of the given viewport.

`viewport` — The viewport to target (0 - 7)

`visible` — Visibility toggle (true is visible and false is invisible)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-4ef89997b26c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_visible.htm)

## view_set_wport

`view_set_wport(viewport, w)` → `Real`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения ширины данного смотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `w` | `Real` | Обязательный | Новая ширина (в пикселях) |

Подсказка имён компилятора — `view_set_wport(view,wport)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the width of the given viewport.

`viewport` — The viewport to target (0 - 7)

`w` — The new width (in pixels)

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-39a28365a03b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_wport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_wport.htm)

## view_set_xport

`view_set_xport(viewport, x)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения положения x данного просмотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `x` | `Real` | Обязательный | Новая должность x |

Подсказка имён компилятора — `view_set_xport(view,xport)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the x position of the given viewport.

`viewport` — The viewport to target (0 - 7)

`x` — The new x position

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-315bb2d010ac) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_xport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_xport.htm)

## view_set_yport

`view_set_yport(viewport, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция может использоваться для определения положения y данного просмотрового портала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `viewport` | `Real` | Обязательный | Вид на объект (0-7) |
| `y` | `Real` | Обязательный | Новая y позиция |

Подсказка имён компилятора — `view_set_yport(view,yport)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set the y position of the given viewport.

`viewport` — The viewport to target (0 - 7)

`y` — The new y position

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-652df0b3b6b8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_yport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_yport.htm)

## window_center

`window_center()` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно сфокусировать окно игры в дисплее, когда целевой модуль Windows, Ubuntu (Linux) или macos, или вы можете связать его в браузере, если целевой модуль HTML5.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can centre the game window in the display when the target module is Windows, Ubuntu (Linux) or macOS, or you can centre it in the browser if the target module is HTML5.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ, если вы перестроили окно игры на текущей ступеньке (например, переключив с полного экрана на окно или используя window_set_size) и хотите центрировать новое окно, эту функцию следует называть по крайней мере 10 шагов позже (например, используя сигнализацию), иначе она может не работать правильно.

[Карточка темы](../Темы/Cameras_And_Display.md#p-160ef88db8db) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_center.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_center.htm)

## window_device

`window_device()` → `Pointer`

**Статус** — устаревшее объявление, Pure=`true`.

Эта функция возвращает текущий указатель D3D устройства, который вы можете (например) передать DLL или Dilib на Windows и Macos.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the current D3D device pointer, which you can then (for example) pass through to a DLL or Dylib on Windows and macOS.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция была депрецирована в GameMaker году в пользу os_get_info().

[Карточка темы](../Темы/Cameras_And_Display.md#p-10a8956c6dd9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_device.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_device.htm)

## window_enable_borderless_fullscreen

`window_enable_borderless_fullscreen(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно использовать режим полного экрана без границ, который использует окно без границ при переходе на полный экран, а не при создании игры, которое будет использоваться исключительно для отображения. Обратите внимание, что это будет происходить только при следующем переходе на полный экран (так что если игра в настоящее время работает в полном экране, то ничто не изменится немедленно).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включает ли режим полного экрана без границ (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable borderless fullscreen mode which uses a borderless window when switching to fullscreen rather than making the game take over exclusive use of the display. Note that this will only take effect on the next switch to fullscreen (so if the game is currently running in fullscreen then nothing will immediately change).

`enable` — Whether to enable borderless fullscreen mode (true) or not (false).

</details>

**Особенности применения**

- Вы должны позвонить на эту функцию перед переходом на полный экран с использованием window_set_fullscreen, поскольку эта функция ничего не изменит, когда она уже работает в полном экране.
- ПРИМЕЧАНИЕ Эта функция работает только на Windows и acOS.
- Когда игра проходит в безкамерном окне, она все еще работает в окне, однако GameMaker меняет размер окна так, что он покрывает весь экран.

[Карточка темы](../Темы/Cameras_And_Display.md#p-fa370c35b2fa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_enable_borderless_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_enable_borderless_fullscreen.htm)

## window_get_borderless_fullscreen

`window_get_borderless_fullscreen()` → `Undefined`

**Статус** — Pure=`true`.

Эта функция возвращает, использует ли режим полного экрана окно без границ или игра принимает эксклюзивный контроль дисплея.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether fullscreen mode uses a borderless window or whether the game takes exclusive control of the display.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция работает только на Windows и acOS.

[Карточка темы](../Темы/Cameras_And_Display.md#p-04921c0ecaba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_borderless_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_borderless_fullscreen.htm)

## window_get_caption

`window_get_caption()` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает заголовок окна (это текст, который появляется на верхней части окна рядом с его значками).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the caption of the window (this is the text that appears on the top of the window, next to its icon).

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-6056d6c16812) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_caption.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_caption.htm)

## window_get_color

`window_get_color()` → `Constant.Color`

**Статус** — американское написание, Pure=`true`.

Эта функция возвращает фоновый цвет окна игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the background color of the game window.

</details>

**Особенности применения**

- Этот цвет представляет собой то, что будет использоваться для тех участков окна игры, которые не заняты никакими просмотрами.
- Вышеприведенный рисунок имеет два вида с двумя обзорными портами, каждый из которых вырисовывается в разных местах.

[Карточка темы](../Темы/Cameras_And_Display.md#p-d2199c95f389) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_colour.htm)

## window_get_colour

`window_get_colour()` → `Constant.Color`

**Статус** — британское написание, Pure=`true`.

Эта функция возвращает фоновый цвет окна игры. Этот цвет представляет то, что будет использоваться для тех областей окна игры, которые не заняты никакими просмотрами.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the background colour of the game window. This colour represents that which will be used for those areas of the game window that are not occupied by any views.

</details>

**Особенности применения**

- Вышеприведенный рисунок имеет два вида с двумя обзорными портами, каждый из которых вырисовывается в разных местах.

[Карточка темы](../Темы/Cameras_And_Display.md#p-d2199c95f389) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_colour.htm)

## window_get_cursor

`window_get_cursor()` → `Constant.Cursor`

**Статус** — Pure=`true`.

С этой функцией можно получить текущий курсор, используемый в окне игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current cursor being used in the game window.

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-66b8c955ce81) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_cursor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_cursor.htm)

## window_get_fullscreen

`window_get_fullscreen()` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, находится ли окно игры в режиме полного экрана (правда) или нет (ложно).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether the game window is in fullscreen mode (true) or not (false).

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-cd075b12e7cb) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_fullscreen.htm)

## window_get_height

`window_get_height()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущую высоту (в пикселях) окна игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current height (in pixels) of the game window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на GX.games, это возвращает высоту зоны браузера.

[Карточка темы](../Темы/Cameras_And_Display.md#p-1a92d85efa04) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_height.htm)

## window_get_showborder

`window_get_showborder()` → `Bool`

**Статус** — Pure=`true`.

Возвращает ли граница вокруг окна в режиме с оконным окном.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns whether the border around the window is shown in windowed mode.

</details>

**Особенности применения**

- Эта функция работает только на Windows.
- Он соответствует опции безграничного окна в опциях Windows Графические параметры; он получает значение этого чекового ящика в игре.

[Карточка темы](../Темы/Cameras_And_Display.md#p-8e56b400e7fc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_showborder.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_showborder.htm)

## window_get_visible_rects

`window_get_visible_rects(x1, y1, x2, y2)` → `Array[Real]`

**Статус** — Pure=`true`.

С помощью функции можно найти перекрывающуюся область прямоугольника, определенную (x1, y1) - (x2, y2) на каждом из приложенных дисплеев. Функция возвращает массив с 8 значениями на дисплей, где значения [0... 3] соответствуют накладкам x1, накладным значениям1, накладным х2, накладным значениям2 - определение области накладок на этом дисплее и будет установлено на 0,0,0,0 в случае отсутствия накладок - и значения [4 ... 7] соответствуют монитору, монитору1, монитору, монитору, монитору2 - координатам дисплея в виртуальном дисплее.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x1` | `Real` | Обязательный | Левый край прямоугольника для проверки |
| `y1` | `Real` | Обязательный | Верхний край прямоугольника проверить. |
| `x2` | `Real` | Обязательный | Правый край прямоугольника для проверки |
| `y2` | `Real` | Обязательный | Проверьте нижний край прямоугольника. |

Подсказка имён компилятора — `window_get_visible_rects(startx,starty,endx,endy)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find the overlapping region of the rectangle defined by (x1, y1) to (x2, y2) on each of the attached displays. The function will return an array with 8 values per display, where the values [0 ... 3] correspond to the overlapx1, overlapy1, overlapx2, overlapy2 - defining the region of overlap on this display and will be set to 0,0,0,0 if no overlap - and the values [4 ... 7] corresponds to the monitorx1, monitory1, monitorx2, monitory2 - the coordinates of the display in the virtual display space.

`x1` — The left edge of the rectangle to check

`y1` — The top edge of the rectangle to check.

`x2` — The right edge of the rectangle to check

`y2` — The bottom edge of the rectangle to check.

</details>

**Особенности применения**

- Функция возвращает массив с 8 значениями на дисплей (т.е. если у вас есть два дисплея, то массив будет иметь длину 16 индексов), где значения [0... 3] соответствуют накладкам x1, накладным значениям, накладкам x2, накладкам2 - определение области наложения на это дисплей и будут установлены на 0, 0, 0, 0, если не будет накладок - и значения [4 ... 7] соответствуют монитору x1, монитору1, монитору x2, монитору2 - координатам дисплея в виртуальном пространстве дисплея.

[Карточка темы](../Темы/Cameras_And_Display.md#p-e3e5b2cd97c4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_visible_rects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_visible_rects.htm)

## window_get_width

`window_get_width()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить текущую ширину (в пикселях) окна игры.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the current width (in pixels) of the game window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ на GX.games, это возвращает ширину зоны браузера.

[Карточка темы](../Темы/Cameras_And_Display.md#p-5eb1a5d128a3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_width.htm)

## window_get_x

`window_get_x()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить x положение (в пикселях) в браузере, если это игра HTML5 или дисплей, если это Windows, Ubuntu (Linux) или macos.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the x position (in pixels) within the browser if it is an HTML5 game or within the display if it is a Windows, Ubuntu (Linux) or macOS game.

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-f80663132a9c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_x.htm)

## window_get_y

`window_get_y()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить Y положение (в пикселях) в браузере, если это игра HTML5 или дисплей, если это Windows, Ubuntu (Linux) или macos.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the y position (in pixels) within the browser if it is an HTML5 game or within the display if it is a Windows, Ubuntu (Linux) or macOS game.

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-fe17ba5099f5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_y.htm)

## window_handle

`window_handle()` → `Pointer`

**Статус** — Pure=`true`.

С помощью функции можно получить внутреннее значение ID Windows (HWND, указатель).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the internal Windows ID value (the HWND, a pointer).

</details>

**Особенности применения**

- Эта функция действительно полезна только для разработчиков расширения, которым нужен идентификатор окон для вызова Windows API в коде DLL (возвращенный указатель должен быть вложен в строку и затем в C++ просто отбросить его на HWND).

[Карточка темы](../Темы/Cameras_And_Display.md#p-df1fed766bb1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_handle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_handle.htm)

## window_has_focus

`window_has_focus()` → `Bool`

**Статус** — Pure=`true`.

С помощью функции можно опросить состояние окна (или вкладки), и если она потеряет фокус, функция вернется false, в противном случае она возвратит true.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can poll the window (or tab) state and if it loses focus the function will return false, otherwise it will return true.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция действительна только на HTML5, GX.games, Windows и acOS платформах.

[Карточка темы](../Темы/Cameras_And_Display.md#p-f6c1804c86ce) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_has_focus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_has_focus.htm)

## window_minimise

`window_minimise()` → `Undefined`

**Статус** — британское написание, Pure=`true`.

Эта функция сводит к минимуму окно игры. Вы можете восстановить его с помощью window_restore().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function minimises the game window. You can restore it with window_restore().

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это поддерживается только на Windows, acOS и Linux. На acOS игра не восстановится с window_restore, так как выполнение приостанавливается в минимизированном состоянии.
- Нажатие пространства позволит свести к минимуму окно игры и установить сигнал тревоги 0-300 шагов.

[Карточка темы](../Темы/Cameras_And_Display.md#p-e97b168aaa92) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_minimise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_minimise.htm)

## window_mouse_get_delta_x

`window_mouse_get_delta_x()` → `Real`

**Статус** — Pure=`true`.

Вернуло, сколько пикселей курсор мыши переместился по оси x с последней рамы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns how many pixels the mouse cursor has moved on the x axis since the last frame.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвращает значение дельты как при блокировке мыши, так и при отсутствии (см. window_mouse_get_locked).
- Это количество пикселей курсор переместился по оси Х, между предыдущим и текущим этапом игры.

[Карточка темы](../Темы/Cameras_And_Display.md#p-cf7bc0df74db) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_x.htm)

## window_mouse_get_delta_y

`window_mouse_get_delta_y()` → `Real`

**Статус** — Pure=`true`.

Вернуло, сколько пикселей курсор мыши переместился по оси y с последней рамы.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns how many pixels the mouse cursor has moved on the y axis since the last frame.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция возвращает значение дельты как при блокировке мыши, так и при отсутствии (см. window_mouse_get_locked).
- Это количество пикселей курсора переместилось по оси Y между предыдущим и текущим этапом игры.

[Карточка темы](../Темы/Cameras_And_Display.md#p-af6deaaeabcf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_y.htm)

## window_mouse_get_locked

`window_mouse_get_locked()` → `Bool`

**Статус** — Pure=`true`.

Возвращает, был ли курсор мыши заблокирован с использованием функции window_mouse_set_locked.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Returns whether the mouse cursor was locked using function window_mouse_set_locked.

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-6165b1abc490) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_locked.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_locked.htm)

## window_mouse_get_x

`window_mouse_get_x()` → `Real`

**Статус** — Pure=`true`.

С этой функцией можно получить x курсора мыши (в пикселях) в браузере, если это игра HTML5 или дисплей, если это Windows, Ubuntu (Linux) или Macos.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the x position of the mouse cursor (in pixels) within the browser if it is an HTML5 game or within the display if it is a Windows, Ubuntu (Linux) or macOS game.

</details>

**Особенности применения**

- Регулярные функции мыши см. в разделе, посвященном вводу мыши.

[Карточка темы](../Темы/Cameras_And_Display.md#p-d5918b602e38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_x.htm)

## window_mouse_get_y

`window_mouse_get_y()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить Y курсора мыши (в пикселях) в браузере, если это игра HTML5 или дисплей, если это Windows, Ubuntu (Linux) или Macos.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can get the y position of the mouse cursor (in pixels) within the browser if it is an HTML5 game or within the display if it is a Windows, Ubuntu (Linux) or macOS game.

</details>

**Особенности применения**

- Регулярные функции мыши см. в разделе, посвященном вводу мыши.

[Карточка темы](../Темы/Cameras_And_Display.md#p-e188b562e5a3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_y.htm)

## window_mouse_set

`window_mouse_set(x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить или установить положение мыши в окне игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Х координаты в окне. |
| `y` | `Real` | Обязательный | Координаты y в окне. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change or set the position of the mouse within the game window.

`x` — The x coordinate in the window.

`y` — The y coordinate in the window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция может использоваться только на рабочих столах (Windows, Ubuntu и macos).
- Примечание В отношении обычных функций мыши см. раздел, посвященный вводу мыши.
- Эта функция не работает на Убунту, если Вэйланд включен.
- TIP Вы можете запереть мышь в окне, позвонив window_mouse_set_locked, что устраняет необходимость вручную установить положение мыши.

[Карточка темы](../Темы/Cameras_And_Display.md#p-4b3cca6bbeda) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set.htm)

## window_mouse_set_locked

`window_mouse_set_locked(enable)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно включить или отключить замок мыши. При включении курсор мыши скрыт и заперт в центре окна. При отключении курсор мыши показан и открыт. Пока курсор заблокирован, вы все еще можете использовать функции window_mouse_get_delta_x() и window_mouse_get_delta_y(), чтобы получить, сколько он двигался со времени последней кадра.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Включить (true) или отключить (false) замок мыши. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can enable or disable mouse lock. When enabled, the mouse cursor is hidden and locked at the center of the window. When disabled, the mouse cursor is shown and unlocked. While the cursor is locked, you can still use functions window_mouse_get_delta_x() and window_mouse_get_delta_y() to retrieve how much has it moved since the last frame.

`enable` — Enable (true) or disable (false) mouse lock.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Используйте window_mouse_get_locked, чтобы заблокировать состояние мыши.
- ПРИМЕЧАНИЕ к пункту HTML5 эта функция не может быть использована в Create событии, поскольку эта платформа требует сначала щелчок холста.
- Эта функция не работает на Убунту, если Вэйланд включен.
- Движение мышей по-прежнему можно читать через функции window_mouse_get_delta_x и window_mouse_get_delta_y.
- курсор возвращается в свое предыдущее "видимое" состояние, когда мыши снова отключены, т.е. когда функция называется с возможностью отключения.

[Карточка темы](../Темы/Cameras_And_Display.md#p-d634b108419a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set_locked.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set_locked.htm)

## window_post_message

`window_post_message(message)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция предназначена для цели GX.games и используется для отправки сообщения на окно хост-компьютера, содержащее игру. Она принимает строку, которая отправляется на сервер iframe.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `message` | `String` | Обязательный | Сообщение, которое должно быть передано на окно носителя |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is for the GX.games target and is used to send a message to the host window containing the game. It takes a string which is sent to the host iframe.

`message` — The message to be passed to the host window

</details>

**Особенности применения**

- На вебстранице хост-компьютера должна содержаться информация об игре в рамках iframe (как показано в примере ниже).
- В скрипте на той же странице вы можете использовать окно.
- На веб-странице будет также получено сообщение 'gm_post_message_listener_setup_complete' после того, как слушатель слушателя закончил, что означает, что теперь он может начать получать сообщения.

[Карточка темы](../Темы/Cameras_And_Display.md#p-cad7d4bfbc7a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_post_message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_post_message.htm)

## window_restore

`window_restore()` → `Undefined`

**Статус** — Pure=`true`.

Эта функция восстанавливает окно игры, которое могло быть сведено к минимуму пользователем или с помощью функции window_minimise().

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function restores the game window which may have been minimised by the user or using the function window_minimise().

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это поддерживается только на Windows и Linux. На acOS игра не будет восстановлена, поскольку выполнение приостанавливается в минимальном состоянии.
- Нажатие пространства позволит свести к минимуму окно игры и установить сигнал тревоги 0-300 шагов.

[Карточка темы](../Темы/Cameras_And_Display.md#p-d6af815bb09c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_restore.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_restore.htm)

## window_set_caption

`window_set_caption(caption)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить или установить подзаголовок окон для комнаты, в которой вы сейчас находитсяе. Этот заголовок появляется на верхней части окна, рядом с иконой игры, когда игра не в режиме полного экрана.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `caption` | `String` | Обязательный | Новый заголовок. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change or set the windows caption for the room that you are currently in. This caption appears at the top of the window, beside the game icon, when the game is not in full screen mode.

`caption` — The new caption.

</details>

**Особенности применения**

- Этот субтитрь появляется на верхней части окна, рядом с иконой игры, когда игра не в режиме полного экрана.

[Карточка темы](../Темы/Cameras_And_Display.md#p-34cf9a3a26b3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_caption.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_caption.htm)

## window_set_color

`window_set_color(color)` → `Undefined`

**Статус** — американское написание, Pure=`false`.

Эта функция может установить фоновый цвет окна игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `color` | `Constant.Color` | Обязательный | Цвет, который будет установлен для региона. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can set the background color of the game window.

`color` — The color to set for the region.

</details>

**Особенности применения**

- Этот цвет представляет собой то, что будет использоваться для тех участков окна игры, которые не заняты никакими просмотрами.
- Цвет окна. Вышеприведенный рисунок имеет два вида с двумя обзорными порталами, каждый из которых построен в разных местах.

[Карточка темы](../Темы/Cameras_And_Display.md#p-8351fe23d3c8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_colour.htm)

## window_set_colour

`window_set_colour(colour)` → `Undefined`

**Статус** — британское написание, Pure=`false`.

Эта функция определяет фоновый цвет окна игры.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `colour` | `Constant.Color` | Обязательный | Цвет, который можно установить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the background colour of the game window.

`colour` — The colour to set the region.

</details>

**Особенности применения**

- Этот цвет представляет собой то, что будет использоваться для тех участков окна игры, которые не заняты никакими просмотрами.
- Цвет окна. Вышеприведенный рисунок имеет два вида с двумя обзорными порталами, каждый из которых построен в разных местах.

[Карточка темы](../Темы/Cameras_And_Display.md#p-8351fe23d3c8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_colour.htm)

## window_set_cursor

`window_set_cursor(cursor)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить курсор для окна игры на любой из встроенных постоянных.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `cursor` | `Constant.Cursor` | Обязательный | Рекурсор для окна игры. |

Подсказка имён компилятора — `window_set_cursor(curs)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the cursor for the game window to any one of the built-in constants.

`cursor` — The cursor to set for the game window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ по макосу: некоторые типы курсоров могут отсутствовать, если они не представлены ОС. Для любых отсутствующих типов необходимо использовать специальное спрайтное изображение.

[Карточка темы](../Темы/Cameras_And_Display.md#p-df004eed76e9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_cursor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_cursor.htm)

## window_set_fullscreen

`window_set_fullscreen(full)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить окно игры на полный экран (true) или нет (false).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `full` | `Bool` | Обязательный | Поставить ли экран на полный экран (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the game window to be full screen (true) or not (false).

`full` — Whether to set the screen to fullscreen (true) or not (false).

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-739820c3c951) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_fullscreen.htm)

## window_set_max_height

`window_set_max_height(height)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения максимальной высоты окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры на любой размер, который он пожелает, однако с помощью этой функции вы можете ограничить максимальную высоту до указанного размера. Если вы хотите вернуться к по умолчанию (т.е. нет минимума), то используйте значение -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `height` | `Real` | Обязательный | Максимальная высота пикселей для окна игры. |

Подсказка имён компилятора — `window_set_max_height(maxheight)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a maximum window height for your game. If you enable the window resize option in the Game Options for the target platform, then the player can resize the game window to any size they wish, however by using this function you can limit the maximum height to the size you specify. If you wish to go back to the default behaviour (i.e.: no minimum), then use a value of -1.

`height` — The maximum height in pixels for the game window.

</details>

**Особенности применения**

- Эта функция доступна только на платформах Windows, acOS и Linux.

[Карточка темы](../Темы/Cameras_And_Display.md#p-dcd1e61f5889) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_height.htm)

## window_set_max_width

`window_set_max_width(width)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для определения максимальной ширины окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры до любого размера, однако с помощью этой функции вы можете ограничить максимальную ширину до указанного размера. Если вы хотите вернуться к по умолчанию (т.е. нет минимума), то используйте значение -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `width` | `Real` | Обязательный | Максимальная ширина пикселей для окна игры. |

Подсказка имён компилятора — `window_set_max_width(maxwidth)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a maximum window width for your game. If you enable the window resize option in the Game Options for the target platform, then the player can resize the game window to any size they wish, however by using this function you can limit the maximum width to the size you specify. If you wish to go back to the default behaviour (i.e.: no minimum), then use a value of -1.

`width` — The maximum width in pixels for the game window.

</details>

**Особенности применения**

- Эта функция доступна только на платформах Windows, acOS и Linux.

[Карточка темы](../Темы/Cameras_And_Display.md#p-70717560e361) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_width.htm)

## window_set_min_height

`window_set_min_height(height)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установления минимальной высоты окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры на любой размер, который он пожелает, однако с помощью этой функции вы можете ограничить минимальную высоту до указанного размера. Если вы хотите вернуться к по умолчанию (т.е. нет минимума), то используйте значение -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `height` | `Real` | Обязательный | Минимальная высота пикселей для окна игры. |

Подсказка имён компилятора — `window_set_min_height(minheight)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a minimum window height for your game. If you enable the window resize option in the Game Options for the target platform, then the player can resize the game window to any size they wish, however by using this function you can limit the minimum height to the size you specify. If you wish to go back to the default behaviour (i.e.: no minimum), then use a value of -1.

`height` — The minimum height in pixels for the game window.

</details>

**Особенности применения**

- Эта функция доступна только на платформах Windows, acOS и Linux.

[Карточка темы](../Темы/Cameras_And_Display.md#p-f64f29798002) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_height.htm)

## window_set_min_width

`window_set_min_width(width)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установления минимальной ширины окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры до любого размера, однако с помощью этой функции вы можете ограничить минимальную ширину до указанного размера. Если вы хотите вернуться к по умолчанию (т.е. нет минимума), то используйте значение -1.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `width` | `Real` | Обязательный | Минимальная ширина пикселей для окна игры. |

Подсказка имён компилятора — `window_set_min_width(minwidth)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set a minimum window width for your game. If you enable the window resize option in the Game Options for the target platform, then the player can resize the game window to any size they wish, however by using this function you can limit the minimum width to the size you specify. If you wish to go back to the default behaviour (i.e.: no minimum), then use a value of -1.

`width` — The minimum width in pixels for the game window.

</details>

**Особенности применения**

- Эта функция доступна только на платформах Windows, acOS и Linux.

[Карточка темы](../Темы/Cameras_And_Display.md#p-4674fea9d1be) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_width.htm)

## window_set_position

`window_set_position(x, y)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить окно игры в конкретное положение в дисплее (на macos, Linux(Ubuntu) и Windows) или в браузере (HTML5).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Координаты x места расположения окна. |
| `y` | `Real` | Обязательный | Координаты y, где можно разместить окно. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the game window to a specific position within the display (on macOS, Linux(Ubuntu) and Windows) or within the browser (HTML5).

`x` — The x coordinate of where to position the window.

`y` — The y coordinate of where to position the window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ С помощью вызова этой функции на ту же раму, что и вызов на window_set_size, она может не установить правильное положение окна. Позвоните на эту функцию в другой раме (например, установив сигнализацию для нескольких рам позже, чтобы установить положение окна) для предотвращения возникновения проблем.
- ПРИМЕЧАНИЕ Если в вашей игре HTML5 используется индивидуальный индекс.html и она устанавливает холст в фиксированное положение, то эта функция не будет влиять на положение окна.

[Карточка темы](../Темы/Cameras_And_Display.md#p-a19a09bf88a9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_position.htm)

## window_set_rectangle

`window_set_rectangle(x, y, w, h)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить положение окна игры в браузере (HTML5) или дисплее (Windows, Ubuntu (Linux) или macos) и установить также масштаб окна.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Новая координата х окна. |
| `y` | `Real` | Обязательный | Новая y координаты окна. |
| `w` | `Real` | Обязательный | Новая ширина окна. |
| `h` | `Real` | Обязательный | Новая высота окна. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the position of the game window within the browser (HTML5) or display (Windows, Ubuntu (Linux) or macOS) and set the scale of the window too.

`x` — The new x coordinate of the window.

`y` — The new y coordinate of the window.

`w` — The new width of the window.

`h` — The new height of the window.

</details>

[Карточка темы](../Темы/Cameras_And_Display.md#p-0d33e01b9d27) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_rectangle.htm)

## window_set_showborder

`window_set_showborder(show)` → `Undefined`

**Статус** — Pure=`false`.

Устанавливает, показана ли граница вокруг окна в режиме с оконным окном.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `show` | `Bool` | Обязательный | Показать ли оконную границу (правда) или нет (ложно). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

Sets whether the border around the window is shown in windowed mode.

`show` — Whether to show the window border (true) or not (false).

</details>

**Особенности применения**

- Эта функция работает только на Windows.
- Он соответствует опции "Безграничное окно" в опциях Windows Graphics; он меняет значение этого чекового ящика в игре.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c8555ada3592) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_showborder.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_showborder.htm)

## window_set_size

`window_set_size(w, h)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить размер окна игры. Если вы используете эту функцию для изменения размера окна игры, содержимое окна будет увеличено до соотношения 1:1 к фоновому холсту, которое сохранит хрустящий и ясный изображение (хотя и масштаб окна не является номером или размером с обзор).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `w` | `Real` | Обязательный | Новая ширина окна. |
| `h` | `Real` | Обязательный | Новая высота окна. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the size of the game window. If you use this function to change the size of the game window, the contents of the window will be scaled to fit with a 1:1 ratio to the background canvas which will keep the image crisp and clear (although scaled if the window is other than the room or view size).

`w` — The new width of the window.

`h` — The new height of the window.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ GX.games и HTML5: Вы не можете использовать это для изменения размера холста при создании веб-игры. Это должно быть сделано путем подключения к основному сайту (например, использование JavaScript расширения для изменения размера холста или функций вызова с соответствующего сайта API).
- ПРИМЕЧАНИЕ, если вы изменили окно игры с полного экрана на окно или наоборот в текущей раме, эту функцию следует назвать по крайней мере 10 шагов позже (например, используя сигнализацию), иначе она может работать неправильно.
- Если вы используете эту функцию для изменения размера окна игры, содержимое окна будет увеличено до соотношения 1:1 к фоновому холсту, которое сохранит изображение хрустящим и ясным (хотя и масштабным, если окно отличается от размера комнаты или вида).

[Карточка темы](../Темы/Cameras_And_Display.md#p-7c9ca9becdd3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_size.htm)

## window_view_mouse_get_x

`window_view_mouse_get_x(id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение мыши x относительно выбранного вида.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Вид для сравнения положения мыши. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the mouse x position relative to the view selected.

`id` — The id of the view to compare the mouse position to.

</details>

**Особенности применения**

- Регулярные функции мыши см. в разделе, посвященном вводу мыши.

[Карточка темы](../Темы/Cameras_And_Display.md#p-f94de93b2d04) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_x.htm)

## window_view_mouse_get_y

`window_view_mouse_get_y(id)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает положение мыши y относительно выбранного вида.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Any` | Обязательный | Вид для сравнения положения мыши. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the mouse y position relative to the view selected.

`id` — The id of the view to compare the mouse position to.

</details>

**Особенности применения**

- Регулярные функции мыши см. в разделе, посвященном вводу мыши.

[Карточка темы](../Темы/Cameras_And_Display.md#p-adf53dde5b1b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_y.htm)

## window_views_mouse_get_x

`window_views_mouse_get_x()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает координаты x мыши по отношению ко всем активным просмотрам и возвращает одно и то же значение mouse_x.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the x coordinate of the mouse with respect to all the active views and returns the same value mouse_x.

</details>

**Особенности применения**

- Регулярные функции мыши см. в разделе, посвященном вводу мыши.
- Это задаст микс координатам мыши в окне относительно всех активных просмотров.

[Карточка темы](../Темы/Cameras_And_Display.md#p-c8a3620b3bbf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_x.htm)

## window_views_mouse_get_y

`window_views_mouse_get_y()` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает y координаты мыши в отношении всех активных просмотров и возвращает одно и то же значение mouse_y.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the y coordinate of the mouse with respect to all the active views and returns the same value mouse_y.

</details>

**Особенности применения**

- Регулярные функции мыши см. в разделе, посвященном вводу мыши.
- Это поставило бы мою координату y мыши в окне относительно всех активных просмотров.

[Карточка темы](../Темы/Cameras_And_Display.md#p-eac46e56f7f3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_y.htm)
