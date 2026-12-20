# Cameras And Display

[Все разделы](../Темы.md)

<a id="p-11257dc777af"></a>

## Cameras And Display

Окно - это место, где GameMaker отображает вашу игру, и, в зависимости от мишени, есть различные вещи, которые можно сделать с ней, например установить ее на полный экран или нет, например. Камеры (и порты просмотра), тем не менее, регулируют то, что вы видите в этом окне, и поэтому имеете другую серию функций, предназначенных для них.

Разделы страницы — Display, Screen Saves.

Однако иногда недостаточно получить информацию только о окнах и просмотрах игры, и вам действительно нужно знать что-то о самом дисплее (в основном экране, на котором вывешивается окно игры).

Существует также несколько специальных функций, которые могут использоваться для сохранения дисплея или его части в файле изображения, как *.png или *.gif:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Display.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Display.htm)

<a id="p-59e5e9ec92bd"></a>

## Cameras And Viewports

Создавая комнаты в GameMaker году, нужно установить различные камеры и просмотры, чтобы контролировать то, что показано игроку.

Разделы страницы — Function Reference, Create &amp; Destroy, Camera Information, Views, Frustum Culling.

Видпорты - это, по сути, маленькие окна в вашем мире игр, которые позволяют вам показать игровые части комнаты, или масштабировать, или 1:1, и как таковые они необходимы, когда ваша комната игры больше размера.

GameMaker позволяет вам 8 независимых смотровых порталов (номер от 0 до 7) и неограниченное количество камер, из которых только 8 могут быть активированы в любой момент времени - по одному для каждого доступного смотрового портала, хотя обычно вам понадобится только один смотровой порт.

По сути, вы поместите камеру в комнату и определите "вид" (площадь) комнаты, которая будет видима для нее, и затем этот вид будет притягиваться к смотровому порту - обратите внимание, что обзор может быть другого размера, чем вид камеры, и как таковой вы можете исказить и масштабировать вид камеры, если он размером не 1:1.

ВАЖНЕЙШИЕ ВЕЩЕСТВА Легко запутаться, когда говорить о камерах, просмотрах и смотровых порталах, чтобы прояснить:

ПРИМЕЧАНИЕ По умолчанию вы должны выбрать SlearShip Buffer в Room Editor для показа цвета, и вы можете установить цвет только с помощью функции window_set_colour. Если вы не используете window_set_colour, то цвет будет чёрным.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/Cameras_And_View_Ports.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/Cameras_And_View_Ports.htm)

<a id="p-8b793299e5cf"></a>

## camera_apply

Эта функция немедленно приводит настройки данной камеры в соответствие с текущим видом камеры, который передается, и устанавливает ее как активную камеру.

[Сигнатура и параметры camera_apply](../API/Cameras_And_Display.md#camera_apply)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_apply.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_apply.htm)

<a id="p-fdc14f33367c"></a>

## camera_copy_transforms

Эта функция копирует все параметры, связанные с преобразованием исходный фотоаппарат на камеру назначения.

[Сигнатура и параметры camera_copy_transforms](../API/Cameras_And_Display.md#camera_copy_transforms)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_copy_transforms.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_copy_transforms.htm)

<a id="p-0f4408f76984"></a>

## camera_create

Эта функция создаст "пустый" камеру, т.е. камеру без определения параметров обзора или проекции. После создания камеры вы сможете использовать различные матричные функции для установления матриц обзора и проекции.

[Сигнатура и параметры camera_create](../API/Cameras_And_Display.md#camera_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create.htm)

<a id="p-2d9849f565c0"></a>

## camera_create_view

Эта функция создаст новую камеру и поместит свой вид в комнату, прежде чем вернуть уникальное идентификационное значение для идентификации камеры в будущих ссылках. Камера будет создана с использованием значений, которые вы установили в этой функции для местоположения, размера и других деталей, которые соотносятся с значениями, установленными в Room Editor.

[Сигнатура и параметры camera_create_view](../API/Cameras_And_Display.md#camera_create_view)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create_view.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_create_view.htm)

<a id="p-54df9ed1d386"></a>

## camera_destroy

Эта функция разрушает указанную камеру.

[Сигнатура и параметры camera_destroy](../API/Cameras_And_Display.md#camera_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_destroy.htm)

<a id="p-b87d6b5f2667"></a>

## camera_get_active

Эта функция может использоваться для извлечения уникального идентификационного значения камеры, используемого в настоящее время.

[Сигнатура и параметры camera_get_active](../API/Cameras_And_Display.md#camera_get_active)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_active.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_active.htm)

<a id="p-bd67b335348d"></a>

## camera_get_begin_script

Функция служит для извлечения идентификатора функции сценария, выделенного как стартовый скрипт для данной камеры. Если функция скрипта не установлена, то функция возвращает неверный идентификатор (-1).

[Сигнатура и параметры camera_get_begin_script](../API/Cameras_And_Display.md#camera_get_begin_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_begin_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_begin_script.htm)

<a id="p-cfb6926de3b6"></a>

## camera_get_default

Функция служит для извлечения уникального идентификационного значения камеры по умолчанию (камера, которую использует GameMaker, когда в комнате игры не активированы видеокамеры или порталы).

[Сигнатура и параметры camera_get_default](../API/Cameras_And_Display.md#camera_get_default)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_default.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_default.htm)

<a id="p-7344faa73fd2"></a>

## camera_get_end_script

Функция служит для извлечения идентификатора функции сценария, назначенной в качестве конечной функции данной камеры. Если функция сценария не установлена, то функция возвращает неверный идентификатор (-1).

[Сигнатура и параметры camera_get_end_script](../API/Cameras_And_Display.md#camera_get_end_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_end_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_end_script.htm)

<a id="p-488b7b1b105c"></a>

## camera_get_proj_mat

Эта функция возвращает матрицу проекции данной камеры. Функция возвращает матрицу, которая затем может быть использована в других матричных функциях или для установки проекционной матрицы другой камеры (используя camera_set_proj_mat).

[Сигнатура и параметры camera_get_proj_mat](../API/Cameras_And_Display.md#camera_get_proj_mat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_proj_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_proj_mat.htm)

<a id="p-7fa1bfa06dc9"></a>

## camera_get_update_script

Функция служит для извлечения идентификатора функции сценария, выделенного в качестве обновленного скрипта для данной камеры. Если скрипт не назначен, то функция возвращает неверный идентификатор (-1).

[Сигнатура и параметры camera_get_update_script](../API/Cameras_And_Display.md#camera_get_update_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_update_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_update_script.htm)

<a id="p-985640ac55a4"></a>

## camera_get_view_angle

Эта функция может использоваться для извлечения угла данной камеры. Отрицательное значение будет составлять 0 до 360.

[Сигнатура и параметры camera_get_view_angle](../API/Cameras_And_Display.md#camera_get_view_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_angle.htm)

<a id="p-4dc6b0e0e718"></a>

## camera_get_view_border_x

Эта функция может использоваться для извлечения значения x (горизонтального) пограничного значения, установленного для данной камеры, которое может быть установлено в свойствах комнат (см. камеры и виупорты) или через функцию camera_set_view_border. Это значение будет установлено в пикселях.

[Сигнатура и параметры camera_get_view_border_x](../API/Cameras_And_Display.md#camera_get_view_border_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_x.htm)

<a id="p-24e32b614879"></a>

## camera_get_view_border_y

Эта функция может использоваться для извлечения у (вертикального) пограничного значения, установленного для данной камеры, которое может быть установлено в свойствах комнат (см. камеры и виупорты) или через функцию camera_set_view_border. Это значение будет установлено в пикселях.

[Сигнатура и параметры camera_get_view_border_y](../API/Cameras_And_Display.md#camera_get_view_border_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_border_y.htm)

<a id="p-274936dec581"></a>

## camera_get_view_height

Эта функция может использоваться для извлечения высоты (в пикселях) данного вида камеры.

[Сигнатура и параметры camera_get_view_height](../API/Cameras_And_Display.md#camera_get_view_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_height.htm)

<a id="p-1c45621aa504"></a>

## camera_get_view_mat

Эта функция возвращает матрицу просмотра данной камеры.

[Сигнатура и параметры camera_get_view_mat](../API/Cameras_And_Display.md#camera_get_view_mat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_mat.htm)

<a id="p-21f62f676d56"></a>

## camera_get_view_speed_x

Эта функция может использоваться для извлечения скорости движения данной камеры по оси x (горизонтальное движение), которая может быть установлена в свойствах комнат (см. камеры и випорты) или через функцию camera_set_view_speed. Возвратное значение будет в пикселях на рамку игры.

[Сигнатура и параметры camera_get_view_speed_x](../API/Cameras_And_Display.md#camera_get_view_speed_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_x.htm)

<a id="p-7e0f373db87c"></a>

## camera_get_view_speed_y

Эта функция может использоваться для извлечения скорости движения данной камеры по оси y (вертикальное движение), которая может быть установлена в свойствах комнат (см. камеры и випорты) или через функцию camera_set_view_speed. Возвратное значение будет в пикселях на рамку игры.

[Сигнатура и параметры camera_get_view_speed_y](../API/Cameras_And_Display.md#camera_get_view_speed_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_speed_y.htm)

<a id="p-2c4527bbd604"></a>

## camera_get_view_target

Функция служит для извлечения следующей цели данной камеры, которая может быть установлена в свойствах комнат (см. камеры и виупорты) или с camera_set_view_target. При отсутствии поставленной цели обратным значением может быть объект-ассоциация, объект-объект или -1.

[Сигнатура и параметры camera_get_view_target](../API/Cameras_And_Display.md#camera_get_view_target)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_target.htm)

<a id="p-42c3b1e11f18"></a>

## camera_get_view_width

Эта функция может использоваться для извлечения ширины (в пикселях) данного вида камеры.

[Сигнатура и параметры camera_get_view_width](../API/Cameras_And_Display.md#camera_get_view_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_width.htm)

<a id="p-dacfe13d1993"></a>

## camera_get_view_x

Эта функция может использоваться для извлечения x положения обзора для данной камеры.

[Сигнатура и параметры camera_get_view_x](../API/Cameras_And_Display.md#camera_get_view_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_x.htm)

<a id="p-10e7afef5787"></a>

## camera_get_view_y

Эта функция может использоваться для извлечения позиции y вида для данной камеры.

[Сигнатура и параметры camera_get_view_y](../API/Cameras_And_Display.md#camera_get_view_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_get_view_y.htm)

<a id="p-f88c42264a87"></a>

## camera_set_begin_script

Эта функция может использоваться для установки функции, которая будет названа в начале каждой игровой рамки, которую камера отведена к видимому и активному порталу просмотра.

[Сигнатура и параметры camera_set_begin_script](../API/Cameras_And_Display.md#camera_set_begin_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_begin_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_begin_script.htm)

<a id="p-dcf2e008a2f3"></a>

## camera_set_default

Функция служит для установки камеры по умолчанию, чтобы использовать заказную камеру, которую вы ранее создали с помощью одной из функций camera_create.

[Сигнатура и параметры camera_set_default](../API/Cameras_And_Display.md#camera_set_default)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_default.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_default.htm)

<a id="p-69394aaacc92"></a>

## camera_set_end_script

Эта функция может использоваться для установки функции, которая будет названа в конце каждой игровой рамки, которую камера отведена к видеому и активному порталу просмотра, после того как все для этой камеры просмотра было переведено.

[Сигнатура и параметры camera_set_end_script](../API/Cameras_And_Display.md#camera_set_end_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_end_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_end_script.htm)

<a id="p-39e9ff3c6d3b"></a>

## camera_set_proj_mat

Эта функция будет устанавливать матрицу проекции для данной камеры. Вы даете уникальное идентификационное значение камеры (в ответ на различные camera_create функции) и матрицу проекции, которая будет применяться.

[Сигнатура и параметры camera_set_proj_mat](../API/Cameras_And_Display.md#camera_set_proj_mat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_proj_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_proj_mat.htm)

<a id="p-c58d330d600b"></a>

## camera_set_update_script

Эта функция может использоваться для установки функции, которая будет называться каждой игровой рамой, которую камера отведена к видимому и активному порталу просмотра.

[Сигнатура и параметры camera_set_update_script](../API/Cameras_And_Display.md#camera_set_update_script)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_update_script.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_update_script.htm)

<a id="p-d6080790abc0"></a>

## camera_set_view_angle

Вы можете использовать эту функцию для обновления угла камеры обзора внутри комнаты. Вы даете уникальное идентификационное значение камеры (в ответ на различные функции camera_create) и затем показываете угол, к которому вы хотите установить вид камеры.

[Сигнатура и параметры camera_set_view_angle](../API/Cameras_And_Display.md#camera_set_view_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_angle.htm)

<a id="p-10a2011eb93e"></a>

## camera_set_view_border

Вы можете использовать эту функцию, чтобы установить размер камеры в комнате.

[Сигнатура и параметры camera_set_view_border](../API/Cameras_And_Display.md#camera_set_view_border)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_border.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_border.htm)

<a id="p-c3f368d66ac5"></a>

## camera_set_view_mat

Эта функция устанавливает матрицу просмотра для данной камеры. Вы даете уникальное идентификационное значение камеры (в ответ на различные camera_create функции) и матрицу просмотра, которая будет применяться.

[Сигнатура и параметры camera_set_view_mat](../API/Cameras_And_Display.md#camera_set_view_mat)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_mat.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_mat.htm)

<a id="p-fb73af1e5998"></a>

## camera_set_view_pos

Вы можете использовать эту функцию для обновления положения видеокамеры в комнате. Вы даете уникальное идентификационное значение камеры (в ответ на различные camera_create функции) и затем предоставляете x и y позиции для установки камеры.

[Сигнатура и параметры camera_set_view_pos](../API/Cameras_And_Display.md#camera_set_view_pos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_pos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_pos.htm)

<a id="p-ab3704ea0819"></a>

## camera_set_view_size

Эту функцию можно использовать для обновления размера данной камеры, прикрепленной к виду в комнате.

[Сигнатура и параметры camera_set_view_size](../API/Cameras_And_Display.md#camera_set_view_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_size.htm)

<a id="p-bb1312a21698"></a>

## camera_set_view_speed

Вы можете использовать эту функцию для обновления скорости камеры в комнате, когда выслеживается объект. Это скорость, которую камера двигается в момент, когда объект-объект находится за пределами буферной зоны.

[Сигнатура и параметры camera_set_view_speed](../API/Cameras_And_Display.md#camera_set_view_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_speed.htm)

<a id="p-d95b034706cc"></a>

## camera_set_view_target

Вы можете использовать эту функцию, чтобы установить цель камеры в комнате. Смотрите: камеры и виупорты

[Сигнатура и параметры camera_set_view_target](../API/Cameras_And_Display.md#camera_set_view_target)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_target.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/camera_set_view_target.htm)

<a id="p-bf3ddcdf0af0"></a>

## sphere_is_visible

Эта функция возвращается, если сфера в положении (x, y, z) с указанным радиусом видима в текущем виде фрустум.

[Сигнатура и параметры sphere_is_visible](../API/Cameras_And_Display.md#sphere_is_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/sphere_is_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/sphere_is_visible.htm)

<a id="p-d8994790cf87"></a>

## view_camera

Этот массив содержит уникальный идентификатор камеры, присвоенный данному смотровому порту, и может быть установлен на новую камеру или считывается, чтобы получить текущую камеру, возвращая -1, если камера не установлена. Вы можете иметь до 8 смотровых порталов, действующих в комнате (доказательства 0-7), и вы можете присвоить камеру любой из них, просто установив эту переменную к идентификационному значению камеры (как вернули функции camera_create или camera_create_view).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_camera.htm)

<a id="p-b771bf666f0b"></a>

## view_current

Эта переменная содержит индекс текущего просмотрового портала или 0 вне обычного Draw события.

Значение изменится во время Draw события, когда у вас будут различные взгляды, поскольку для каждого просмотрового портала один раз подряд требуется Draw событие.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_current.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_current.htm)

<a id="p-c465c24ece7a"></a>

## view_enabled

Эта переменная контролирует, включены ли в комнате какие-либо видимые в ней смотровые порталы. Если вы установили смотровые порты для видимости и затем отключили эту опцию, то всю комнату притягивают к экрану, размер которого увеличен, а не к различным камерам, которые прослушиваются через смотровые патрубки.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_enabled.htm)

<a id="p-7c71919b5bda"></a>

## view_get_camera

Эта функция может использоваться для извлечения уникального идентификационного значения камеры, выделенной данному смотровому порталу (от 0 до 7).

[Сигнатура и параметры view_get_camera](../API/Cameras_And_Display.md#view_get_camera)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_camera.htm)

<a id="p-d1109e4c5aac"></a>

## view_get_hport

Эта функция может использоваться для извлечения высоты данного смотрового портала.

[Сигнатура и параметры view_get_hport](../API/Cameras_And_Display.md#view_get_hport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_hport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_hport.htm)

<a id="p-9f4367408062"></a>

## view_get_surface_id

Эта функция может использоваться для извлечения уникального идентификационного значения поверхности, отведенной данному смотровому порту.

[Сигнатура и параметры view_get_surface_id](../API/Cameras_And_Display.md#view_get_surface_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_surface_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_surface_id.htm)

<a id="p-a529bb30db2e"></a>

## view_get_visible

Функция служит для проверки видимости данного смотрового портала. Функция возвращает true, если он виден, false, если нет.

[Сигнатура и параметры view_get_visible](../API/Cameras_And_Display.md#view_get_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_visible.htm)

<a id="p-202515982684"></a>

## view_get_wport

Эта функция возвращает ширину данного смотрового портала.

[Сигнатура и параметры view_get_wport](../API/Cameras_And_Display.md#view_get_wport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_wport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_wport.htm)

<a id="p-a6abff46e4b3"></a>

## view_get_xport

Эта функция возвращает x позицию данного просмотрового портала.

[Сигнатура и параметры view_get_xport](../API/Cameras_And_Display.md#view_get_xport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_xport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_xport.htm)

<a id="p-38a111413349"></a>

## view_get_yport

Эта функция возвращает положение y данного просмотрового портала.

[Сигнатура и параметры view_get_yport](../API/Cameras_And_Display.md#view_get_yport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_yport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_get_yport.htm)

<a id="p-e37c7fca6fb6"></a>

## view_hport

Эта переменная может использоваться для получения или установки высоты указанного портала. Высота просмотра (или комбинированных портов, если более чем один активен) определяет высоту окна игры или фонового холста в начале игры, так что изменение этого значения после начала игры не окажет заметного влияния на размер окна игры, если только не вызовет функцию window_set_size.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_hport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_hport.htm)

<a id="p-75efaecec902"></a>

## view_set_camera

Эта функция отбирает указанную камеру к данному смотровому порту.

[Сигнатура и параметры view_set_camera](../API/Cameras_And_Display.md#view_set_camera)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_camera.htm)

<a id="p-f197760eb0d9"></a>

## view_set_hport

Эта функция определяет высоту данного смотрового портала. Вы даете индекс просмотра (от 0 до 7) и новую высоту для использования.

[Сигнатура и параметры view_set_hport](../API/Cameras_And_Display.md#view_set_hport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_hport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_hport.htm)

<a id="p-436e6c1b6d16"></a>

## view_set_surface_id

Эта функция определяет поверхность для того, чтобы нарисовать содержимое данного смотрового портала.

[Сигнатура и параметры view_set_surface_id](../API/Cameras_And_Display.md#view_set_surface_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_surface_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_surface_id.htm)

<a id="p-4ef89997b26c"></a>

## view_set_visible

Эта функция определяет видимость данного смотрового портала. Эта функция использует индекс просмотра (от 0 до 7) и булеан true, если он виден, и false, если нет.

[Сигнатура и параметры view_set_visible](../API/Cameras_And_Display.md#view_set_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_visible.htm)

<a id="p-39a28365a03b"></a>

## view_set_wport

Эта функция определяет ширину данного смотрового портала. Вы даете индекс просмотра (от 0 до 7) и новую ширину для использования.

[Сигнатура и параметры view_set_wport](../API/Cameras_And_Display.md#view_set_wport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_wport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_wport.htm)

<a id="p-315bb2d010ac"></a>

## view_set_xport

Эта функция устанавливает x положение данного просмотрового портала. Вы даете индекс просмотра (от 0 до 7) и новое положение для его размещения.

[Сигнатура и параметры view_set_xport](../API/Cameras_And_Display.md#view_set_xport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_xport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_xport.htm)

<a id="p-652df0b3b6b8"></a>

## view_set_yport

Эта функция определяет положение y данного просмотрового портала. Вы даете индекс просмотра (от 0 до 7) и новое положение для его размещения.

[Сигнатура и параметры view_set_yport](../API/Cameras_And_Display.md#view_set_yport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_yport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_set_yport.htm)

<a id="p-7721c4228773"></a>

## view_surface_id

С этой переменной вы можете установить содержимое данного смотрового портала для рисования на поверхность или получить ссылку на текущую поверхность, если она была отнесена к смотровому порту. При работе с поверхностями часто требуется, чтобы вы запечатлели всю видимую область экрана на поверхности, и поэтому вы отослали ее на смотровой порт с помощью этой переменной.

Разделы страницы — Extended Example.

Вы также можете прочитать эту переменную, чтобы получить поверхность, которая была отнесена к выбранному виду, или она возвратит неверный идентификатор (-1), если эта поверхность не была выделена, и, как правило, поверхность, используемая для этой функции, должна быть размером самой камеры обзора (а не портала).

Заметьте, что вы также можете установить обзор на поверхность с помощью функции view_set_surface_id.

В этом расширенном примере мы создадим поверхность и назначим ее для просмотра [0], так что она запечатлеет вид камеры, установленный для этого обзорного портала, а затем нарисуем это на экране в Draw GUI событии.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_surface_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_surface_id.htm)

<a id="p-4bee8c0852e3"></a>

## view_visible

Эта переменная может быть использована для определения того, видна ли в настоящее время та или иная особенность. Вы также можете установить эту переменную для эффективного включения "включено" или "отключено", установив значение true (видимо) или false (невидимо).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_visible.htm)

<a id="p-a3b8ca28c3f1"></a>

## view_wport

Эта переменная может использоваться для получения или установления ширины указанного портала. Ширина просмотра (или комбинированные порты, если более чем один активен) определяет ширину окна игры или фонового холста в начале игры, поэтому изменение этого значения после начала игры не окажет заметного влияния на размер окна игры, если только не вызовет функцию window_set_size.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_wport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_wport.htm)

<a id="p-355daf47b411"></a>

## view_xport

С помощью этого встроенного массива вы можете получить или установить x положение данного просмотрового портала. Вид — это область на экране, где отображается вид, и вы можете иметь до 8 активированных в любой момент времени (этот массив представляет собой значения от 0 до 7 включительно для 8 портов).

Если у вас есть только один порт для просмотра, то значение x или y для просмотра может иметь некоторые интересные эффекты, но обычно не является практичным (см. изображение ниже), и поэтому лучше сохранить положение x и y как (0, 0).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_xport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_xport.htm)

<a id="p-e5be8c83ee6c"></a>

## view_yport

С помощью этого встроенного массива вы можете получить или установить положение y данного просмотрового портала. Вид — это область на экране, где отображается вид, и вы можете иметь до 8 активных в любой момент времени (этот массив представляет собой значения от 0 до 7 включительно для 8 просмотров).

Если у вас есть только один порт для просмотра, то значение x или y для просмотра может иметь некоторые интересные эффекты, но обычно не является практичным (см. изображение ниже), и поэтому лучше сохранить положение x и y как (0, 0).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_yport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/Cameras_And_Viewports/view_yport.htm)

<a id="p-57237addf3d5"></a>

## The Game Window

Игра, которую вы создаете, происходит в окне (даже когда полностью экран) и это окно имеет ряд свойств, таких как положение, размер, полноэкран и т.д. Эти детали обычно устанавливаются автоматически на основе размера комнаты и просмотров, выделенных в сочетании с настройками из Game Options для целевой платформы, но вы можете изменить их во время игры с использованием функций, перечисленных на этой странице.

Разделы страницы — Function Reference, Window Info, Mouse &amp; Cursor, Mouse Lock, Drawing, Border &amp; Caption, Dimensions &amp; Position.

Ниже приводится изображение, иллюстрирующее связь и взаимодействие некоторых общих функций окна:

ПРИМЕЧАНИЕ Эти функции касаются только окон, Убунту, макоза, GX.games и HTML5 и могут не работать ни с каким другим устройством.

Несмотря на то, что цель GX.games работает в браузере, значения window_get_width() и window_get_height() будут такими же, как browser_width и browser_height соответственно.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/The_Game_Window.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/The_Game_Window.htm)

<a id="p-160ef88db8db"></a>

## window_center

С помощью функции можно сфокусировать окно игры в дисплее, когда целевой модуль Windows, Ubuntu (Linux) или macos, или вы можете связать его в браузере, если целевой модуль HTML5. Эта функция не влияет на любое другое устройство.

[Сигнатура и параметры window_center](../API/Cameras_And_Display.md#window_center)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_center.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_center.htm)

<a id="p-10a8956c6dd9"></a>

## window_device

Эта функция возвращает текущий указатель устройства d3d, который вы можете (например) передать DLL или Dilib на Windows и MacoS.

[Сигнатура и параметры window_device](../API/Cameras_And_Display.md#window_device)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_device.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_device.htm)

<a id="p-fa370c35b2fa"></a>

## window_enable_borderless_fullscreen

Эта функция позволяет использовать полное окно без экрана, когда называется window_set_fullscreen, или комбинация ключей Alt + Enter используется для переключения на полный экран.

[Сигнатура и параметры window_enable_borderless_fullscreen](../API/Cameras_And_Display.md#window_enable_borderless_fullscreen)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_enable_borderless_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_enable_borderless_fullscreen.htm)

<a id="p-04921c0ecaba"></a>

## window_get_borderless_fullscreen

Эта функция возвращает, включено ли окно без границ для режима полного экрана или нет.

[Сигнатура и параметры window_get_borderless_fullscreen](../API/Cameras_And_Display.md#window_get_borderless_fullscreen)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_borderless_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_borderless_fullscreen.htm)

<a id="p-6056d6c16812"></a>

## window_get_caption

Эта функция возвращает заголовок окна (это текст, который появляется на верхней части окна рядом с его значками).

[Сигнатура и параметры window_get_caption](../API/Cameras_And_Display.md#window_get_caption)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_caption.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_caption.htm)

<a id="p-d2199c95f389"></a>

## window_get_colour

Эта функция возвращает фоновый цвет окна игры.

[Сигнатура и параметры window_get_colour](../API/Cameras_And_Display.md#window_get_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_colour.htm)

<a id="p-66b8c955ce81"></a>

## window_get_cursor

С помощью функции можно получить текущий курсор, используемый в окне игры, с обратным значением, которое является любой из перечисленных ниже констант (для установки используемого курсора вы можете использовать функцию window_set_cursor(), которая также принимает эти константы):

[Сигнатура и параметры window_get_cursor](../API/Cameras_And_Display.md#window_get_cursor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_cursor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_cursor.htm)

<a id="p-cd075b12e7cb"></a>

## window_get_fullscreen

Эта функция возвращает, находится ли окно игры в режиме полного экрана (правда) или нет (ложно).

[Сигнатура и параметры window_get_fullscreen](../API/Cameras_And_Display.md#window_get_fullscreen)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_fullscreen.htm)

<a id="p-1a92d85efa04"></a>

## window_get_height

С помощью функции можно получить текущую высоту (в пикселях) окна игры.

[Сигнатура и параметры window_get_height](../API/Cameras_And_Display.md#window_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_height.htm)

<a id="p-8e56b400e7fc"></a>

## window_get_showborder

Эта функция получает, показана ли игра в безграничном окне.

[Сигнатура и параметры window_get_showborder](../API/Cameras_And_Display.md#window_get_showborder)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_showborder.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_showborder.htm)

<a id="p-e3e5b2cd97c4"></a>

## window_get_visible_rects

С помощью функции можно найти на каждой из прилагаемых дисплеев перекрывающуюся область прямоугольника, определенную (x1,y1) - (x2,y2).

[Сигнатура и параметры window_get_visible_rects](../API/Cameras_And_Display.md#window_get_visible_rects)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_visible_rects.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_visible_rects.htm)

<a id="p-5eb1a5d128a3"></a>

## window_get_width

С помощью функции можно получить текущую ширину (в пикселях) окна игры.

[Сигнатура и параметры window_get_width](../API/Cameras_And_Display.md#window_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_width.htm)

<a id="p-f80663132a9c"></a>

## window_get_x

С помощью функции можно получить x положение (в пикселях) в браузере, если это игра HTML5 или дисплей, если это Windows, Ubuntu (Linux) или macos.

[Сигнатура и параметры window_get_x](../API/Cameras_And_Display.md#window_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_x.htm)

<a id="p-fe17ba5099f5"></a>

## window_get_y

С помощью функции можно получить Y положение (в пикселях) в браузере, если это игра HTML5 или дисплей, если это Windows, Ubuntu (Linux) или macos.

[Сигнатура и параметры window_get_y](../API/Cameras_And_Display.md#window_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_get_y.htm)

<a id="p-df1fed766bb1"></a>

## window_handle

С помощью функции можно получить внутреннее значение ID Windows (HWND, указатель).

[Сигнатура и параметры window_handle](../API/Cameras_And_Display.md#window_handle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_handle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_handle.htm)

<a id="p-f6c1804c86ce"></a>

## window_has_focus

С помощью функции можно осмотреть состояние окна (или вкладки) и если она потеряет фокус, функция возвратит false, в противном случае она вернется true. В большинстве случаев вы можете просто использовать функцию os_is_paused для проверки этого, но в некоторых очень специфических случаях (например, игры на Chrome Apps), эта функция не будет приводить в действие, и в этом случае вы должны использовать эту функцию вместо нее.

[Сигнатура и параметры window_has_focus](../API/Cameras_And_Display.md#window_has_focus)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_has_focus.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_has_focus.htm)

<a id="p-e97b168aaa92"></a>

## window_minimise

Эта функция сводит к минимуму окно игры. Вы можете восстановить его с помощью window_restore.

[Сигнатура и параметры window_minimise](../API/Cameras_And_Display.md#window_minimise)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_minimise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_minimise.htm)

<a id="p-cf7bc0df74db"></a>

## window_mouse_get_delta_x

Эта функция возвращает X-дельфат движения курсора мыши.

[Сигнатура и параметры window_mouse_get_delta_x](../API/Cameras_And_Display.md#window_mouse_get_delta_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_x.htm)

<a id="p-af6deaaeabcf"></a>

## window_mouse_get_delta_y

Эта функция возвращает Y-дельфат движения курсора мыши.

[Сигнатура и параметры window_mouse_get_delta_y](../API/Cameras_And_Display.md#window_mouse_get_delta_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_delta_y.htm)

<a id="p-6165b1abc490"></a>

## window_mouse_get_locked

Эта функция возвращается, если мышь заперта (true) или нет (false).

[Сигнатура и параметры window_mouse_get_locked](../API/Cameras_And_Display.md#window_mouse_get_locked)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_locked.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_locked.htm)

<a id="p-d5918b602e38"></a>

## window_mouse_get_x

С этой функцией можно получить x курсора мыши (в пикселях) в браузере, если это игра HTML5 или в окно игры, если это Windows, Ubuntu (Linux) или Macos.

[Сигнатура и параметры window_mouse_get_x](../API/Cameras_And_Display.md#window_mouse_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_x.htm)

<a id="p-e188b562e5a3"></a>

## window_mouse_get_y

С помощью функции можно получить Y курсора мыши (в пикселях) в браузере, если это игра HTML5 или в окно игры, если это Windows, Ubuntu (Linux) или Macos.

[Сигнатура и параметры window_mouse_get_y](../API/Cameras_And_Display.md#window_mouse_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_get_y.htm)

<a id="p-4b3cca6bbeda"></a>

## window_mouse_set

С помощью функции можно изменить или установить положение мыши в окне игры. Функция будет работать только в то время, когда игра фокусируется и с помощью альт + вкладки будет открывать мышь.

[Сигнатура и параметры window_mouse_set](../API/Cameras_And_Display.md#window_mouse_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set.htm)

<a id="p-d634b108419a"></a>

## window_mouse_set_locked

Эта функция запирает курсор мыши в окне и делает его невидимым.

[Сигнатура и параметры window_mouse_set_locked](../API/Cameras_And_Display.md#window_mouse_set_locked)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set_locked.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_mouse_set_locked.htm)

<a id="p-cad7d4bfbc7a"></a>

## window_post_message

Эта функция предназначена для цели GX.games и используется для отправки сообщения на окно хост-компьютера, содержащее игру. Она принимает строку, которая отправляется на сервер iframe.

[Сигнатура и параметры window_post_message](../API/Cameras_And_Display.md#window_post_message)

Разделы страницы — Host Webpage, Async System event.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_post_message.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_post_message.htm)

<a id="p-d6af815bb09c"></a>

## window_restore

Эта функция восстанавливает окно игры, которое могло быть сведено к минимуму пользователем или с помощью функции window_minimise.

[Сигнатура и параметры window_restore](../API/Cameras_And_Display.md#window_restore)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_restore.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_restore.htm)

<a id="p-34cf9a3a26b3"></a>

## window_set_caption

С помощью функции можно изменить или установить подзаголовок окон для комнаты, в которой вы сейчас находитсяе.

[Сигнатура и параметры window_set_caption](../API/Cameras_And_Display.md#window_set_caption)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_caption.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_caption.htm)

<a id="p-8351fe23d3c8"></a>

## window_set_colour

Эта функция определяет фоновый цвет окна игры.

[Сигнатура и параметры window_set_colour](../API/Cameras_And_Display.md#window_set_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_colour.htm)

<a id="p-df004eed76e9"></a>

## window_set_cursor

С помощью функции можно установить курсор для окна игры на любую из перечисленных ниже констант (для поиска используемого курсора вы можете использовать функцию window_get_cursor(), которая также возвратит одну из этих констант):

[Сигнатура и параметры window_set_cursor](../API/Cameras_And_Display.md#window_set_cursor)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_cursor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_cursor.htm)

<a id="p-739820c3c951"></a>

## window_set_fullscreen

Эта функция устанавливает окно игры как полное экран (правда) или нет (ложно).

[Сигнатура и параметры window_set_fullscreen](../API/Cameras_And_Display.md#window_set_fullscreen)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_fullscreen.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_fullscreen.htm)

<a id="p-dcd1e61f5889"></a>

## window_set_max_height

Функция служит для определения максимальной высоты окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры на любой размер, какой пожелаете, однако с помощью этой функции вы можете ограничить максимальную высоту до указанного размера.

[Сигнатура и параметры window_set_max_height](../API/Cameras_And_Display.md#window_set_max_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_height.htm)

<a id="p-70717560e361"></a>

## window_set_max_width

Функция служит для определения максимальной ширины окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры на любой размер, какой пожелаете, однако с помощью этой функции вы можете ограничить максимальную ширину до указанного размера.

[Сигнатура и параметры window_set_max_width](../API/Cameras_And_Display.md#window_set_max_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_max_width.htm)

<a id="p-f64f29798002"></a>

## window_set_min_height

Функция служит для установления минимальной высоты окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры на любой размер, какой пожелаете, однако с помощью этой функции вы можете ограничить минимальную высоту до размера, который вы определяете.

[Сигнатура и параметры window_set_min_height](../API/Cameras_And_Display.md#window_set_min_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_height.htm)

<a id="p-4674fea9d1be"></a>

## window_set_min_width

Функция служит для установления минимальной ширины окна для игры. Если вы позволите изменить размер окна в опции Игры для целевой платформы, то игрок может переоформить окно игры на любой размер, какой пожелаете, однако с помощью этой функции вы можете ограничить минимальную ширину до указанного размера.

[Сигнатура и параметры window_set_min_width](../API/Cameras_And_Display.md#window_set_min_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_min_width.htm)

<a id="p-a19a09bf88a9"></a>

## window_set_position

С помощью функции можно установить окно игры в конкретное положение в дисплее (на macos, Ubuntu и Windows) или в браузере (HTML5).

[Сигнатура и параметры window_set_position](../API/Cameras_And_Display.md#window_set_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_position.htm)

<a id="p-0d33e01b9d27"></a>

## window_set_rectangle

С помощью функции можно установить положение окна игры в браузере (HTML5) или дисплее (Windows, Ubuntu (Linux) или macOS) и установить также масштаб окна. Дополнительная информация о положении и размере окна см. в пунктах window_set_position() и window_set_size().

[Сигнатура и параметры window_set_rectangle](../API/Cameras_And_Display.md#window_set_rectangle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_rectangle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_rectangle.htm)

<a id="p-c8555ada3592"></a>

## window_set_showborder

Эта функция определяет, показана ли игра в безграничном окне.

[Сигнатура и параметры window_set_showborder](../API/Cameras_And_Display.md#window_set_showborder)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_showborder.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_showborder.htm)

<a id="p-7c9ca9becdd3"></a>

## window_set_size

С помощью функции можно изменить размер окна игры. На настольных платформах это обычно относится к клиенту окна, исключая строку заголовка и границы:

[Сигнатура и параметры window_set_size](../API/Cameras_And_Display.md#window_set_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_set_size.htm)

<a id="p-f94de93b2d04"></a>

## window_view_mouse_get_x

Эта функция возвращает положение мыши x относительно выбранного вида.

[Сигнатура и параметры window_view_mouse_get_x](../API/Cameras_And_Display.md#window_view_mouse_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_x.htm)

<a id="p-adf53dde5b1b"></a>

## window_view_mouse_get_y

Эта функция возвращает положение мыши y относительно выбранного вида.

[Сигнатура и параметры window_view_mouse_get_y](../API/Cameras_And_Display.md#window_view_mouse_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_view_mouse_get_y.htm)

<a id="p-c8a3620b3bbf"></a>

## window_views_mouse_get_x

Эта функция возвращает координату x мыши по отношению ко всем активным просмотрам и возвращает одинаковое значение mouse_x.

[Сигнатура и параметры window_views_mouse_get_x](../API/Cameras_And_Display.md#window_views_mouse_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_x.htm)

<a id="p-eac46e56f7f3"></a>

## window_views_mouse_get_y

Эта функция возвращает y-координат мыши в отношении всех активных просмотров и возвращает одно и то же значение mouse_y.

[Сигнатура и параметры window_views_mouse_get_y](../API/Cameras_And_Display.md#window_views_mouse_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/The_Game_Window/window_views_mouse_get_y.htm)

<a id="p-0ded25cf582c"></a>

## display_get_dpi_x

Эта функция получает ДОИ устройства дисплея вдоль оси x (это значение также зависит от ориентации устройства).

[Сигнатура и параметры display_get_dpi_x](../API/Cameras_And_Display.md#display_get_dpi_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_x.htm)

<a id="p-c0b038cdfa3e"></a>

## display_get_dpi_y

Эта функция получает ДОИ устройства дисплея по оси y (это значение также зависит от ориентации устройства).

[Сигнатура и параметры display_get_dpi_y](../API/Cameras_And_Display.md#display_get_dpi_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_dpi_y.htm)

<a id="p-845521125714"></a>

## display_get_frequency

Эта функция возвращает частоту (или скорость обновления) дисплея, на котором играет игра. Она возвращает реальное значение как рам-в-секунду, так что, например, если ваш монитор равен 60hz вы получите 60, если он работает на 144hz, то вы получите 144 и так далее.

[Сигнатура и параметры display_get_frequency](../API/Cameras_And_Display.md#display_get_frequency)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_frequency.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_frequency.htm)

<a id="p-a0e1c94b346a"></a>

## display_get_gui_height

Эта функция получает высоту (в пикселях) GUI, используемую в Draw GUI события.

[Сигнатура и параметры display_get_gui_height](../API/Cameras_And_Display.md#display_get_gui_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_height.htm)

<a id="p-25d24545f315"></a>

## display_get_gui_width

Эта функция получает ширину (в пикселях) GUI, используемую в Draw GUI события.

[Сигнатура и параметры display_get_gui_width](../API/Cameras_And_Display.md#display_get_gui_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_gui_width.htm)

<a id="p-1256f8291d34"></a>

## display_get_height

Эта функция возвращает высоту дисплея (в пикселях). Обратите внимание, что на цели HTML5 это значение представляет собой высоту окна браузера, а не физический размер дисплея.

[Сигнатура и параметры display_get_height](../API/Cameras_And_Display.md#display_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_height.htm)

<a id="p-86b77a2dae92"></a>

## display_get_orientation

Эта функция возвращает одну из четырёх констант GameMaker должна сказать вам, находится ли устройство, осуществляющее игру, в пейзаже или портретном режиме (см. таблицу ниже).

[Сигнатура и параметры display_get_orientation](../API/Cameras_And_Display.md#display_get_orientation)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_orientation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_orientation.htm)

<a id="p-9879f8ef1570"></a>

## display_get_sleep_margin

Функция служит для получения текущего значения сна, используемого для воспроизведения времени игры, и возвратит миллисекундное значение. Дополнительная информация о времени показа, см. display_set_timing_method.

[Сигнатура и параметры display_get_sleep_margin](../API/Cameras_And_Display.md#display_get_sleep_margin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_sleep_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_sleep_margin.htm)

<a id="p-edfe74d672dc"></a>

## display_get_timing_method

Эта функция возвращает метод времени, используемый для воспроизведения игры.

[Сигнатура и параметры display_get_timing_method](../API/Cameras_And_Display.md#display_get_timing_method)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_timing_method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_timing_method.htm)

<a id="p-44a8c55b5154"></a>

## display_get_width

Эта функция возвращает ширину дисплея (в пикселях). Обратите внимание, что на цели HTML5 это значение представляет собой ширину окна браузера, а не физический размер дисплея.

[Сигнатура и параметры display_get_width](../API/Cameras_And_Display.md#display_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_get_width.htm)

<a id="p-33cb8b356f79"></a>

## display_mouse_get_x

Эта функция возвращает мышь x положение внутри экрана. Следует отметить, что эта функция работает правильно только в случае использования на Windows и мишенях macos.

[Сигнатура и параметры display_mouse_get_x](../API/Cameras_And_Display.md#display_mouse_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_x.htm)

<a id="p-8747dabd3860"></a>

## display_mouse_get_y

Эта функция возвращает положение мыши y внутри экрана. Следует отметить, что эта функция работает правильно только в случае использования в Windows и мишенях macos.

[Сигнатура и параметры display_mouse_get_y](../API/Cameras_And_Display.md#display_mouse_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_get_y.htm)

<a id="p-c56264023015"></a>

## display_mouse_set

С помощью функции можно изменить или установить положение мыши в дисплее игры. Функция будет работать только в то время, когда игра фокусируется и использование ALT + Tab откроет мышь.

[Сигнатура и параметры display_mouse_set](../API/Cameras_And_Display.md#display_mouse_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_mouse_set.htm)

<a id="p-e45638bf56f1"></a>

## display_reset

Эта функция перенастраивает настройки дисплея на те, которые были установлены при начале игры, и позволяет вам изменить текущий уровень использования полного экрана противолевых параметров и использовать вертикальную синхронизацию.

[Сигнатура и параметры display_reset](../API/Cameras_And_Display.md#display_reset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_reset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_reset.htm)

<a id="p-33293ac52966"></a>

## display_set_gui_maximise

Эта функция определяет разрешение слоя GUI по размеру окна с факультативными параметрами масштабирования и смещения.

[Сигнатура и параметры display_set_gui_maximise](../API/Cameras_And_Display.md#display_set_gui_maximise)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_maximise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_maximise.htm)

<a id="p-8db41c901251"></a>

## display_set_gui_size

Эта функция определяет размер слоя GUI, где нарисовано содержимое Draw GUI события и любого слоя UI. Слой GUI растянут, чтобы соответствовать размеру окна игры независимо от разрешения.

[Сигнатура и параметры display_set_gui_size](../API/Cameras_And_Display.md#display_set_gui_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_gui_size.htm)

<a id="p-b3585dc27586"></a>

## display_set_sleep_margin

Эта функция может использоваться для определения значения сна, используемого для оформления времени игры, и требует миллисекундного значения. По умолчанию значения являются следующими:

[Сигнатура и параметры display_set_sleep_margin](../API/Cameras_And_Display.md#display_set_sleep_margin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_sleep_margin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_sleep_margin.htm)

<a id="p-95b81f44c60e"></a>

## display_set_timing_method

Эта функция определяет метод времени, который будет использоваться для создания игры.

[Сигнатура и параметры display_set_timing_method](../API/Cameras_And_Display.md#display_set_timing_method)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_timing_method.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_timing_method.htm)

<a id="p-ba630e79ccf1"></a>

## display_set_ui_visibility

Эта функция может использоваться для показа или сокрытия системы UI только на Android и iOS.

[Сигнатура и параметры display_set_ui_visibility](../API/Cameras_And_Display.md#display_set_ui_visibility)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_ui_visibility.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/display_set_ui_visibility.htm)

<a id="p-251bce5b8885"></a>

## gif_add_surface

Эта функция сохраняет рамку в файле GIF с поверхности.

[Сигнатура и параметры gif_add_surface](../API/Cameras_And_Display.md#gif_add_surface)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_add_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_add_surface.htm)

<a id="p-7116d2b0a63f"></a>

## gif_open

Эта функция создает пустой формат GIF, готовый к добавлению данных.

[Сигнатура и параметры gif_open](../API/Cameras_And_Display.md#gif_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_open.htm)

<a id="p-c380a30ca677"></a>

## gif_save

Эта функция сохраняет анимацию GIF.

[Сигнатура и параметры gif_save](../API/Cameras_And_Display.md#gif_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save.htm)

<a id="p-4131fb52b4b7"></a>

## gif_save_buffer

Эта функция сохраняет анимацию GIF.

[Сигнатура и параметры gif_save_buffer](../API/Cameras_And_Display.md#gif_save_buffer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save_buffer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/gif_save_buffer.htm)

<a id="p-ea71d631f269"></a>

## screen_save

С помощью функции можно сохранить скриншот игры, как она появляется в окне игры.

[Сигнатура и параметры screen_save](../API/Cameras_And_Display.md#screen_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save.htm)

<a id="p-1ac07d161919"></a>

## screen_save_part

С помощью функции можно сохранить скриншот части игры, как она появляется в настоящее время в дисплее игры.

[Сигнатура и параметры screen_save_part](../API/Cameras_And_Display.md#screen_save_part)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save_part.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Cameras_And_Display/screen_save_part.htm)
