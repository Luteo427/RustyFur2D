# Asset Management / Rooms

[Все разделы](../Темы.md)

<a id="p-6fa90650bd7a"></a>

## Background Elements

В GameMaker Room Editor вы можете добавить фон в любую комнату с помощью слоев. Как подразумевает название, фоновый слой является просто спринтным элементом изображения, который используется как фон на уровне, расположенном на установленной глубине в комнате, и посредством штабелирования слоев вы можете сделать что-то переворачивающееся или под другим.

Разделы страницы — Function Reference, General, Layer Functions.

Обратите внимание, что если вы хотите установить фоновое положение или фоновую горизонтальную или вертикальную скорость прокручивания, то вам необходимо использовать следующие общие функции слоя:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/Background_Layers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/Background_Layers.htm)

<a id="p-15102612d449"></a>

## layer_background_alpha

Эта функция контролирует альфа (прозрачность) фонового изображения. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), а затем устанавливает значение альфа для использования.

[Сигнатура и параметры layer_background_alpha](../API/Asset_Management-Rooms.md#layer_background_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_alpha.htm)

<a id="p-5612fd68ff0f"></a>

## layer_background_blend

Эта функция контролирует смешивание (или "обманку") фонового изображения, и значение по умолчанию составляет -1 (которое представляет собой константу c_white, которая также может использоваться). Любое другое значение (включая константы внутреннего цвета, такие как c_red или c_aqua) смешивает указанный цвет с оригинальным спринтным изображением.

[Сигнатура и параметры layer_background_blend](../API/Asset_Management-Rooms.md#layer_background_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_blend.htm)

<a id="p-e1ef01f636ef"></a>

## layer_background_create

С помощью функции можно присвоить sprite снимок к слою, который будет использоваться в качестве фона в вашем проекте.

[Сигнатура и параметры layer_background_create](../API/Asset_Management-Rooms.md#layer_background_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_create.htm)

<a id="p-55460756efbb"></a>

## layer_background_destroy

Эта функция уничтожит данный фоновый элемент. Вы подаете фоновой идентификатор (который вы получите, когда создадите фон с помощью layer_background_create() или когда вы используете идентификатор слоя вместе с layer_get_background_id()), и это удаляет его.

[Сигнатура и параметры layer_background_destroy](../API/Asset_Management-Rooms.md#layer_background_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_destroy.htm)

<a id="p-7a1b672d2ecb"></a>

## layer_background_exists

Вы можете использовать эту функцию для проверки и определения наличия фонового элемента на каком-либо данном слое. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности) и идентификатор фонового элемента (который вы получите при создании фонового элемента с использованием layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает либо true, если элемент существует, либо false, если он не существует.

[Сигнатура и параметры layer_background_exists](../API/Asset_Management-Rooms.md#layer_background_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_exists.htm)

<a id="p-ee53da3c14f0"></a>

## layer_background_get_alpha

Функция служит для получения альфа-значения фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает значение между 0 (полностью прозрачным) и 1 (полностью непрозрачным).

[Сигнатура и параметры layer_background_get_alpha](../API/Asset_Management-Rooms.md#layer_background_get_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_alpha.htm)

<a id="p-9df9d544efaa"></a>

## layer_background_get_blend

Функция служит для получения смешанного цвета фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает реальное значение, которое отражает присвоенный цвет.

[Сигнатура и параметры layer_background_get_blend](../API/Asset_Management-Rooms.md#layer_background_get_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_blend.htm)

<a id="p-b2d5c38d93a2"></a>

## layer_background_get_htiled

Функция служит для определения того, что фоновый элемент отделен горизонтально или нет. Вы даете ID фонового элемента (который вы получаете, когда вы создаёте фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает либо true, если элемент в настоящее время опечатан, либо false, если нет.

[Сигнатура и параметры layer_background_get_htiled](../API/Asset_Management-Rooms.md#layer_background_get_htiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_htiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_htiled.htm)

<a id="p-969c366333ad"></a>

## layer_background_get_id

Функция служит для извлечения уникального идентификационного значения фонового элемента на слое. Вы предоставляете идентификатор слоя (который вы получаете, когда используете имя слоя вместе с layer_get_id()), и функция возвращает идентификационное значение, связанное с фоновым элементом слоя.

[Сигнатура и параметры layer_background_get_id](../API/Asset_Management-Rooms.md#layer_background_get_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_id.htm)

<a id="p-7178a16defb0"></a>

## layer_background_get_index

Функция служит для получения текущего значения индекса изображения фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает реальное значение, которое представляет индекс изображения, показанный для спрайта изображения.

[Сигнатура и параметры layer_background_get_index](../API/Asset_Management-Rooms.md#layer_background_get_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_index.htm)

<a id="p-de84679db531"></a>

## layer_background_get_speed

Функция служит для получения текущего значения мультипликатора скорости фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает реальное значение, которое представляет собой умножитель скорости, используемый для анимации изображения спрайта.

[Сигнатура и параметры layer_background_get_speed](../API/Asset_Management-Rooms.md#layer_background_get_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_speed.htm)

<a id="p-68075f9653ce"></a>

## layer_background_get_sprite

Эта функция может использоваться для получения текущего изображения фонового элемента.

[Сигнатура и параметры layer_background_get_sprite](../API/Asset_Management-Rooms.md#layer_background_get_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_sprite.htm)

<a id="p-8137a273b50f"></a>

## layer_background_get_stretch

Функция служит для получения растягивающего состояния изображения фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаёте фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает либо true, если элемент sprite изображения в настоящее время растянут для помещения, либо false, если это не так.

[Сигнатура и параметры layer_background_get_stretch](../API/Asset_Management-Rooms.md#layer_background_get_stretch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_stretch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_stretch.htm)

<a id="p-cec7689d6e8e"></a>

## layer_background_get_visible

Функция служит для получения видимого состояния фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает либо true, если элемент в настоящее время виден, либо false, если он не виден.

[Сигнатура и параметры layer_background_get_visible](../API/Asset_Management-Rooms.md#layer_background_get_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_visible.htm)

<a id="p-da11312fc272"></a>

## layer_background_get_vtiled

Функция служит для определения того, что фоновый элемент потерт вертикально или нет. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает либо true, если элемент в настоящее время покрыт, либо false, если нет.

[Сигнатура и параметры layer_background_get_vtiled](../API/Asset_Management-Rooms.md#layer_background_get_vtiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_vtiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_vtiled.htm)

<a id="p-7ecee90a4114"></a>

## layer_background_get_xscale

Функция служит для получения текущего значения мультипликатора шкалы фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает реальное значение, которое представляет собой умножитель шкалы, используемый для рисунка спрайта.

[Сигнатура и параметры layer_background_get_xscale](../API/Asset_Management-Rooms.md#layer_background_get_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_xscale.htm)

<a id="p-c5095d841d5b"></a>

## layer_background_get_yscale

Функция служит для получения текущего значения мультипликатора шкалы фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и функция возвращает реальное значение, которое представляет собой умножитель шкалы, используемый для рисунка спрайта.

[Сигнатура и параметры layer_background_get_yscale](../API/Asset_Management-Rooms.md#layer_background_get_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_get_yscale.htm)

<a id="p-b6476d2204e0"></a>

## layer_background_htiled

Используя эту функцию, вы можете изменить то, следует ли поместить фоновый элемент на слой горизонтально или нет. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и затем устанавливаете значение покрытий.

[Сигнатура и параметры layer_background_htiled](../API/Asset_Management-Rooms.md#layer_background_htiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_htiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_htiled.htm)

<a id="p-9300768e3e74"></a>

## layer_background_index

Функция служит для установления индекса изображения фонового спрайта, который имеет несколько анимационных систем. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и затем устанавливает индекс изображения для использования.

[Сигнатура и параметры layer_background_index](../API/Asset_Management-Rooms.md#layer_background_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_index.htm)

<a id="p-c3a359d709a5"></a>

## layer_background_speed

Функция служит для определения скорости анимирующего изображения, которое было присвоено фоновому элементу. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), а затем устанавливает скорость анимации.

[Сигнатура и параметры layer_background_speed](../API/Asset_Management-Rooms.md#layer_background_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_speed.htm)

<a id="p-9e68a45a4ff9"></a>

## layer_background_sprite

Используя эту функцию, вы можете установить спрайт фонового элемента. Вы подаете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и затем даете sprite изображение для использования.

[Сигнатура и параметры layer_background_sprite](../API/Asset_Management-Rooms.md#layer_background_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_sprite.htm)

<a id="p-90dfadf1006b"></a>

## layer_background_stretch

Используя эту функцию, вы можете перетащить фоновый элемент для растяжения, чтобы установить комнату или остаться на 1:1. Вы подаете фоновый элемент идентификатор (который вы получаете, когда вы создаёте фоновый элемент с помощью функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и затем ставите растягивающий аргумент на true или false.

[Сигнатура и параметры layer_background_stretch](../API/Asset_Management-Rooms.md#layer_background_stretch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_stretch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_stretch.htm)

<a id="p-1e9c82bce50c"></a>

## layer_background_visible

Используя эту функцию, вы можете переключить на фоновые элементы видимость. Вы подаете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), а затем ставите видимый аргумент на true или false.

[Сигнатура и параметры layer_background_visible](../API/Asset_Management-Rooms.md#layer_background_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_visible.htm)

<a id="p-fafe89176789"></a>

## layer_background_vtiled

Используя эту функцию, вы можете изменить, следует ли по вертикали отклеивать фоновый элемент на слое. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), и затем устанавливаете значение оттенка.

[Сигнатура и параметры layer_background_vtiled](../API/Asset_Management-Rooms.md#layer_background_vtiled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_vtiled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_vtiled.htm)

<a id="p-8692bb3acaa5"></a>

## layer_background_xscale

Функция служит для установления шкалы по оси x фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), а затем устанавливает значение шкалы.

[Сигнатура и параметры layer_background_xscale](../API/Asset_Management-Rooms.md#layer_background_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_xscale.htm)

<a id="p-5545a2f98966"></a>

## layer_background_yscale

Эта функция может использоваться для установления шкалы по оси y фонового элемента. Вы даете ID фонового элемента (который вы получаете, когда вы создаете фоновый элемент с использованием функции layer_background_create() или когда вы используете функцию layer_background_get_id()), а затем устанавливает значение шкалы.

[Сигнатура и параметры layer_background_yscale](../API/Asset_Management-Rooms.md#layer_background_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Background_Layers/layer_background_yscale.htm)

<a id="p-2496775a4dde"></a>

## Filter and Effect Functions

Существуют различные функции ГСМ, которые могут использоваться для создания, модификации и удаления фильтров/эффектов из слоев в пределах комнаты, что позволяет легко регулировать эффекты в реальном времени для создания реалистичных и динамических фильтров/эффектов.

Разделы страницы — Overview, Function List, Modify FX At Runtime, FX Runtime Parameters, Single Layer Mode.

Последний метод (определение фильтра/эффекта в вашем коде) работает только с струн-литерами, прямо указанными в аргументе функции, что означает, что если вы используете переменную или любую логику для определения строки фильтра/эффекта, то компилятор актива не будет обнаруживать это и фильтр/эффект не будет загружен.

Для того чтобы последний метод работал, вы можете просто добавить фильтр по крайней мере в одну комнату в вашем проекте или обеспечить, чтобы fx_create() называется где угодно в вашем проекте с именем фильтра как константа струн (а не переменная).

Для создания и управления "FX Structs" с данными о воздействии используются следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/Filter_Effect_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/Filter_Effect_Functions.htm)

<a id="p-8709821cadb6"></a>

## fx_create

Эта функция используется для создания нового FX Структа для данного типа эффекта, который затем может быть применен к слою.

[Сигнатура и параметры fx_create](../API/Asset_Management-Rooms.md#fx_create)

Разделы страницы — Usage, Function Failures.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_create.htm)

<a id="p-8a96751cb241"></a>

## fx_get_name

Эта функция используется для извлечения имени фильтра/эффекта из его struct. Вы указываете FX struct на считывание (как возвращено из fx_create() или layer_get_fx()), и функция возвращает свое имя как строку.

[Сигнатура и параметры fx_get_name](../API/Asset_Management-Rooms.md#fx_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_name.htm)

<a id="p-f0041e889178"></a>

## fx_get_parameter

Эта функция используется для извлечения значения параметра из FX Struct. Вы указываете FX struct на считывание (как возвращено из fx_create() или layer_get_fx()) и имя параметра как строки, и функция возвращает свое текущее значение.

[Сигнатура и параметры fx_get_parameter](../API/Asset_Management-Rooms.md#fx_get_parameter)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter.htm)

<a id="p-4fdab9f3283d"></a>

## fx_get_parameter_names

Данная функция используется для извлечения названий всех параметров, присутствующих в фильтре/эффекте. Вы указываете FX struct на считывание (как возвращено из fx_create() или layer_get_fx()), и функция возвращает массив, содержащий названия параметров фильтра как строки.

[Сигнатура и параметры fx_get_parameter_names](../API/Asset_Management-Rooms.md#fx_get_parameter_names)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter_names.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameter_names.htm)

<a id="p-d21caf51f3a1"></a>

## fx_get_parameters

Эта функция используется для извлечения struct, содержащего все параметры для данного FX struct. Вы указываете FX struct (как возвращено из fx_create() или layer_get_fx()), и эта функция возвращает struct, содержащий переменные для всех параметров, применимых к этому фильтру/ эффекту.

[Сигнатура и параметры fx_get_parameters](../API/Asset_Management-Rooms.md#fx_get_parameters)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_parameters.htm)

<a id="p-6b8ce0a8b533"></a>

## fx_get_single_layer

Эта функция возвращает, используется ли поставляемый фильтр/эффект в режиме одного слоя (верный) или нет (ложный). Информацию о режиме одного слоя см. fx_set_syel()

[Сигнатура и параметры fx_get_single_layer](../API/Asset_Management-Rooms.md#fx_get_single_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_single_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_get_single_layer.htm)

<a id="p-ae5d4607555d"></a>

## fx_set_parameter

Эта функция используется для изменения значения параметра в данном FX struct. Вы указываете FX struct (как возвращено из fx_create() или layer_get_fx()), имя параметра как строку и его новое значение.

[Сигнатура и параметры fx_set_parameter](../API/Asset_Management-Rooms.md#fx_set_parameter)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameter.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameter.htm)

<a id="p-626409236dce"></a>

## fx_set_parameters

Данная функция используется для изменения параметров фильтра/эффекта. Вы указываете FX struct (при возврате с fx_create() или layer_get_fx()) и struct, содержащий его параметры (при возвращении с fx_get_parameters()).

[Сигнатура и параметры fx_set_parameters](../API/Asset_Management-Rooms.md#fx_set_parameters)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameters.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_parameters.htm)

<a id="p-a44219c512a0"></a>

## fx_set_single_layer

Эта функция используется для создания или отключения режима "единого слоя" для фильтра/эффекта. По умолчанию, фильтр/эффект применяется к слою, которому он назначен, и ко всем слоям ниже этого слоя, однако вы можете разрешить режим единого слоя на FX struct, чтобы убедиться, что он применяется только к слою, которому он назначен.

[Сигнатура и параметры fx_set_single_layer](../API/Asset_Management-Rooms.md#fx_set_single_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_single_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/fx_set_single_layer.htm)

<a id="p-fcdf3ef74fb8"></a>

## layer_clear_fx

Эта функция используется для очистки FX struct, который применяется к указанному слою. Вы указываете ID или название слоя, который вы хотите модифицировать, и эта функция удалит FX struct, который применяется к этому слою, полностью отключив его эффект.

[Сигнатура и параметры layer_clear_fx](../API/Asset_Management-Rooms.md#layer_clear_fx)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_clear_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_clear_fx.htm)

<a id="p-0643a99f2420"></a>

## layer_enable_fx

Эта функция позволяет/отключает фильтр/эффект, отнесенный к комнатному слою. Вы указываете ID или название слоя, который вы хотите изменить, а затем булевое значение, указывающее, следует ли включить FX (true) или отключить (false).

[Сигнатура и параметры layer_enable_fx](../API/Asset_Management-Rooms.md#layer_enable_fx)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_enable_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_enable_fx.htm)

<a id="p-1996c1b0d03a"></a>

## layer_fx_is_enabled

Эта функция возвращает, включен ли фильтр/эффект для слоя.

[Сигнатура и параметры layer_fx_is_enabled](../API/Asset_Management-Rooms.md#layer_fx_is_enabled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_fx_is_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_fx_is_enabled.htm)

<a id="p-a4f4d39c51b9"></a>

## layer_get_fx

Эта функция используется для извлечения FX struct для слоя. Вы указываете либо ID, либо название слоя, который вы хотите установить, и функция возвратит struct, содержащий информацию о его действии.

[Сигнатура и параметры layer_get_fx](../API/Asset_Management-Rooms.md#layer_get_fx)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_get_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_get_fx.htm)

<a id="p-a6598bb4476e"></a>

## layer_set_fx

Эта функция используется для отнесения FX struct к слою комнаты. Вы указываете ID или название слоя, который вы хотите модифицировать, а затем FX struct (в том виде, как он возвращен из fx_create() или layer_get_fx()), который будет применен к указанному слою, что сделает эффект видимым в комнате.

[Сигнатура и параметры layer_set_fx](../API/Asset_Management-Rooms.md#layer_set_fx)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_set_fx.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Filter_Effect_Layers/layer_set_fx.htm)

<a id="p-1495bf1ba40e"></a>

## Layers

Любые активы, которые вы добавляете в комнаты, размещаются на слое. Эти активы могут быть плиточными картами (с использованием плиточных комплектов), фоном, скриптами или последовательности, системами частиц и предметными камерами.

Разделы страницы — Layer Elements, Function Reference, General, Targeting Layers in a Different Room, Activate/Deactivate Instances on Layers, Particle Systems.

Вы можете получить все слои в текущей комнате, используя layer_get_all или один слой, основанный на названии, которое вы дали в Room Editor, используя layer_get_id.

Каждый элемент, который вы добавляете в слой, считается элементом этого слоя.

ПРИМЕЧАНИЕ В отличие от Room Editor, вы не ограничиваетсяе лишь определенными типами активов в каждом слое и можете добавлять активы различных типов к одному и тому же слою - например, вы можете иметь фон, картонную карту и объектную модель на одном и том же слое.

ПРИ НАцеливании на другую комнату, вы можете использовать все обычные функции слоя, за исключением того, что вы не можете создавать объекты с использованием instance_create_layer или instance_create_depth, и слой не будет функционировать layer_add_instance.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/General_Layer_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/General_Layer_Functions.htm)

<a id="p-3af14aa0b26c"></a>

## layer_add_instance

Функция служит для перевода данного объекта из слоя, на котором он находится в настоящее время, в другой слой.

[Сигнатура и параметры layer_add_instance](../API/Asset_Management-Rooms.md#layer_add_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_add_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_add_instance.htm)

<a id="p-89cceee42e8e"></a>

## layer_create

Эта функция используется для создания нового слоя в пределах текущей комнаты.

[Сигнатура и параметры layer_create](../API/Asset_Management-Rooms.md#layer_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_create.htm)

<a id="p-aa8580aa40aa"></a>

## layer_depth

Эта функция может использоваться для изменения глубины данного слоя, изменяя порядок передачи его содержимого на экран.

[Сигнатура и параметры layer_depth](../API/Asset_Management-Rooms.md#layer_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_depth.htm)

<a id="p-b00ed2d3387b"></a>

## layer_destroy

Эта функция уничтожит данный слой.

[Сигнатура и параметры layer_destroy](../API/Asset_Management-Rooms.md#layer_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy.htm)

<a id="p-5400b0511346"></a>

## layer_destroy_instances

Эта функция может использоваться для уничтожения всех образцов объекта, отнесенных к данному слою.

[Сигнатура и параметры layer_destroy_instances](../API/Asset_Management-Rooms.md#layer_destroy_instances)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy_instances.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_destroy_instances.htm)

<a id="p-6e585b271983"></a>

## layer_element_move

Вы можете использовать эту функцию, чтобы переместить элемент из одного слоя в другой.

[Сигнатура и параметры layer_element_move](../API/Asset_Management-Rooms.md#layer_element_move)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_element_move.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_element_move.htm)

<a id="p-7d33716a3051"></a>

## layer_exists

Эта функция может использоваться для проверки наличия данного слоя.

[Сигнатура и параметры layer_exists](../API/Asset_Management-Rooms.md#layer_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_exists.htm)

<a id="p-43183834fdd0"></a>

## layer_force_draw_depth

Эта функция заставляет все слои набираться на указанной глубине z.

[Сигнатура и параметры layer_force_draw_depth](../API/Asset_Management-Rooms.md#layer_force_draw_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_force_draw_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_force_draw_depth.htm)

<a id="p-3e3149413293"></a>

## layer_get_all

Эта функция позволит вернуть массив с идентификаторами каждого слоя в текущей комнате, который будет также включать UI слоя, а также любые слои, созданные во время работы с использованием layer_create в данной комнате, если только не установлена целевая комната, тогда она будет возвращать только слои комнат, созданные в IDE для этой конкретной комнаты (даже если она будет установлена в текущей комнате).

[Сигнатура и параметры layer_get_all](../API/Asset_Management-Rooms.md#layer_get_all)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all.htm)

<a id="p-2d533778503b"></a>

## layer_get_all_elements

Вы можете использовать эту функцию для получения идентификаторов элементов данного слоя. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create) или название слоя (как строки - это будет иметь эффект эффективности), и функция возвращает Аррей ID, где каждый вход в массив является уникальным идентификатором элемента на этом слое.

[Сигнатура и параметры layer_get_all_elements](../API/Asset_Management-Rooms.md#layer_get_all_elements)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all_elements.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_all_elements.htm)

<a id="p-d6cf6702d692"></a>

## layer_get_depth

Вы можете использовать эту функцию, чтобы получить значение глубины, связанное с данным слоем.

[Сигнатура и параметры layer_get_depth](../API/Asset_Management-Rooms.md#layer_get_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_depth.htm)

<a id="p-380d96c3cacf"></a>

## layer_get_element_layer

Эта функция получает идентификатор слоя, на котором находится данный элемент.

[Сигнатура и параметры layer_get_element_layer](../API/Asset_Management-Rooms.md#layer_get_element_layer)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_layer.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_layer.htm)

<a id="p-0e58861a3b9f"></a>

## layer_get_element_type

Вы можете использовать эту функцию, чтобы получить тип элемента для данного элемента. Вы подаете уникальное идентификационное значение элемента (например, как возвращает функцию, создавшую элемент или из Room Editor), и функция возвращает одну из следующих констант:

[Сигнатура и параметры layer_get_element_type](../API/Asset_Management-Rooms.md#layer_get_element_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_element_type.htm)

<a id="p-96caf27a65f4"></a>

## layer_get_forced_depth

Функция служит для извлечения Z глубины, установленной для воспроизведения слоев в комнате. Более подробную информацию см. в пункте layer_force_draw_depth().

[Сигнатура и параметры layer_get_forced_depth](../API/Asset_Management-Rooms.md#layer_get_forced_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_forced_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_forced_depth.htm)

<a id="p-ff0c77af3093"></a>

## layer_get_hspeed

Вы можете использовать эту функцию, чтобы получить горизонтальную скорость (в пикселях на раму игры) слоя в пределах рассматриваемой комнаты. Вы предоставляете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности), и функция возвращает плавучую точку для горизонтальной скорости, где положительное значение вправо и отрицательное значение влево.

[Сигнатура и параметры layer_get_hspeed](../API/Asset_Management-Rooms.md#layer_get_hspeed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_hspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_hspeed.htm)

<a id="p-c90ffce3f297"></a>

## layer_get_id

Эта функция может использоваться для получения уникального идентификатора данного слоя.

[Сигнатура и параметры layer_get_id](../API/Asset_Management-Rooms.md#layer_get_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id.htm)

<a id="p-700309ced746"></a>

## layer_get_id_at_depth

Вы можете использовать эту функцию, чтобы установить все слои, определенные глубины.

[Сигнатура и параметры layer_get_id_at_depth](../API/Asset_Management-Rooms.md#layer_get_id_at_depth)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id_at_depth.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_id_at_depth.htm)

<a id="p-d13097a63688"></a>

## layer_get_name

Эта функция получает название данного слоя.

[Сигнатура и параметры layer_get_name](../API/Asset_Management-Rooms.md#layer_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_name.htm)

<a id="p-343c2cfaca4f"></a>

## layer_get_script_begin

Эта функция возвращает функцию, выделенную для работы в начале ввода данного слоя, или она возвращает неверный идентификатор (-1), если функция не установлена.

[Сигнатура и параметры layer_get_script_begin](../API/Asset_Management-Rooms.md#layer_get_script_begin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_begin.htm)

<a id="p-c62c7113a3e7"></a>

## layer_get_script_end

Эта функция возвращает функцию, выделенную для выполнения в конце ввода данного слоя, или она возвращает неверный идентификатор (-1), если функция не установлена.

[Сигнатура и параметры layer_get_script_end](../API/Asset_Management-Rooms.md#layer_get_script_end)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_script_end.htm)

<a id="p-bc24da2e9d3e"></a>

## layer_get_shader

Эта функция может использоваться для проверки того, имеет ли данный слой программу GPU, выделенную ему. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create) или название слоя (как строки - это будет иметь эффект эффективности), и функция возвращает либо установленную программу GPU, либо неверный идентификатор программы GPU (-1), если программа GPU не установлена.

[Сигнатура и параметры layer_get_shader](../API/Asset_Management-Rooms.md#layer_get_shader)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_shader.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_shader.htm)

<a id="p-a731cb98becd"></a>

## layer_get_target_room

Эта функция позволит вернуть текущую комнату, предназначенную для выполнения функций слоя. Более подробную информацию см. в пункте layer_set_target_room().

[Сигнатура и параметры layer_get_target_room](../API/Asset_Management-Rooms.md#layer_get_target_room)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_target_room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_target_room.htm)

<a id="p-51dc59d1f0d3"></a>

## layer_get_type

Эта функция возвращает тип данного слоя. Вы подаете либо название слоя как строку, либо идентификатор слоя, и функция возвращает одну из следующих констант:

[Сигнатура и параметры layer_get_type](../API/Asset_Management-Rooms.md#layer_get_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_type.htm)

<a id="p-60bcbe2e3cb9"></a>

## layer_get_visible

С помощью функции можно проверить, виден ли слой или нет. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как струна - это будет иметь эффект эффективности), и функция возвращает true, если он виден, и false в остальном.

[Сигнатура и параметры layer_get_visible](../API/Asset_Management-Rooms.md#layer_get_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_visible.htm)

<a id="p-93cdfe508edf"></a>

## layer_get_vspeed

Вы можете использовать эту функцию, чтобы получить вертикальную скорость (в пикселях на раму игры) слоя в пределах рассматриваемой комнаты. Вы предоставляете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности), и функция возвращает плавучую точку для вертикальной скорости, где положительное значение снижается и отрицательное значение повышается.

[Сигнатура и параметры layer_get_vspeed](../API/Asset_Management-Rooms.md#layer_get_vspeed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_vspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_vspeed.htm)

<a id="p-4d78852f214a"></a>

## layer_get_x

Вы можете использовать эту функцию, чтобы получить x положение слоя в пределах текущей комнаты. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как струна - это будет иметь удар эффективности), и функция возвращает плавучую точку для x положения слоя по отношению к положению (0,0) комнаты.

[Сигнатура и параметры layer_get_x](../API/Asset_Management-Rooms.md#layer_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_x.htm)

<a id="p-cde8993db7ce"></a>

## layer_get_y

Вы можете использовать эту функцию, чтобы получить положение y слоя в пределах текущей комнаты. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как струна - это будет иметь удар эффективности), и функция возвращает плавучую точку для x положения слоя по отношению к положению (0,0) комнаты.

[Сигнатура и параметры layer_get_y](../API/Asset_Management-Rooms.md#layer_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_get_y.htm)

<a id="p-91efcb1c7fcd"></a>

## layer_has_instance

Функция служит для проверки того, присвоен ли данный экземпляр объекта в настоящее время данному слою. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности) и идентификатор объекта с помощью примера объекта для проверки.

[Сигнатура и параметры layer_has_instance](../API/Asset_Management-Rooms.md#layer_has_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_has_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_has_instance.htm)

<a id="p-1570aad29d6a"></a>

## layer_hspeed

Вы можете использовать эту функцию для установления горизонтальной скорости (в пикселях на рамку игры) слоя в пределах текущей комнаты.

[Сигнатура и параметры layer_hspeed](../API/Asset_Management-Rooms.md#layer_hspeed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_hspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_hspeed.htm)

<a id="p-10c46ceeedc2"></a>

## layer_instance_get_instance

Функция служит для получения уникального идентификатора объекта в данном элементе объекта. Вы даете идентификатор элемента объекта (см. пример кода ниже для того, как получить это), и функция возвращает идентификатор с идентификатором, содержащим уникальный экземпляр объекта для элемента.

[Сигнатура и параметры layer_instance_get_instance](../API/Asset_Management-Rooms.md#layer_instance_get_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_instance_get_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_instance_get_instance.htm)

<a id="p-abcf414de27e"></a>

## layer_is_draw_depth_forced

Эта функция может использоваться для проверки и определения того, допускается ли принудительная глубина Z для преобразования слоев в проекте. Более подробную информацию см. в пункте layer_force_draw_depth().

[Сигнатура и параметры layer_is_draw_depth_forced](../API/Asset_Management-Rooms.md#layer_is_draw_depth_forced)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_is_draw_depth_forced.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_is_draw_depth_forced.htm)

<a id="p-87315ebbca3b"></a>

## layer_reset_target_room

Эта функция используется для перезагрузки цели слоя в текущую комнату. Дополнительную информацию см. в функции layer_set_target_room().

[Сигнатура и параметры layer_reset_target_room](../API/Asset_Management-Rooms.md#layer_reset_target_room)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_reset_target_room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_reset_target_room.htm)

<a id="p-8015d73a8546"></a>

## layer_script_begin

С помощью функции можно назначить функцию на слой, и она будет названа до того, как слой будет передан.

[Сигнатура и параметры layer_script_begin](../API/Asset_Management-Rooms.md#layer_script_begin)

Разделы страницы — Extended Example.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_begin.htm)

<a id="p-93720739cdf2"></a>

## layer_script_end

С помощью функции можно назначить функцию на слой, и она будет названа после того, как слой будет передан.

[Сигнатура и параметры layer_script_end](../API/Asset_Management-Rooms.md#layer_script_end)

Разделы страницы — Extended Example.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_script_end.htm)

<a id="p-2b5647968aae"></a>

## layer_set_target_room

Эта функция говорит GameMaker, что все дополнительные функции слоя должны применяться к данному комнате. Таким образом, вы можете процедурно изменять или создавать слои и содержимое слоя в комнате, которая не является текущей комнатой.

[Сигнатура и параметры layer_set_target_room](../API/Asset_Management-Rooms.md#layer_set_target_room)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_target_room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_target_room.htm)

<a id="p-1947e0351ed7"></a>

## layer_set_visible

С помощью функции можно изменить видимость слоя. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как струна - это будет иметь эффект эффективности), а также значение тоггля для слоя, где видимость true и невидимость - false.

[Сигнатура и параметры layer_set_visible](../API/Asset_Management-Rooms.md#layer_set_visible)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_set_visible.htm)

<a id="p-8e5c526472ef"></a>

## layer_shader

Эта функция присвоит элемент программы GPU любому конкретному слою, и затем слой будет передан с помощью этой программы GPU.

[Сигнатура и параметры layer_shader](../API/Asset_Management-Rooms.md#layer_shader)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_shader.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_shader.htm)

<a id="p-6c7f5b2fb801"></a>

## layer_vspeed

Вы можете использовать эту функцию для установления вертикальной скорости (в пикселях на рамку игры) слоя в пределах текущей комнаты.

[Сигнатура и параметры layer_vspeed](../API/Asset_Management-Rooms.md#layer_vspeed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_vspeed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_vspeed.htm)

<a id="p-de2ded24425a"></a>

## layer_x

Вы можете использовать эту функцию, чтобы установить положение x слоя в пределах текущей комнаты.

[Сигнатура и параметры layer_x](../API/Asset_Management-Rooms.md#layer_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_x.htm)

<a id="p-2ebe66783414"></a>

## layer_y

Вы можете использовать эту функцию, чтобы установить положение y слоя в пределах текущей комнаты.

[Сигнатура и параметры layer_y](../API/Asset_Management-Rooms.md#layer_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/General_Layer_Functions/layer_y.htm)

<a id="p-7962a1636eae"></a>

## Particle System Elements

В GameMaker Room Editor можно добавить элементы системы частиц, которые вы создаёте с помощью редактора системы частиц к слоям актива. Пример объекта системы частиц создан при запуске для каждой системы частиц, которую вы добавляете в слой таким образом.

Разделы страницы — Function Reference, General, Positioning, Colour &amp; Alpha.

Для получения или установки любого элемента системы частиц на слое вы сначала используете layer_particle_get_id, чтобы получить идентификатор элемента и затем использовать его в других функциях на этой странице, чтобы получить или установить то, что вам нужно:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/Particle_System_Elements.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/Particle_System_Elements.htm)

<a id="p-ad0d9fa079c9"></a>

## layer_particle_alpha

Эта функция устанавливает альфа-значение данного элемента системы частиц.

[Сигнатура и параметры layer_particle_alpha](../API/Asset_Management-Rooms.md#layer_particle_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_alpha.htm)

<a id="p-64d4fe2e3341"></a>

## layer_particle_angle

Эта функция определяет угол вращения данного элемента системы частиц.

[Сигнатура и параметры layer_particle_angle](../API/Asset_Management-Rooms.md#layer_particle_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_angle.htm)

<a id="p-7f9523a75443"></a>

## layer_particle_blend

Эта функция определяет цвет смеси данного элемента системы частиц.

[Сигнатура и параметры layer_particle_blend](../API/Asset_Management-Rooms.md#layer_particle_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_blend.htm)

<a id="p-1df5dc6f5597"></a>

## layer_particle_get_alpha

Эта функция возвращает альфа-значение данного элемента системы частиц.

[Сигнатура и параметры layer_particle_get_alpha](../API/Asset_Management-Rooms.md#layer_particle_get_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_alpha.htm)

<a id="p-6f037819fcc6"></a>

## layer_particle_get_angle

Эта функция получает угол данного элемента системы частиц.

[Сигнатура и параметры layer_particle_get_angle](../API/Asset_Management-Rooms.md#layer_particle_get_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_angle.htm)

<a id="p-50a964f12f12"></a>

## layer_particle_get_blend

Эта функция возвращает цвет смеси данного элемента системы частиц.

[Сигнатура и параметры layer_particle_get_blend](../API/Asset_Management-Rooms.md#layer_particle_get_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_blend.htm)

<a id="p-a68f857bddb4"></a>

## layer_particle_get_id

Эта функция получает уникальное идентификационное значение элемента системы частиц на данном слое по названию, присвоенному ему в Room Editor (в виде строки).

[Сигнатура и параметры layer_particle_get_id](../API/Asset_Management-Rooms.md#layer_particle_get_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_id.htm)

<a id="p-b7270b8e055f"></a>

## layer_particle_get_instance

Данная функция возвращает ссылку на экземпляр объекта системы частиц, связанный с данным элементом системы частиц.

[Сигнатура и параметры layer_particle_get_instance](../API/Asset_Management-Rooms.md#layer_particle_get_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_instance.htm)

<a id="p-6cd03bdab23a"></a>

## layer_particle_get_system

Эта функция возвращает актив системы частиц, связанный с данным элементом системы частиц.

[Сигнатура и параметры layer_particle_get_system](../API/Asset_Management-Rooms.md#layer_particle_get_system)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_system.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_system.htm)

<a id="p-e3bc378a26af"></a>

## layer_particle_get_x

Эта функция возвращает положение x данного элемента системы частиц.

[Сигнатура и параметры layer_particle_get_x](../API/Asset_Management-Rooms.md#layer_particle_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_x.htm)

<a id="p-9c3041c8fead"></a>

## layer_particle_get_xscale

Эта функция возвращает коэффициент шкалы по оси x, прилагаемой к данному элементу системы частиц.

[Сигнатура и параметры layer_particle_get_xscale](../API/Asset_Management-Rooms.md#layer_particle_get_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_xscale.htm)

<a id="p-30a42a3c5054"></a>

## layer_particle_get_y

Эта функция возвращает положение y данного элемента системы частиц.

[Сигнатура и параметры layer_particle_get_y](../API/Asset_Management-Rooms.md#layer_particle_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_y.htm)

<a id="p-5b30b45ef310"></a>

## layer_particle_get_yscale

Эта функция возвращает коэффициент шкалы по оси y, прилагаемый к данному элементу системы частиц.

[Сигнатура и параметры layer_particle_get_yscale](../API/Asset_Management-Rooms.md#layer_particle_get_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_get_yscale.htm)

<a id="p-32228b65c6b4"></a>

## layer_particle_x

Эта функция определяет положение по оси x данного элемента системы частиц.

[Сигнатура и параметры layer_particle_x](../API/Asset_Management-Rooms.md#layer_particle_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_x.htm)

<a id="p-a4665fb16436"></a>

## layer_particle_xscale

Эта функция устанавливает шкалу по оси x данного элемента системы частиц.

[Сигнатура и параметры layer_particle_xscale](../API/Asset_Management-Rooms.md#layer_particle_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_xscale.htm)

<a id="p-14382e5d0618"></a>

## layer_particle_y

Эта функция определяет положение по оси y данного элемента системы частиц.

[Сигнатура и параметры layer_particle_y](../API/Asset_Management-Rooms.md#layer_particle_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_y.htm)

<a id="p-1abf1c2f3df4"></a>

## layer_particle_yscale

Эта функция устанавливает шкалу по оси y данного элемента системы частиц.

[Сигнатура и параметры layer_particle_yscale](../API/Asset_Management-Rooms.md#layer_particle_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Particle_System_Layers/layer_particle_yscale.htm)

<a id="p-a696d5f2a0a4"></a>

## Rooms

Комнаты - это места, где все происходит в вашей игре. Вы создаёте их в IDE с помощью Room Editor или в режиме работы, используя функции под модификацией комнат.

Разделы страницы — Function Reference, Global, Information, Switching Rooms, Modifying Rooms, Layers and Elements, Filters and Effects.

Любая игра GameMaker должна иметь по крайней мере одну комнату для запуска, но вам может понадобиться больше, в зависимости от типа игры и от того, как вы строите свой проект.

В этом разделе содержатся все общие функции и переменные ГИМ, связанные с помещениями, для получения информации о них, а также для установления определенных свойств в них.

Для получения базовой информации о любом конкретном помещении могут использоваться следующие глобальные переменные и функции:

Примечание Перечисленные выше переменные не будут действительными в скрипте, поскольку сценарии исполняются до загрузки первой комнаты. Это относится только к коду, написанному по корню сценария, но не к функциям, созданным внутри скриптов, поскольку эти функции могут быть выполнены в любое время во время игры.

ПРИМЕЧАНИЕ Эти функции никогда не должны осуществляться из комнаты, которую вы хотите изменить, а скорее должны быть выполнены из объекта в другой комнате.

ПРИМЕЧАНИЕ, если вы смените какой-либо элемент комнаты таким образом, изменение является постоянным и будет сохраняться в течение всего срока игры, даже если вы назовете функцию room_restart (закрытие и возобновление игры перезагрузит свойства комнаты).

К примеру, у вас может быть слой для врагов, и на этом слое есть вражеский объект, а также некоторые спринтные средства изображения, которые связаны только с этим врагом.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Rooms.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Rooms.htm)

<a id="p-7bfe4fac6ec7"></a>

## Sequence Elements

В этом разделе у нас есть функции, которые используются для добавления, удаления и редактирования последовательности и для изменения их поведения в комнате игры по отношению к слою, на котором они находятся. Следует отметить, что последовательности схожи с объектами, в том смысле, что, когда они создаются на слое в комнате, они считаются объектным примером основного объекта последовательности из Asset Browser.

Разделы страницы — Function Reference, General, Transform, Playback, Colour and Alpha, Sequences.

Функции, указанные ниже для изменения элементов последовательности, могут также использоваться в элементах последовательности, содержащихся в слоях UI, доступ к которым обеспечивается через Структуру Flex Tool.

Существуют также дополнительные функции для решения вопросов, связанных с содержанием последовательностей, и для определения собственных.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/Sequence_Layers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/Sequence_Layers.htm)

<a id="p-5b6cd81b5fb1"></a>

## layer_sequence_alpha

Эта функция устанавливает альфа данного элемента последовательности.

[Сигнатура и параметры layer_sequence_alpha](../API/Asset_Management-Rooms.md#layer_sequence_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_alpha.htm)

<a id="p-beb6b35c3d5b"></a>

## layer_sequence_angle

С помощью функции можно установить угол вращения для данного элемента последовательности. Вы подаете идентификатор последовательности, возвращенный на layer_sequence_create() или одним из функций элемента слоя вместе с новым углом для установки, и последовательность будет поворачиваться вокруг его начала в новое положение.

[Сигнатура и параметры layer_sequence_angle](../API/Asset_Management-Rooms.md#layer_sequence_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_angle.htm)

<a id="p-c4a880301ca9"></a>

## layer_sequence_blend

Эта функция устанавливает цвет смеси данного элемента последовательности.

[Сигнатура и параметры layer_sequence_blend](../API/Asset_Management-Rooms.md#layer_sequence_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_blend.htm)

<a id="p-334e1f86406a"></a>

## layer_sequence_create

С помощью функции можно создать объект актив последовательности на данном слое. Вы предоставляете идентификатор слоя, который может быть строкой имени слоя, как определено в 'Room Editor', или уникальным идентификатором слоя, как возвращено функцией layer_get_id, а также X и Y положение в комнате для создания последовательности в, и, наконец, идентификатор последовательности для создания.

[Сигнатура и параметры layer_sequence_create](../API/Asset_Management-Rooms.md#layer_sequence_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_create.htm)

<a id="p-037390bec4fb"></a>

## layer_sequence_destroy

С помощью функции можно уничтожить (выбрать из комнаты) элемент последовательности и соответствующий экземпляр объекта.

[Сигнатура и параметры layer_sequence_destroy](../API/Asset_Management-Rooms.md#layer_sequence_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_destroy.htm)

<a id="p-c5150b20b18b"></a>

## layer_sequence_exists

С помощью функции можно проверить, существует ли элемент последовательности на данном слое. Вы подаете идентификатор слоя, который может быть строкой названия слоя - как определено в Room Editor - или уникальным идентификатором слоя - как возвращено функцией layer_get_id(), а также элемент последовательности ID - как возвращено на layer_sequence_create() или одной из функций элемента слоя - и он возвращает true, если данный элемент существует или false иначе.

[Сигнатура и параметры layer_sequence_exists](../API/Asset_Management-Rooms.md#layer_sequence_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_exists.htm)

<a id="p-7c568fec3893"></a>

## layer_sequence_get_angle

Эта функция возвращает текущий угол данного элемента последовательности в комнате игры.

[Сигнатура и параметры layer_sequence_get_angle](../API/Asset_Management-Rooms.md#layer_sequence_get_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_angle.htm)

<a id="p-0fbb6fd1b239"></a>

## layer_sequence_get_headdir

Эта функция возвращает текущее направление игры данного элемента последовательности.

[Сигнатура и параметры layer_sequence_get_headdir](../API/Asset_Management-Rooms.md#layer_sequence_get_headdir)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headdir.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headdir.htm)

<a id="p-5fe2eb0edbf8"></a>

## layer_sequence_get_headpos

Эта функция возвращает текущее положение игры (текущий рамный элемент игры) данного элемента последовательности.

[Сигнатура и параметры layer_sequence_get_headpos](../API/Asset_Management-Rooms.md#layer_sequence_get_headpos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headpos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_headpos.htm)

<a id="p-319fc42fda9b"></a>

## layer_sequence_get_instance

Эта функция возвращает случай последовательности объекта struct для данного элемента последовательности.

[Сигнатура и параметры layer_sequence_get_instance](../API/Asset_Management-Rooms.md#layer_sequence_get_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_instance.htm)

<a id="p-f267fa615d49"></a>

## layer_sequence_get_length

Эта функция возвращает длину последовательности, на которую указывают данные элементы последовательности.

[Сигнатура и параметры layer_sequence_get_length](../API/Asset_Management-Rooms.md#layer_sequence_get_length)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_length.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_length.htm)

<a id="p-9d6b70bb9155"></a>

## layer_sequence_get_sequence

Эта функция получает объект последовательности, на который указывают данные элементы последовательности.

[Сигнатура и параметры layer_sequence_get_sequence](../API/Asset_Management-Rooms.md#layer_sequence_get_sequence)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_sequence.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_sequence.htm)

<a id="p-eef09024dc05"></a>

## layer_sequence_get_speedscale

Эта функция возвращает текущую шкалу скорости воспроизведения данного элемента последовательности.

[Сигнатура и параметры layer_sequence_get_speedscale](../API/Asset_Management-Rooms.md#layer_sequence_get_speedscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_speedscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_speedscale.htm)

<a id="p-d89e1dbbf80e"></a>

## layer_sequence_get_x

Эта функция возвращает текущее x положение в комнате игры для данного элемента последовательности.

[Сигнатура и параметры layer_sequence_get_x](../API/Asset_Management-Rooms.md#layer_sequence_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_x.htm)

<a id="p-19bc30072e03"></a>

## layer_sequence_get_xscale

Эта функция возвращает текущую шкалу по оси x данного элемента последовательности в комнате игры.

[Сигнатура и параметры layer_sequence_get_xscale](../API/Asset_Management-Rooms.md#layer_sequence_get_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_xscale.htm)

<a id="p-955e3ef47eb2"></a>

## layer_sequence_get_y

Эта функция возвращает текущее положение y в комнате игры для данного элемента последовательности.

[Сигнатура и параметры layer_sequence_get_y](../API/Asset_Management-Rooms.md#layer_sequence_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_y.htm)

<a id="p-ff327ac239ec"></a>

## layer_sequence_get_yscale

Эта функция возвращает текущую шкалу по оси y данного элемента последовательности в комнате игры.

[Сигнатура и параметры layer_sequence_get_yscale](../API/Asset_Management-Rooms.md#layer_sequence_get_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_get_yscale.htm)

<a id="p-73d416abc12b"></a>

## layer_sequence_headdir

С помощью функции можно установить направление для данной последовательности Playhead. Вы подаете идентификатор последовательности, возвращенный на layer_sequence_create или на одну из функций элемента слоя, и затем указать направление игры, которое должно быть одной из следующих констант:

[Сигнатура и параметры layer_sequence_headdir](../API/Asset_Management-Rooms.md#layer_sequence_headdir)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headdir.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headdir.htm)

<a id="p-2eff37c1888f"></a>

## layer_sequence_headpos

С помощью функции можно установить положение воспроизведения элемента последовательности в конкретную раму. Вы поставляете идентификатор последовательности, возвращенный на layer_sequence_create() или с помощью одной из функций элемента слоя вместе с новым положением для установки.

[Сигнатура и параметры layer_sequence_headpos](../API/Asset_Management-Rooms.md#layer_sequence_headpos)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headpos.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_headpos.htm)

<a id="p-0ebf327bd445"></a>

## layer_sequence_is_finished

Эта функция возвращает, закончила ли заданная последовательность.

[Сигнатура и параметры layer_sequence_is_finished](../API/Asset_Management-Rooms.md#layer_sequence_is_finished)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_finished.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_finished.htm)

<a id="p-bf25e65e2113"></a>

## layer_sequence_is_paused

Эта функция возвращает, не является ли в данный момент последовательность приостановленной.

[Сигнатура и параметры layer_sequence_is_paused](../API/Asset_Management-Rooms.md#layer_sequence_is_paused)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_paused.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_is_paused.htm)

<a id="p-d5bd28b9375c"></a>

## layer_sequence_pause

С помощью функции можно остановить воспроизведение данной последовательности. Вы поставляете идентификатор последовательности, возвращенный на layer_sequence_create() или на одну из функций элемента слоя, и функция будет блокировать последовательность до тех пор, пока вы не начнете воспроизведение снова с помощью функции layer_sequence_play().

[Сигнатура и параметры layer_sequence_pause](../API/Asset_Management-Rooms.md#layer_sequence_pause)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_pause.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_pause.htm)

<a id="p-148d3ec976fe"></a>

## layer_sequence_play

С помощью функции можно запустить воспроизведение данной последовательности. Вы подаете идентификатор последовательности, возвращенный на layer_sequence_create или с помощью одной из функций элемента слоя, и функция будет играть последовательность, которая затем вы можете сделать паузу, если потребуется, используя функцию layer_sequence_pause.

[Сигнатура и параметры layer_sequence_play](../API/Asset_Management-Rooms.md#layer_sequence_play)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_play.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_play.htm)

<a id="p-07915ab54849"></a>

## layer_sequence_speedscale

С помощью функции можно изменить скорость воспроизведения данной последовательности. Вы подаете идентификатор последовательности, возвращаемый на layer_sequence_create() или на одну из функций элемента слоя, а затем значение шкалы скорости.

[Сигнатура и параметры layer_sequence_speedscale](../API/Asset_Management-Rooms.md#layer_sequence_speedscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_speedscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_speedscale.htm)

<a id="p-2072b7c0c9bb"></a>

## layer_sequence_x

С помощью функции можно установить положение вдоль оси X (горизонтальная) комнаты для данного элемента последовательности. Вы поставляете идентификатор последовательности, возвращенный на layer_sequence_create() или с помощью одной из функций элемента слоя вместе с положением X для установки, и последовательность будет перенесена в новое положение.

[Сигнатура и параметры layer_sequence_x](../API/Asset_Management-Rooms.md#layer_sequence_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_x.htm)

<a id="p-d52e228d25ff"></a>

## layer_sequence_xscale

С помощью функции можно установить шкалу X для данного элемента последовательности. Вы поставляете идентификатор последовательности, как возвращено на layer_sequence_create() или на одну из функций элемента слоя вместе с новой шкалой для установки на оси Х, и последовательность будет увеличена на это количество.

[Сигнатура и параметры layer_sequence_xscale](../API/Asset_Management-Rooms.md#layer_sequence_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_xscale.htm)

<a id="p-3f1e3dd72d97"></a>

## layer_sequence_y

С помощью функции можно установить положение вдоль оси Y (вертикальной) комнаты для данного элемента последовательности. Вы подаете идентификатор последовательности, возвращенный на layer_sequence_create() или с помощью одной из функций элемента слоя вместе с положением Y для установки, и последовательность будет перенесена в новое положение.

[Сигнатура и параметры layer_sequence_y](../API/Asset_Management-Rooms.md#layer_sequence_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_y.htm)

<a id="p-6cbbd5b5351d"></a>

## layer_sequence_yscale

С помощью функции можно установить Y шкалу для данного элемента последовательности. Вы поставляете ID последовательности, возвращенный на layer_sequence_create() или на одну из функций элемента слоя вместе с новой шкалой для установки на оси Y, и последовательность будет увеличена на это количество.

[Сигнатура и параметры layer_sequence_yscale](../API/Asset_Management-Rooms.md#layer_sequence_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sequence_Layers/layer_sequence_yscale.htm)

<a id="p-80a66495b7e6"></a>

## Sprite Elements

GameMaker Room Editor позволяет вам добавлять скрипчатые изображения в любую комнату с помощью слоев. Как подразумевает название, слой — это просто коллекция активов, которые считаются на одинаковой глубине внутри комнаты, и при сложении слоев вы можете сделать некоторые вещи нарисованными над или под другими.

Разделы страницы — Function Reference, General.

Функции, приводимые ниже для изменения изображения спрайта, также могут использоваться на спрайтном образе Элементы, содержащиеся в слоях UI, доступ к которым можно получить через Структуру Flex Place.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/Sprite_Layers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/Sprite_Layers.htm)

<a id="p-88f94b30da4c"></a>

## layer_sprite_alpha

Эта функция контролирует альфа- (прозрачность) изображения на уровне актива. Вы даете идентификатор спрайта элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), а затем устанавливает альфа-значение для использования.

[Сигнатура и параметры layer_sprite_alpha](../API/Asset_Management-Rooms.md#layer_sprite_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_alpha.htm)

<a id="p-2135a06def8c"></a>

## layer_sprite_angle

Используя эту функцию, вы можете изменить угол для данного элемента спрайта изображения на слое. Вы даете спрайте элемент изображения ID (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), а затем устанавливаете значение угла от 0 до 359 против часовой стрелки, где 0 вправо, 90 в верхнюю часть, 180 влево и 270 в нижнюю часть.

[Сигнатура и параметры layer_sprite_angle](../API/Asset_Management-Rooms.md#layer_sprite_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_angle.htm)

<a id="p-2e983b597363"></a>

## layer_sprite_blend

Эта функция устанавливает цвет смеси (или "tint") данного элемента изображения.

[Сигнатура и параметры layer_sprite_blend](../API/Asset_Management-Rooms.md#layer_sprite_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_blend.htm)

<a id="p-97cfab51cc47"></a>

## layer_sprite_change

Используя эту функцию, вы можете изменить изображение, присвоенное данному элементу изображения спрайта на слое.

[Сигнатура и параметры layer_sprite_change](../API/Asset_Management-Rooms.md#layer_sprite_change)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_change.htm)

<a id="p-05e80d846331"></a>

## layer_sprite_create

С помощью функции можно присвоить sprite resource к слою, который будет использоваться в вашем проекте. Вы подаете идентификатор слоя (который вы получите, когда вы создадите слой с использованием layer_create() или когда вы используете имя слоя вместе с layer_get_id()), положение в комнате и индекс sprite изображения (который будет названием спрайта, как показано в Asset Browser), и он будет добавлен к слою.

[Сигнатура и параметры layer_sprite_create](../API/Asset_Management-Rooms.md#layer_sprite_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_create.htm)

<a id="p-e2e5c2e6d18d"></a>

## layer_sprite_destroy

Эта функция уничтожит данный элемент спрайтного изображения. Вы подаете спрайтный идентификатор изображения (который вы получите, когда создадите изображение с помощью layer_sprite_create() или когда вы используете идентификатор слоя вместе с layer_get_sprite_id()), и это удалит его.

[Сигнатура и параметры layer_sprite_destroy](../API/Asset_Management-Rooms.md#layer_sprite_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_destroy.htm)

<a id="p-157a723cfafa"></a>

## layer_sprite_exists

Вы можете использовать эту функцию, чтобы проверить и посмотреть, существует ли элемент спрайтного изображения на каком-либо данном слое. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create()) или название слоя (как строки - это будет иметь эффект эффективности) и идентификатор спрайта элемента изображения (что вы получите, когда вы создадите элемент спрайта с использованием layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвратит либо true, если элемент существует, либо false, если нет.

[Сигнатура и параметры layer_sprite_exists](../API/Asset_Management-Rooms.md#layer_sprite_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_exists.htm)

<a id="p-cb21c9188e05"></a>

## layer_sprite_get_alpha

Функция служит для получения альфа-значения элемента спрайта изображения. Вы даете шифровый идентификатор элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает значение между 0 (полностью прозрачным) и 1 (полностью непрозрачным).

[Сигнатура и параметры layer_sprite_get_alpha](../API/Asset_Management-Rooms.md#layer_sprite_get_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_alpha.htm)

<a id="p-f3a250ce5b89"></a>

## layer_sprite_get_angle

Функция служит для получения текущего угла для элемента спрайта изображения. Вы даете элемент спрайта изображения ID (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает реальное значение для угла.

[Сигнатура и параметры layer_sprite_get_angle](../API/Asset_Management-Rooms.md#layer_sprite_get_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_angle.htm)

<a id="p-ee7fd6a65d71"></a>

## layer_sprite_get_blend

Функция служит для получения смешанного цвета элемента спрайта изображения. Вы даете брайтовый идентификатор элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает реальное значение, которое отражает присвоенный цвет.

[Сигнатура и параметры layer_sprite_get_blend](../API/Asset_Management-Rooms.md#layer_sprite_get_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_blend.htm)

<a id="p-5ac78abd55b6"></a>

## layer_sprite_get_id

Функция служит для извлечения уникального идентификационного значения спрайта элемента изображения на слое. Вы подаете идентификатор слоя (который вы получаете, когда вы создаете слой с использованием layer_create() или когда вы используете имя слоя вместе с layer_get_id()) и название спрайта элемента изображения, как определено в Room Editor.

[Сигнатура и параметры layer_sprite_get_id](../API/Asset_Management-Rooms.md#layer_sprite_get_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_id.htm)

<a id="p-6fd000707747"></a>

## layer_sprite_get_index

Функция служит для получения текущего значения индекса изображения элемента спрайта изображения. Вы даете шифровый идентификатор элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает реальное значение, которое представляет индекс изображения, показанный для спрайта изображения.

[Сигнатура и параметры layer_sprite_get_index](../API/Asset_Management-Rooms.md#layer_sprite_get_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_index.htm)

<a id="p-73ab8ec61d2c"></a>

## layer_sprite_get_speed

Функция служит для получения текущего значения мультипликатора скорости элемента спрайта. Вы даете ID элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает реальное значение, которое представляет собой мультипликатор скорости, используемый для анимации спрайта.

[Сигнатура и параметры layer_sprite_get_speed](../API/Asset_Management-Rooms.md#layer_sprite_get_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_speed.htm)

<a id="p-3f1ef50dc194"></a>

## layer_sprite_get_sprite

Функция служит для получения текущего sprite Index of the sprite Evaluation элемента изображения. Вы даете спрайте элемент изображения ID (который вы получаете, когда вы создаете элемент sprite с использованием функции layer_sprite_create или когда вы используете функцию layer_sprite_get_id), и функция возвращает реальное значение, которое представляет индекс sprite изображения.

[Сигнатура и параметры layer_sprite_get_sprite](../API/Asset_Management-Rooms.md#layer_sprite_get_sprite)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_sprite.htm)

<a id="p-fdf966ae1c5c"></a>

## layer_sprite_get_x

Функция служит для определения x положения элемента спрайта изображения в комнате. Вы даете идентификатор спрайта элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает значение x.

[Сигнатура и параметры layer_sprite_get_x](../API/Asset_Management-Rooms.md#layer_sprite_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_x.htm)

<a id="p-94937bb13e62"></a>

## layer_sprite_get_xscale

Функция служит для получения множителя текущей шкалы вдоль оси x для элемента спрайта изображения. Вы даете ID элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает реальное значение для x шкалы, где 1 не масштабируется.

[Сигнатура и параметры layer_sprite_get_xscale](../API/Asset_Management-Rooms.md#layer_sprite_get_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_xscale.htm)

<a id="p-03996d88cc5b"></a>

## layer_sprite_get_y

Функция служит для определения положения y элемента спрайта изображения в комнате. Вы даете идентификатор спрайта элемента изображения (который вы получаете, когда вы создаёте элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает значение позиции y.

[Сигнатура и параметры layer_sprite_get_y](../API/Asset_Management-Rooms.md#layer_sprite_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_y.htm)

<a id="p-f2070daeaf7a"></a>

## layer_sprite_get_yscale

Функция служит для получения множителя текущей шкалы вдоль оси y для элемента спрайта изображения. Вы даете ID элемента изображения (который вы получаете, когда вы создаете элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и функция возвращает реальное значение для шкалы y, где 1 не масштабируется.

[Сигнатура и параметры layer_sprite_get_yscale](../API/Asset_Management-Rooms.md#layer_sprite_get_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_get_yscale.htm)

<a id="p-6eb914a9ceb1"></a>

## layer_sprite_index

Функция служит для установления индекса изображения sprite, который имеет несколько анимационных рам на слое. Вы даете sprite элемент изображения ID (который вы получаете, когда вы создаете элемент sprite с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), а затем устанавливает индекс изображения для использования.

[Сигнатура и параметры layer_sprite_index](../API/Asset_Management-Rooms.md#layer_sprite_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_index.htm)

<a id="p-25783971467e"></a>

## layer_sprite_speed

Эта функция определяет скорость анимирующего изображения, которое было присвоено элементу спрайтного изображения.

[Сигнатура и параметры layer_sprite_speed](../API/Asset_Management-Rooms.md#layer_sprite_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_speed.htm)

<a id="p-47be8278877c"></a>

## layer_sprite_x

Эта функция контролирует положение вдоль оси x комнаты спрайта элемента изображения актива на слое. Вы даете идентификатор спрайта элемента изображения (который вы получаете, когда создаёте элемент спрайтного изображения с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), а затем устанавливает значение x для использования (на основе координат комнаты).

[Сигнатура и параметры layer_sprite_x](../API/Asset_Management-Rooms.md#layer_sprite_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_x.htm)

<a id="p-4d4220bff270"></a>

## layer_sprite_xscale

Используя эту функцию, вы можете изменить, должен ли данный элемент изображения sprite на слое быть увеличен вдоль оси x или нет. Вы даете sprite элемент изображения идентификатор (который вы получаете, когда вы создаете элемент sprite с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и затем устанавливает значение шкалы.

[Сигнатура и параметры layer_sprite_xscale](../API/Asset_Management-Rooms.md#layer_sprite_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_xscale.htm)

<a id="p-a49e39b0ac39"></a>

## layer_sprite_y

Эта функция контролирует положение вдоль оси y комнаты sprite элемента изображения актива на слое. Вы даете шифровый идентификатор элемента изображения (который вы получаете, когда создаёте элемент sprite с использованием функции layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), а затем устанавливает значение y для использования (на основе координат комнаты).

[Сигнатура и параметры layer_sprite_y](../API/Asset_Management-Rooms.md#layer_sprite_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_y.htm)

<a id="p-8ff08ef0fc9d"></a>

## layer_sprite_yscale

Используя эту функцию, вы можете изменить, должен ли данный элемент спрайтного изображения на слое быть увеличен вдоль оси y или нет. Вы даете идентификатор спрайта элемента изображения (который вы получаете, когда создаёте элемент спрайтного изображения с использованием layer_sprite_create() или когда вы используете функцию layer_sprite_get_id()), и затем устанавливает значение шкалы.

[Сигнатура и параметры layer_sprite_yscale](../API/Asset_Management-Rooms.md#layer_sprite_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Sprite_Layers/layer_sprite_yscale.htm)

<a id="p-41eeeabccf01"></a>

## Text Elements

Перечисленные здесь функции позволяют вам создавать и модифицировать текстовые элементы в слоях комнат.

Разделы страницы — Text Element Functions, Text Element Property Setters, Text Element Property Getters.

Вы можете поместить текст в Room Editor, создав Asset Slow, а затем перетащив его в инструмент шрифта или используя инструмент из Слоя Инструментов.

Функции, указанные ниже для изменения текстовых элементов, могут также использоваться в текстовых элементах, содержащихся в слоях UI, доступ к которым обеспечивается через Структуру Flex.

Эти функции позволяют создавать/уничтожать текстовые элементы, проверять наличие и получать идентификатор элемента для использования в функциях.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/Text_Elements.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/Text_Elements.htm)

<a id="p-c9191da6559e"></a>

## layer_text_alpha

Эта функция изменяет альфа (невидимость) данного текстового элемента. Это значение между 0 (невидимое) и 1 (полностью видимый).

[Сигнатура и параметры layer_text_alpha](../API/Asset_Management-Rooms.md#layer_text_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_alpha.htm)

<a id="p-33d170fa7ac6"></a>

## layer_text_angle

Эта функция изменяет угол (переворачивание) данного текстового элемента.

[Сигнатура и параметры layer_text_angle](../API/Asset_Management-Rooms.md#layer_text_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_angle.htm)

<a id="p-10bdc47df007"></a>

## layer_text_blend

Эта функция изменяет цвет смешения данного текстового элемента, что аналогично image_blend для примера объекта.

[Сигнатура и параметры layer_text_blend](../API/Asset_Management-Rooms.md#layer_text_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_blend.htm)

<a id="p-a23047f8f631"></a>

## layer_text_charspacing

Эта функция изменяет интервалы между символами данного текстового элемента. Это пространство (в пикселях), добавленное между каждым символом в отображаемой строке.

[Сигнатура и параметры layer_text_charspacing](../API/Asset_Management-Rooms.md#layer_text_charspacing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_charspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_charspacing.htm)

<a id="p-8a6b734ed007"></a>

## layer_text_create

Эта функция создает новый текстовый элемент в слое комнаты и возвращает свой идентификатор элемента.

[Сигнатура и параметры layer_text_create](../API/Asset_Management-Rooms.md#layer_text_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_create.htm)

<a id="p-4ebc95042c94"></a>

## layer_text_destroy

Эта функция уничтожает данный текст.

[Сигнатура и параметры layer_text_destroy](../API/Asset_Management-Rooms.md#layer_text_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_destroy.htm)

<a id="p-de2c168ef58e"></a>

## layer_text_exists

Эта функция проверяет, существует ли данный текстовый элемент на данном уровне, и возвращает true или false.

[Сигнатура и параметры layer_text_exists](../API/Asset_Management-Rooms.md#layer_text_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_exists.htm)

<a id="p-700b58a0e4c1"></a>

## layer_text_font

Эта функция меняет шрифт, используемый данным Текстовым Элементом.

[Сигнатура и параметры layer_text_font](../API/Asset_Management-Rooms.md#layer_text_font)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_font.htm)

<a id="p-a3f7a8c338dc"></a>

## layer_text_frameh

Эта функция изменяет высоту рамы данного элемента текста.

[Сигнатура и параметры layer_text_frameh](../API/Asset_Management-Rooms.md#layer_text_frameh)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_frameh.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_frameh.htm)

<a id="p-8b9e601d8e32"></a>

## layer_text_framew

Эта функция изменяет ширину рамы данного элемента текста. Это влияет на упаковку и оправданную регулировку.

[Сигнатура и параметры layer_text_framew](../API/Asset_Management-Rooms.md#layer_text_framew)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_framew.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_framew.htm)

<a id="p-8874570d3eb8"></a>

## layer_text_get_alpha

Эта функция возвращает альфа (невероятность) данного текстового элемента. Это может быть изменено на layer_text_alpha.

[Сигнатура и параметры layer_text_get_alpha](../API/Asset_Management-Rooms.md#layer_text_get_alpha)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_alpha.htm)

<a id="p-88be2d51cb02"></a>

## layer_text_get_angle

Эта функция возвращает угол (величина вращения) данного текстового элемента. Это может быть изменено на layer_text_angle.

[Сигнатура и параметры layer_text_get_angle](../API/Asset_Management-Rooms.md#layer_text_get_angle)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_angle.htm)

<a id="p-470368b4c32d"></a>

## layer_text_get_blend

Эта функция возвращает смешанный цвет данного текстового элемента. Это может быть изменено на layer_text_blend.

[Сигнатура и параметры layer_text_get_blend](../API/Asset_Management-Rooms.md#layer_text_get_blend)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_blend.htm)

<a id="p-3807aefa6630"></a>

## layer_text_get_charspacing

Эта функция возвращает расстояние между символами (в пикселях) данного текстового элемента. Это может быть изменено на layer_text_charspacing.

[Сигнатура и параметры layer_text_get_charspacing](../API/Asset_Management-Rooms.md#layer_text_get_charspacing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_charspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_charspacing.htm)

<a id="p-37405a78a5f3"></a>

## layer_text_get_font

Эта функция возвращает Font Assessment, используемую данным текстовым элементом. Это может быть изменено на layer_text_font.

[Сигнатура и параметры layer_text_get_font](../API/Asset_Management-Rooms.md#layer_text_get_font)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_font.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_font.htm)

<a id="p-ee6b7e5af46f"></a>

## layer_text_get_frameh

Эта функция возвращает высоту рамы данного текстового элемента. Это может быть изменено на layer_text_frameh.

[Сигнатура и параметры layer_text_get_frameh](../API/Asset_Management-Rooms.md#layer_text_get_frameh)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_frameh.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_frameh.htm)

<a id="p-d88138008909"></a>

## layer_text_get_framew

Эта функция возвращает ширину рамы данного текстового элемента. Это может быть изменено на layer_text_framew.

[Сигнатура и параметры layer_text_get_framew](../API/Asset_Management-Rooms.md#layer_text_get_framew)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_framew.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_framew.htm)

<a id="p-7d774228bf12"></a>

## layer_text_get_halign

Эта функция возвращает режим горизонтального согласования данного текстового элемента. Это может быть изменено на layer_text_halign.

[Сигнатура и параметры layer_text_get_halign](../API/Asset_Management-Rooms.md#layer_text_get_halign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_halign.htm)

<a id="p-c312f864905c"></a>

## layer_text_get_id

Эта функция возвращает ID текстового элемента, который был помещен в Room Editor. Этот ID может быть использован в Функциях текстового элемента.

[Сигнатура и параметры layer_text_get_id](../API/Asset_Management-Rooms.md#layer_text_get_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_id.htm)

<a id="p-6f31f1fbfee7"></a>

## layer_text_get_linespacing

Эта функция возвращает расстояние между линиями (в пикселях) данного текстового элемента. Это может быть изменено на layer_text_linespacing.

[Сигнатура и параметры layer_text_get_linespacing](../API/Asset_Management-Rooms.md#layer_text_get_linespacing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_linespacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_linespacing.htm)

<a id="p-e2d03a3439b2"></a>

## layer_text_get_origin

Эта функция возвращает рамное происхождение данного элемента текста. Она возвращает одну из следующих констант:

[Сигнатура и параметры layer_text_get_origin](../API/Asset_Management-Rooms.md#layer_text_get_origin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_origin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_origin.htm)

<a id="p-3ee6bd07852f"></a>

## layer_text_get_paragraphspacing

Эта функция возвращает расстояние между пунктами (в пикселях) данного текстового элемента. Это может быть изменено на layer_text_paragraphspacing.

[Сигнатура и параметры layer_text_get_paragraphspacing](../API/Asset_Management-Rooms.md#layer_text_get_paragraphspacing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_paragraphspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_paragraphspacing.htm)

<a id="p-6712f70e262d"></a>

## layer_text_get_text

Эта функция возвращает текстовую строку данного текстового элемента. Она может быть изменена на layer_text_text.

[Сигнатура и параметры layer_text_get_text](../API/Asset_Management-Rooms.md#layer_text_get_text)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_text.htm)

<a id="p-fc0d0cb34a69"></a>

## layer_text_get_valign

Эта функция возвращает режим вертикального согласования данного текстового элемента. Это может быть изменено на layer_text_valign.

[Сигнатура и параметры layer_text_get_valign](../API/Asset_Management-Rooms.md#layer_text_get_valign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_valign.htm)

<a id="p-ed7fb323f163"></a>

## layer_text_get_wrap

Эта функция возвращает, включена ли обертка (true) или отключена (false) в данном текстовом элементе. Это может быть изменено на layer_text_wrap.

[Сигнатура и параметры layer_text_get_wrap](../API/Asset_Management-Rooms.md#layer_text_get_wrap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrap.htm)

<a id="p-cc45c8fef0f7"></a>

## layer_text_get_wrapmode

Эта функция возвращает режим укладки данного текстового элемента. Она возвращает одну из следующих констант:

[Сигнатура и параметры layer_text_get_wrapmode](../API/Asset_Management-Rooms.md#layer_text_get_wrapmode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrapmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_wrapmode.htm)

<a id="p-9a827074075f"></a>

## layer_text_get_x

Эта функция возвращает X позиции данного текстового элемента. Это может быть изменено на layer_text_x.

[Сигнатура и параметры layer_text_get_x](../API/Asset_Management-Rooms.md#layer_text_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_x.htm)

<a id="p-a69cf82787cd"></a>

## layer_text_get_xorigin

Данная функция возвращает X-отмещение данного текстового элемента. Это может быть изменено на layer_text_xorigin.

[Сигнатура и параметры layer_text_get_xorigin](../API/Asset_Management-Rooms.md#layer_text_get_xorigin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xorigin.htm)

<a id="p-cb2ddaadb38f"></a>

## layer_text_get_xscale

Эта функция возвращает X шкалу данного текстового элемента. Она может быть изменена на layer_text_xscale.

[Сигнатура и параметры layer_text_get_xscale](../API/Asset_Management-Rooms.md#layer_text_get_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_xscale.htm)

<a id="p-915670f8609f"></a>

## layer_text_get_y

Эта функция возвращает Y позиции данного текстового элемента. Это может быть изменено на layer_text_y.

[Сигнатура и параметры layer_text_get_y](../API/Asset_Management-Rooms.md#layer_text_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_y.htm)

<a id="p-ffe9ccf6fde9"></a>

## layer_text_get_yorigin

Данная функция возвращает Y-отмена данного текстового элемента. Эта функция может быть изменена на layer_text_yorigin.

[Сигнатура и параметры layer_text_get_yorigin](../API/Asset_Management-Rooms.md#layer_text_get_yorigin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yorigin.htm)

<a id="p-b9f25d62389b"></a>

## layer_text_get_yscale

Эта функция возвращает Y шкалу данного текстового элемента. Она может быть изменена на layer_text_yscale.

[Сигнатура и параметры layer_text_get_yscale](../API/Asset_Management-Rooms.md#layer_text_get_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_get_yscale.htm)

<a id="p-ba8dafb3a47f"></a>

## layer_text_halign

Эта функция изменяет горизонтальное соединение данного текстового элемента. Вы можете предоставить любую из следующих постоянных:

[Сигнатура и параметры layer_text_halign](../API/Asset_Management-Rooms.md#layer_text_halign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_halign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_halign.htm)

<a id="p-0f41b7f94226"></a>

## layer_text_linespacing

Эта функция изменяет расстояние между линией данного текстового элемента. Это пространство (в пикселях), добавленное между каждой линией в отображаемой строки.

[Сигнатура и параметры layer_text_linespacing](../API/Asset_Management-Rooms.md#layer_text_linespacing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_linespacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_linespacing.htm)

<a id="p-b5d682413265"></a>

## layer_text_origin

Эта функция изменяет основу данного элемента текста.

[Сигнатура и параметры layer_text_origin](../API/Asset_Management-Rooms.md#layer_text_origin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_origin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_origin.htm)

<a id="p-564924605118"></a>

## layer_text_paragraphspacing

Эта функция изменяет интервал между пунктами данного элемента текста.

[Сигнатура и параметры layer_text_paragraphspacing](../API/Asset_Management-Rooms.md#layer_text_paragraphspacing)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_paragraphspacing.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_paragraphspacing.htm)

<a id="p-e8511f12f003"></a>

## layer_text_text

Эта функция изменяет текст данного элемента текста. Вы предлагаете текст элемента для изменения, и строки, которая должна быть указана на элементе.

[Сигнатура и параметры layer_text_text](../API/Asset_Management-Rooms.md#layer_text_text)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_text.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_text.htm)

<a id="p-b293ce14a318"></a>

## layer_text_valign

Эта функция изменяет вертикальное соединение данного текстового элемента. Вы можете предоставить любую из следующих постоянных:

[Сигнатура и параметры layer_text_valign](../API/Asset_Management-Rooms.md#layer_text_valign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_valign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_valign.htm)

<a id="p-761df035818c"></a>

## layer_text_wrap

Эта функция позволяет или отключает упаковку текста в данном элементе текста. При включении текст перемещается на следующую строку, когда ширина текущей линии превышает ширину рамы.

[Сигнатура и параметры layer_text_wrap](../API/Asset_Management-Rooms.md#layer_text_wrap)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrap.htm)

<a id="p-8e7ca518801e"></a>

## layer_text_wrapmode

Эта функция меняет режим укладки данного текстового элемента. В IDE это присутствует в качестве варианта "Split слов".

[Сигнатура и параметры layer_text_wrapmode](../API/Asset_Management-Rooms.md#layer_text_wrapmode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrapmode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_wrapmode.htm)

<a id="p-3445f6e5d9c5"></a>

## layer_text_x

Эта функция изменяет положение X (горизонтальное) данного текстового элемента. Обратите внимание, что позиция X текста будет компенсирована значением x родства элемента.

[Сигнатура и параметры layer_text_x](../API/Asset_Management-Rooms.md#layer_text_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_x.htm)

<a id="p-e48ddd5adea8"></a>

## layer_text_xorigin

Эта функция меняет X-отрицательный элемент.

[Сигнатура и параметры layer_text_xorigin](../API/Asset_Management-Rooms.md#layer_text_xorigin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xorigin.htm)

<a id="p-59eeeba1496c"></a>

## layer_text_xscale

Эта функция изменяет горизонтальную шкалу данного текстового элемента. 1 является стандартной шкалой.

[Сигнатура и параметры layer_text_xscale](../API/Asset_Management-Rooms.md#layer_text_xscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_xscale.htm)

<a id="p-3acc8175c30a"></a>

## layer_text_y

Эта функция изменяет положение Y (вертикальное) данного текстового элемента. Обратите внимание, что позиция Y текста будет компенсирована значением y происхождения элемента.

[Сигнатура и параметры layer_text_y](../API/Asset_Management-Rooms.md#layer_text_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_y.htm)

<a id="p-241e5bf545ee"></a>

## layer_text_yorigin

Эта функция изменяет Y-образное значение данного текстового элемента.

[Сигнатура и параметры layer_text_yorigin](../API/Asset_Management-Rooms.md#layer_text_yorigin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yorigin.htm)

<a id="p-8d6906350fa0"></a>

## layer_text_yscale

Эта функция изменяет вертикальную шкалу данного текстового элемента. 1 является стандартной шкалой.

[Сигнатура и параметры layer_text_yscale](../API/Asset_Management-Rooms.md#layer_text_yscale)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Text_Functions/layer_text_yscale.htm)

<a id="p-9e5e521c5ea8"></a>

## Tile Map Elements

Картофель — это коллекция плиток из плитки, которые считаются на одной глубине в комнате.

Разделы страницы — Tile Data "Blob", Tile Map Bit Mask, Calculating the Mask Bits, Function Reference, Editing Tile Map Elements, Editing Individual Tiles.

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| tile_rotate | — | Используется для установки/получения вращенного бита от блёстка. |
| tile_mirror | — | Используется для установки/сделания зеркала бита из плиточных данных. |
| tile_flip | — | Используется для установки/сделания части щёлка плитки. |
| tile_index_mask | — | Специальная константа, которая для "и-"инг с данными о плитках, дрожит для извлечения 19 бита индекса плитки. |

Он может быть визуализирован как сетка, в которой каждая ячейка хранит некоторые данные о плитке: индекс плитки, который следует нарисовать в этой клетке, а также как его следует нарисовать (вращенный, перевернутый и/или зеркальный).

Каждая картонная карта имеет свой собственный уникальный идентификатор элемента и свойства.

При работе с плиткой вы используете несколько вещей, которые связаны друг с другом, следующим образом:

ПРИМЕЧАНИЕ В Room Editor вы можете ограничиться одной карточкой плитки на слой, которая создается, когда вы добавляете слоёв, но при работе с ними в коде, вы можете иметь несколько карт плитки, отнесенных к слою.

Примечание, помимо маски на картонную карту, есть также глобальная. Эти два варианта "и"-заправлены &amp; вместе внутри GameMaker, прежде чем они будут использованы для рисования.

ПРИМЕЧАНИЕ: Более подробную информацию о том, как работать с бинарными и битовыми масками, см. в разделе &amp;quot; Битуэлли операторы &amp;quot; .

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/Tile_Map_Layers.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/Tile_Map_Layers.htm)

<a id="p-10a22544d3d3"></a>

## layer_tilemap_create

С этой функцией можно присвоить элемент плитки слою, который будет использоваться в качестве картошки в вашем проекте.

[Сигнатура и параметры layer_tilemap_create](../API/Asset_Management-Rooms.md#layer_tilemap_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_create.htm)

<a id="p-36d3dee8402b"></a>

## layer_tilemap_destroy

Эта функция уничтожит данный элемент картофеля.

[Сигнатура и параметры layer_tilemap_destroy](../API/Asset_Management-Rooms.md#layer_tilemap_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_destroy.htm)

<a id="p-a560e9c93567"></a>

## layer_tilemap_exists

Вы можете использовать эту функцию, чтобы проверить и проверить, существует ли элемент картофелины на любом данном слое.

[Сигнатура и параметры layer_tilemap_exists](../API/Asset_Management-Rooms.md#layer_tilemap_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_exists.htm)

<a id="p-c63308523a08"></a>

## layer_tilemap_get_colmask

Эта функция получает спрайт, используемый в качестве маски обнаружения столкновения для данного элемента картофеля.

[Сигнатура и параметры layer_tilemap_get_colmask](../API/Asset_Management-Rooms.md#layer_tilemap_get_colmask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_colmask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_colmask.htm)

<a id="p-c95df2d6ffa8"></a>

## layer_tilemap_get_id

Эта функция может использоваться для извлечения уникального идентификатора элемента картофеля на слое.

[Сигнатура и параметры layer_tilemap_get_id](../API/Asset_Management-Rooms.md#layer_tilemap_get_id)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_id.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_get_id.htm)

<a id="p-b5cbfdf0da48"></a>

## layer_tilemap_set_colmask

Эта функция устанавливает спринтное изображение, которое должно использоваться в качестве маски обнаружения столкновения для данного элемента картофеля.

[Сигнатура и параметры layer_tilemap_set_colmask](../API/Asset_Management-Rooms.md#layer_tilemap_set_colmask)

Разделы страницы — Usage Notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_set_colmask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/layer_tilemap_set_colmask.htm)

<a id="p-027bb288ee67"></a>

## tile_get_empty

Эта функция может использоваться для проверки того, является ли данный набор данных о плитках пустой плиткой или нет.

[Сигнатура и параметры tile_get_empty](../API/Asset_Management-Rooms.md#tile_get_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_empty.htm)

<a id="p-a9cc6df65b6e"></a>

## tile_get_flip

Эта функция может использоваться для проверки того, была ли в данном наборе данных из плитки перевернута плитка или нет.

[Сигнатура и параметры tile_get_flip](../API/Asset_Management-Rooms.md#tile_get_flip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_flip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_flip.htm)

<a id="p-e2a879f0f631"></a>

## tile_get_index

Эта функция может использоваться для получения индекса плитки (положение плитки в виде плитки) на основе набора данных о плитке.

[Сигнатура и параметры tile_get_index](../API/Asset_Management-Rooms.md#tile_get_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_index.htm)

<a id="p-c19ca527ba21"></a>

## tile_get_mirror

Эта функция может использоваться для проверки того, была ли в данном наборе данных по плитке зеркально сделана или нет.

[Сигнатура и параметры tile_get_mirror](../API/Asset_Management-Rooms.md#tile_get_mirror)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_mirror.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_mirror.htm)

<a id="p-27a9016740ab"></a>

## tile_get_rotate

Эта функция может использоваться для проверки того, был ли в данном наборе данных по плитке поворачивается плитка на 90 градусов.

[Сигнатура и параметры tile_get_rotate](../API/Asset_Management-Rooms.md#tile_get_rotate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_rotate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_get_rotate.htm)

<a id="p-789804bf206c"></a>

## tile_set_empty

Эта функция может использоваться для установки определенного набора данных о плитках в качестве пустой плитки.

[Сигнатура и параметры tile_set_empty](../API/Asset_Management-Rooms.md#tile_set_empty)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_empty.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_empty.htm)

<a id="p-83b60c218a21"></a>

## tile_set_flip

Эта функция может использоваться для установки определенного набора данных для перевертки плитки или нет.

[Сигнатура и параметры tile_set_flip](../API/Asset_Management-Rooms.md#tile_set_flip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_flip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_flip.htm)

<a id="p-de20e24bab02"></a>

## tile_set_index

Эта функция может использоваться для установления индекса плитки (положение плитки в виде плитки) для набора данных о плитке.

[Сигнатура и параметры tile_set_index](../API/Asset_Management-Rooms.md#tile_set_index)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_index.htm)

<a id="p-ce08f993f54f"></a>

## tile_set_mirror

Эта функция может использоваться для установки определенного набора данных о плитках, чтобы зеркально отразить плитку или нет.

[Сигнатура и параметры tile_set_mirror](../API/Asset_Management-Rooms.md#tile_set_mirror)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_mirror.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_mirror.htm)

<a id="p-7aaff48af1f5"></a>

## tile_set_rotate

Функция служит для установки определенного набора данных о плитке, чтобы повернуть плитку на 90 градусов или нет. Вы даете данные о плитке, которые могут быть извлечены с помощью функции tilemap_get(), а затем устанавливает аргумент о вращении либо true, если вы хотите, чтобы плитка поворачивалась, либо false, если вы хотите, чтобы плитка находилась в невращаемом состоянии.

[Сигнатура и параметры tile_set_rotate](../API/Asset_Management-Rooms.md#tile_set_rotate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_rotate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tile_set_rotate.htm)

<a id="p-e84feb883538"></a>

## tilemap_clear

Используя эту функцию, вы можете очистить/ установить всю плитку на данной картошке.

[Сигнатура и параметры tilemap_clear](../API/Asset_Management-Rooms.md#tilemap_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_clear.htm)

<a id="p-17a9d62a4cf2"></a>

## tilemap_get

Используя эту функцию, вы можете получить данные о плитке из клетки элемента картофеля.

[Сигнатура и параметры tilemap_get](../API/Asset_Management-Rooms.md#tilemap_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get.htm)

<a id="p-00c76ddc43a0"></a>

## tilemap_get_at_pixel

Используя эту функцию, вы можете получить данные о плитке с точки зрения (в пределах комнаты) элемента картофеля.

[Сигнатура и параметры tilemap_get_at_pixel](../API/Asset_Management-Rooms.md#tilemap_get_at_pixel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_at_pixel.htm)

<a id="p-513d6363bd87"></a>

## tilemap_get_cell_x_at_pixel

Используя эту функцию, вы можете получить положение оси x отдельной карточной клетки, дав относительное положение оси x в комнате.

[Сигнатура и параметры tilemap_get_cell_x_at_pixel](../API/Asset_Management-Rooms.md#tilemap_get_cell_x_at_pixel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_x_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_x_at_pixel.htm)

<a id="p-fee44d0f8fc1"></a>

## tilemap_get_cell_y_at_pixel

Используя эту функцию, вы можете получить ось y индивидуального картографического клетка, дав относительное положение y в комнате.

[Сигнатура и параметры tilemap_get_cell_y_at_pixel](../API/Asset_Management-Rooms.md#tilemap_get_cell_y_at_pixel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_y_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_cell_y_at_pixel.htm)

<a id="p-cd9fac5c12ac"></a>

## tilemap_get_frame

Поскольку плитка может быть анимирована, иногда полезно знать, какая из кадра в настоящее время нарисуется и реагирует соответственно, так что с этой функцией вы можете получить текущий кадр индекс для данной картофелины.

[Сигнатура и параметры tilemap_get_frame](../API/Asset_Management-Rooms.md#tilemap_get_frame)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_frame.htm)

<a id="p-84dab3068e0c"></a>

## tilemap_get_global_mask

Эта функция возвращает глобальное значение бит-маски, которое используется для всех картонных карт.

[Сигнатура и параметры tilemap_get_global_mask](../API/Asset_Management-Rooms.md#tilemap_get_global_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_global_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_global_mask.htm)

<a id="p-6251eb2b8905"></a>

## tilemap_get_height

Используя эту функцию, вы можете получить высоту (в клетках) элемента картофеля.

[Сигнатура и параметры tilemap_get_height](../API/Asset_Management-Rooms.md#tilemap_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_height.htm)

<a id="p-09e7fe4f7bf2"></a>

## tilemap_get_mask

Эта функция возвращает значение бита в маске для данной картофелины.

[Сигнатура и параметры tilemap_get_mask](../API/Asset_Management-Rooms.md#tilemap_get_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_mask.htm)

<a id="p-4489c9de234f"></a>

## tilemap_get_tile_height

Используя эту функцию, вы можете получить высоту (в пикселях) каждой плиточной клетки элемента картофеля.

[Сигнатура и параметры tilemap_get_tile_height](../API/Asset_Management-Rooms.md#tilemap_get_tile_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_height.htm)

<a id="p-7b70e8498928"></a>

## tilemap_get_tile_width

Используя эту функцию, вы можете получить ширину (в пикселях) каждой плиточной клетки элемента картофеля.

[Сигнатура и параметры tilemap_get_tile_width](../API/Asset_Management-Rooms.md#tilemap_get_tile_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tile_width.htm)

<a id="p-7e8b4552fe5d"></a>

## tilemap_get_tileset

Используя эту функцию, вы можете получить идентификатор актива Tile Set, присвоенного данному элементу картофеля на слое.

[Сигнатура и параметры tilemap_get_tileset](../API/Asset_Management-Rooms.md#tilemap_get_tileset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tileset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_tileset.htm)

<a id="p-c6387b52e2e0"></a>

## tilemap_get_width

Используя эту функцию, вы можете получить ширину (в клетках) элемента картофеля.

[Сигнатура и параметры tilemap_get_width](../API/Asset_Management-Rooms.md#tilemap_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_width.htm)

<a id="p-48f05fd613d3"></a>

## tilemap_get_x

Используя эту функцию, вы можете получить x положение (в комнате) элемента картофеля.

[Сигнатура и параметры tilemap_get_x](../API/Asset_Management-Rooms.md#tilemap_get_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_x.htm)

<a id="p-b4aa16837d2e"></a>

## tilemap_get_y

Используя эту функцию, вы можете получить положение y (в комнате) элемента картофеля.

[Сигнатура и параметры tilemap_get_y](../API/Asset_Management-Rooms.md#tilemap_get_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_get_y.htm)

<a id="p-0efd9adf4124"></a>

## tilemap_set

Функция служит для установки любой клетки (grid квадрат) в элементе картофеля на слое на новую плитку. Вы даете ID элемента картона (который вы получаете, когда создаёте элемент картона с использованием функции layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и затем данные о плитке для установки, а также положение в картошке.

[Сигнатура и параметры tilemap_set](../API/Asset_Management-Rooms.md#tilemap_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set.htm)

<a id="p-014aa4416089"></a>

## tilemap_set_at_pixel

Функция служит для установки клетки в элементе картофелины на слое на новую плитку с использованием фактического положения плитки для изменения внутри комнаты. Вы даете никельному элементу карты идентификатор (который вы получаете, когда создаёте элемент картонной карты с использованием функции layer_tilemap_create() или когда вы используете функцию layer_tilemap_get_id()), и затем тарные данные для установки, а также положение в комнате.

[Сигнатура и параметры tilemap_set_at_pixel](../API/Asset_Management-Rooms.md#tilemap_set_at_pixel)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_at_pixel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_at_pixel.htm)

<a id="p-20d763eb46e2"></a>

## tilemap_set_global_mask

Эта функция устанавливает Tile Map Bit Mask для всех карт в игре.

[Сигнатура и параметры tilemap_set_global_mask](../API/Asset_Management-Rooms.md#tilemap_set_global_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_global_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_global_mask.htm)

<a id="p-cb0f0b9db8e5"></a>

## tilemap_set_height

Эта функция может использоваться для изменения размера элемента картофеля.

[Сигнатура и параметры tilemap_set_height](../API/Asset_Management-Rooms.md#tilemap_set_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_height.htm)

<a id="p-3db371a75d0f"></a>

## tilemap_set_mask

Эта функция устанавливает для одной картонной карты "Tile Map Bit Mask".

[Сигнатура и параметры tilemap_set_mask](../API/Asset_Management-Rooms.md#tilemap_set_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_mask.htm)

<a id="p-20a9a81faf43"></a>

## tilemap_set_width

Эта функция может использоваться для изменения размера элемента картофеля.

[Сигнатура и параметры tilemap_set_width](../API/Asset_Management-Rooms.md#tilemap_set_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_set_width.htm)

<a id="p-1e21a883fe63"></a>

## tilemap_tileset

Используя эту функцию, вы можете изменить набор плиток, присвоенный данному элементу картона на слое.

[Сигнатура и параметры tilemap_tileset](../API/Asset_Management-Rooms.md#tilemap_tileset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_tileset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_tileset.htm)

<a id="p-2f0251fea5b6"></a>

## tilemap_x

Эта функция контролирует положение вдоль оси x помещения элемента картофеля актива на слое.

[Сигнатура и параметры tilemap_x](../API/Asset_Management-Rooms.md#tilemap_x)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_x.htm)

<a id="p-acdf839c4f41"></a>

## tilemap_y

Эта функция контролирует положение вдоль оси y помещения элемента картофеля актива на слое.

[Сигнатура и параметры tilemap_y](../API/Asset_Management-Rooms.md#tilemap_y)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/Tile_Map_Layers/tilemap_y.htm)

<a id="p-da7238745bf3"></a>

## UI Layers

Для уровней ИП предусмотрены следующие функции:

Функции Flex Group, которые вы можете использовать на узле, см.: Flex Goundation

Информацию о режиме работы и редактировании слоев UI см. в UI Systems in Runtime

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/UI_Layers/layer_get_flexpanel_node-copy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/UI_Layers/layer_get_flexpanel_node-copy.htm)

<a id="p-0abffc1ba426"></a>

## layer_get_flexpanel_node

Эта функция принимает название слоя как строку. Если слой является слоем UI, он возвращает Flex Place узел для корневого слоя UI, а в противном случае возвратит undefined.

[Сигнатура и параметры layer_get_flexpanel_node](../API/Asset_Management-Rooms.md#layer_get_flexpanel_node)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/UI_Layers/layer_get_flexpanel_node.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/UI_Layers/layer_get_flexpanel_node.htm)

<a id="p-7a9d2b49c946"></a>

## room

Эта переменная содержит идентификатор для текущей комнаты, в которой работает ваша игра. Это не только переменная считывания, но и изменение этого не изменит идентификатор для текущей комнаты, а изменит комнату, чтобы она соответствовала идентификатору, на который вы установили переменную.

Примечание Идентификационные номера комнаты не основаны на их заказе в Asset Browser или в Менеджере комнаты, и поэтому вам следует избегать прямого указания числа. Вместо этого используйте константу комнаты для актива, который вы хотите указать (который является просто его именем) или получить ее через функцию.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room.htm)

<a id="p-2737ff3f9c9c"></a>

## room_add

Эта функция создает новый, пустой, комнатный и добавляет его в вашу игру, возвращая свой индекс для хранения в переменной для всех дополнительных кодов, которые касаются этой комнаты.

[Сигнатура и параметры room_add](../API/Asset_Management-Rooms.md#room_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_add.htm)

<a id="p-9b3c46bfc153"></a>

## room_assign

Эта функция копирует один номер в другой, удаляя все образцы объекта, плитки и т.д. из комнаты, которую копируют, и полностью заменяет их содержимым новой комнаты.

[Сигнатура и параметры room_assign](../API/Asset_Management-Rooms.md#room_assign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_assign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_assign.htm)

<a id="p-00a4ead8186d"></a>

## room_duplicate

Эта функция дублирует данный зал и возвращает указатель дубликата, который используется во всех дополнительных звонках для ссылки на новый зал.

[Сигнатура и параметры room_duplicate](../API/Asset_Management-Rooms.md#room_duplicate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_duplicate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_duplicate.htm)

<a id="p-70fd94683e64"></a>

## room_exists

Эта функция проверяет наличие или отсутствие данного помещения.

[Сигнатура и параметры room_exists](../API/Asset_Management-Rooms.md#room_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_exists.htm)

<a id="p-d6273e112012"></a>

## room_first

Эта переменная возвращает индекс самого первого зала в игре (это определяется порядком, в котором комнаты появляются в менеджере комнат, а не порядком их создания).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_first.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_first.htm)

<a id="p-6dbc37f96d72"></a>

## room_get_camera

Эта функция получает уникальный идентификатор камеры, присвоенный конкретному виду в комнате, кроме текущего.

[Сигнатура и параметры room_get_camera](../API/Asset_Management-Rooms.md#room_get_camera)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_camera.htm)

<a id="p-16be234d4623"></a>

## room_get_info

Эта функция получает информацию о помещении из хранилища или живую информацию либо в текущей комнате, либо в постоянной комнате, и возвращает информацию как struct. Вы можете исключить информацию из данного факультативного аргумента.

[Сигнатура и параметры room_get_info](../API/Asset_Management-Rooms.md#room_get_info)

Разделы страницы — Room Info, Instance Info, Layer Info, View Info, Layer Element Info.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_info.htm)

<a id="p-2c4064aec17c"></a>

## room_get_name

Эта функция возвращает название данного помещения как строки.

[Сигнатура и параметры room_get_name](../API/Asset_Management-Rooms.md#room_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_name.htm)

<a id="p-4caa2177b434"></a>

## room_get_viewport

Эта функция позволяет получить подробности о порте просмотра в комнате, не относящейся к нынешнему.

[Сигнатура и параметры room_get_viewport](../API/Asset_Management-Rooms.md#room_get_viewport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_viewport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_get_viewport.htm)

<a id="p-9f8269458d42"></a>

## room_goto

Эта функция позволяет вам посещать любую комнату в вашем игровом проекте, независимо от того, создана ли она с помощью кода или Asset Browser. Вы предоставляете индекс комнаты (в переменной для имени комнаты, или как переменная, возвращенная с функции room_add()).

[Сигнатура и параметры room_goto](../API/Asset_Management-Rooms.md#room_goto)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto.htm)

<a id="p-f1e95d8b121d"></a>

## room_goto_next

С помощью функции можно отправиться в следующую комнату, указанную в списке менеджера комнаты во время составления игры. Если эта комната не существует, будет допущена ошибка и игра будет вынуждена закрыться.

[Сигнатура и параметры room_goto_next](../API/Asset_Management-Rooms.md#room_goto_next)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_next.htm)

<a id="p-f107b3219ebe"></a>

## room_goto_previous

С помощью функции можно отправиться в прежнюю комнату, указанную в списке менеджера комнаты в момент составления игры. Если эта комната не существует, будет допущена ошибка и игра будет вынуждена закрыться.

[Сигнатура и параметры room_goto_previous](../API/Asset_Management-Rooms.md#room_goto_previous)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_previous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_goto_previous.htm)

<a id="p-62d236822df5"></a>

## room_height

Эта переменная содержит высоту текущего помещения в пикселях. Вы можете изменить эту переменную, чтобы изменить высоту комнаты в любое время, и изменения будут применяться к нижней части комнаты, поскольку происхождение считается верхним левым углом.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_height.htm)

<a id="p-6fcc0b728ecf"></a>

## room_instance_add

Эта функция добавляет объектный пример к любой комнате, кроме текущей, в любом положении в этой комнате.

[Сигнатура и параметры room_instance_add](../API/Asset_Management-Rooms.md#room_instance_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_add.htm)

<a id="p-95a5026f0960"></a>

## room_instance_clear

Эта функция позволит очистить помещение из всех образцов объекта (в случае снимаемых объектов не требуется никаких уничтожающих событий).

[Сигнатура и параметры room_instance_clear](../API/Asset_Management-Rooms.md#room_instance_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_instance_clear.htm)

<a id="p-df2ecf00d361"></a>

## room_last

Эта переменная содержит идентификатор для последней комнаты в игре (это определяется порядком, в котором комнаты появляются в Менеджере Комнаты, а не порядком, в котором они были созданы).

ПРИМЕЧАНИЕ Эта переменная не будет распознавать и учитывать помещения, которые были добавлены динамическо с использованием room_add или room_duplicate.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_last.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_last.htm)

<a id="p-a10c88fc2871"></a>

## room_next

С помощью функции можно получить комнату после ввода комнаты в функцию.

[Сигнатура и параметры room_next](../API/Asset_Management-Rooms.md#room_next)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_next.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_next.htm)

<a id="p-eb9ed095e389"></a>

## room_persistent

Эта переменная может использоваться для получения и установки постоянного флага для текущей комнаты.

В случае установки на номер true комната считается стойкой, и в этом случае каждый раз, когда вы выходите из комнаты и возвращаетесь назад, состояние объектов в этой комнате будет поддерживаться.

ПРИМЕЧАНИЕ Устойчивый номер использует гораздо больше памяти, чем обычный номер, и не рекомендуется иметь слишком много таких мест в вашей игре.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_persistent.htm)

<a id="p-0761781b6758"></a>

## room_previous

С помощью функции можно получить комнату до ввода комнаты в функцию.

[Сигнатура и параметры room_previous](../API/Asset_Management-Rooms.md#room_previous)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_previous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_previous.htm)

<a id="p-3bc22574da25"></a>

## room_restart

Эта функция будет вновь включена в текущий зал, как если бы он был только что введён. Обратите внимание, что комната не будет возобновляться до конца события, где была названа функция, так что любой код после этого будет все равно включен, если в том же случае.

[Сигнатура и параметры room_restart](../API/Asset_Management-Rooms.md#room_restart)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_restart.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_restart.htm)

<a id="p-86bba02233dc"></a>

## room_set_camera

Эта функция отбирает камеру для конкретного просмотрового портала в комнате, кроме текущего.

[Сигнатура и параметры room_set_camera](../API/Asset_Management-Rooms.md#room_set_camera)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_camera.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_camera.htm)

<a id="p-3ac65ed00ece"></a>

## room_set_height

Эта функция изменяет (или меняет) высоту любой комнаты в вашей игре, кроме текущей.

[Сигнатура и параметры room_set_height](../API/Asset_Management-Rooms.md#room_set_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_height.htm)

<a id="p-7cb70b61df3d"></a>

## room_set_persistent

Эта функция изменяет (или наборы) стойкость любой комнаты в вашей игре, кроме текущей.

[Сигнатура и параметры room_set_persistent](../API/Asset_Management-Rooms.md#room_set_persistent)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_persistent.htm)

<a id="p-0b2e99528516"></a>

## room_set_view_enabled

Эта функция позволяет (true) или отключает (false) просмотр в любой из комнат в вашей игре, за исключением текущего.

[Сигнатура и параметры room_set_view_enabled](../API/Asset_Management-Rooms.md#room_set_view_enabled)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_view_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_view_enabled.htm)

<a id="p-511bd43ebeef"></a>

## room_set_viewport

Эта функция определяет свойства смотрового портала для любой комнаты в вашей игре, кроме текущей.

[Сигнатура и параметры room_set_viewport](../API/Asset_Management-Rooms.md#room_set_viewport)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_viewport.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_viewport.htm)

<a id="p-d3fe26f057a5"></a>

## room_set_width

Эта функция изменяет (или меняет) ширину любой комнаты в вашей игре, кроме текущей.

[Сигнатура и параметры room_set_width](../API/Asset_Management-Rooms.md#room_set_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_set_width.htm)

<a id="p-85320275a662"></a>

## room_speed

Эта переменная содержит скорость работы всех комнат (и игры) в игровых рамах в секунду. Заметьте, что это НЕ FPS (рамки в секунду), а скорее число игровых шагов, которые GameMaker попытается поддерживать каждую секунду.

Эта переменная поддерживается только для поддержки наследия, и ее следует использовать не потому, что она больше не устанавливает скорость для одной комнаты, а для комнат ВСЕ в игре. Для изменения скорости игры вы должны использовать функцию game_set_speed().

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_speed.htm)

<a id="p-331bbdca6651"></a>

## room_width

Эта переменная содержит ширину текущей комнаты в пикселях. Вы можете изменить эту переменную, чтобы изменить ширину комнаты в любое время.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Rooms/room_width.htm)
