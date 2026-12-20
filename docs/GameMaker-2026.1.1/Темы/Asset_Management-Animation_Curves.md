# Asset Management / Animation Curves

[Все разделы](../Темы.md)

<a id="p-fb8fa697be4b"></a>

## Animation Curves

Кривые анимации могут быть установлены в The Asset Browser как активы с помощью редактора кривых анимации, и затем они могут быть использованы в The Sequence Editor для контроля треков в последовательности. Однако, они также могут использоваться в вашем коде для изменения значений во времени в ваших играх на что-либо от эффектов тряска на кнопках, движения, изменения цвета и т.д.

Разделы страницы — Function Reference, General, Channels.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/Animation_Curves.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/Animation_Curves.htm)

<a id="p-0287f8327fde"></a>

## animcurve_channel_evaluate

Эта функция получает значение в определенный момент времени с канала struct.

[Сигнатура и параметры animcurve_channel_evaluate](../API/Asset_Management-Animation_Curves.md#animcurve_channel_evaluate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_evaluate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_evaluate.htm)

<a id="p-b71292997a53"></a>

## animcurve_channel_new

Эта функция создает новый анимационный канал struct.

[Сигнатура и параметры animcurve_channel_new](../API/Asset_Management-Animation_Curves.md#animcurve_channel_new)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| animcurvetype_linear | — | Используется для линейной интерполяции между точками. |
| animcurvetype_catmullrom | — | Используется для плавной интерполяции между точками с использованием интерполяции Catmull-Rom. |
| animcurvetype_bezier | — | Используется для интерполяции между точками Безье. |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_new.htm)

<a id="p-46097f6227bf"></a>

## animcurve_create

Эта функция создает пустую анимационную кривую struct, готовую для того, чтобы вы заполнили данные канала.

[Сигнатура и параметры animcurve_create](../API/Asset_Management-Animation_Curves.md#animcurve_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_create.htm)

<a id="p-10761042e409"></a>

## animcurve_destroy

Эта функция уничтожает анимацию, ранее созданную с функцией animcurve_create.

[Сигнатура и параметры animcurve_destroy](../API/Asset_Management-Animation_Curves.md#animcurve_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_destroy.htm)

<a id="p-2119f34868ea"></a>

## animcurve_exists

Эта функция возвращается, если данный анимационный кривый актив или анимационный кривый кривая существует и является действительным кривым анимации.

[Сигнатура и параметры animcurve_exists](../API/Asset_Management-Animation_Curves.md#animcurve_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_exists.htm)

<a id="p-e72ab5db9a38"></a>

## animcurve_get

Эта функция возвращает struct, содержащий все данные для данной кривой анимации.

[Сигнатура и параметры animcurve_get](../API/Asset_Management-Animation_Curves.md#animcurve_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get.htm)

<a id="p-43255314d4b6"></a>

## animcurve_get_channel

Эта функция возвращает struct, содержащий данные канала для канала, указанного в активе анимации или struct (по возврату на animcurve_get).

[Сигнатура и параметры animcurve_get_channel](../API/Asset_Management-Animation_Curves.md#animcurve_get_channel)

Разделы страницы — 'points' Array.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel.htm)

<a id="p-d55c67e3c427"></a>

## animcurve_get_channel_index

Эта функция возвращает индексное значение для любого канала кривой анимации.

[Сигнатура и параметры animcurve_get_channel_index](../API/Asset_Management-Animation_Curves.md#animcurve_get_channel_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel_index.htm)

<a id="p-4232832531e3"></a>

## animcurve_point_new

Эта функция создает новую точку struct (posx, значение), которая будет добавлена к каналу анимации.

[Сигнатура и параметры animcurve_point_new](../API/Asset_Management-Animation_Curves.md#animcurve_point_new)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_point_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_point_new.htm)
