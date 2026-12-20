# Asset Management / Sprites

[Все разделы](../Темы.md)

<a id="p-c7928df68fef"></a>

## Nine Slice Functions

В дополнение к разделу Девяти Слэйс в Sprite Editor, GameMaker предусматривается функция для установки свойств Девять Слэйтов для скрипчатых изображений в режиме работы. Перед чтением этих функций рекомендуется прочитать эту страницу, чтобы получить представление о методе Девяти Спликов.

Разделы страницы — Drawing Nine Slice Sprites.

Следующие функции могут использоваться для извлечения и изменения свойств Nine Slice для sprite implication applicate в рабочее время:

Эти функции используют девятый срез struct, и вы можете прочитать содержание этого struct на этой странице.

Не существует отдельных функций для рисования скрипчатых изображений, поскольку они работают с существующими функциями рисунка рисунков (кроме функций, которые рисуют только часть спрайтного изображения или искажают его, например draw_sprite_part() или draw_sprite_pos()).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Nine_Slice_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Nine_Slice_Functions.htm)

<a id="p-bcfec2629289"></a>

## Nine Slice Struct

Nine Slice struct может быть создана с помощью sprite_nineslice_create(), или извлечена из спрайта изображения с использованием sprite_get_nineslice(). Этот struct будет содержать свойства, которые могут быть изменены и применены к спрайтному снимку с использованием sprite_set_nineslice().

Разделы страницы — Tile Modes.

В случае получения изображения спрайта изменение значений в этом struct повлияет на оригинальное изображение спрайта.

В этом struct году будут иметься следующие свойства:

Режим подвода каждого куска можно прочитать или модифицировать с использованием этих констант в качестве индекса массива:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Nine_Slice_Struct.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Nine_Slice_Struct.htm)

<a id="p-ee0858f9ec33"></a>

## Animation

При работе с скелетными анимациями, созданными с помощью Spine, вы можете иметь несколько анимаций на спрайт, и как таковые вы должны иметь возможность переключаться между ними в соответствующее время игры. Для того чтобы помочь вам это, GameMaker обеспечивает следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/Animation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/Animation.htm)

<a id="p-a36d49c5425b"></a>

## skeleton_animation_clear

Эта функция очистит от всех анимационных анимационных анимационных треков, готовых к перестановке.

[Сигнатура и параметры skeleton_animation_clear](../API/Asset_Management-Sprites.md#skeleton_animation_clear)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_clear.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_clear.htm)

<a id="p-996501429f97"></a>

## skeleton_animation_get

С помощью функции можно получить текущий набор анимации, используемый вашим скелетным анимационным изображением. Возвратное значение является струной, которое будет названием набора, как вы определили его в вашей скелетной анимации.

[Сигнатура и параметры skeleton_animation_get](../API/Asset_Management-Sprites.md#skeleton_animation_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get.htm)

<a id="p-dc198202a298"></a>

## skeleton_animation_get_duration

Эта функция возвращает время, необходимое для работы данного анимации, прежде чем вернуть его в начало. Отчётное значение находится в секундах.

[Сигнатура и параметры skeleton_animation_get_duration](../API/Asset_Management-Sprites.md#skeleton_animation_get_duration)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_duration.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_duration.htm)

<a id="p-9d548947a4ec"></a>

## skeleton_animation_get_event_frames

Функция служит для извлечения всех рам для данного события в данной анимации. Вы подаете скелетное имя (как строки, как определено в программе, используемой для создания анимации, или как возвращено с помощью функции skeleton_animation_get()) и имени события.

[Сигнатура и параметры skeleton_animation_get_event_frames](../API/Asset_Management-Sprites.md#skeleton_animation_get_event_frames)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_event_frames.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_event_frames.htm)

<a id="p-cf373531ea9f"></a>

## skeleton_animation_get_ext

Эта функция возвращает название набора анимации, используемого в настоящее время по указанному номеру трека (как установлено функцией skeleton_animation_set_ext).

[Сигнатура и параметры skeleton_animation_get_ext](../API/Asset_Management-Sprites.md#skeleton_animation_get_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_ext.htm)

<a id="p-68e6b37677a2"></a>

## skeleton_animation_get_frame

Эта функция возвращает рамное число анимации на заданной анимации. Функция возвращается -1, если анимация не установлена для конкретной анимации.

[Сигнатура и параметры skeleton_animation_get_frame](../API/Asset_Management-Sprites.md#skeleton_animation_get_frame)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frame.htm)

<a id="p-04f5a017beff"></a>

## skeleton_animation_get_frames

Функция служит для извлечения числа рамок, которые есть у любой скелетной анимации. Вы подаете скелетное имя (как строки, как определено в программе, используемой для создания анимации, или как возвращено с помощью функции skeleton_animation_get()), и функция возвращает рамы, которые она имеет как целое значение.

[Сигнатура и параметры skeleton_animation_get_frames](../API/Asset_Management-Sprites.md#skeleton_animation_get_frames)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frames.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_frames.htm)

<a id="p-cb64f5b3f21d"></a>

## skeleton_animation_get_position

Эта функция возвращает положение анимации на заданной анимации в диапазоне от 0 до 1. Таким образом вы можете получить положение трека в процентном соотношении, где значение 0 соответствует 0% и значение 1 до 100%.

[Сигнатура и параметры skeleton_animation_get_position](../API/Asset_Management-Sprites.md#skeleton_animation_get_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_get_position.htm)

<a id="p-1b5e3fcfc4ff"></a>

## skeleton_animation_is_finished

С помощью функции можно проверить, закончила ли текущая анимация скелета на заданной дорожке.

[Сигнатура и параметры skeleton_animation_is_finished](../API/Asset_Management-Sprites.md#skeleton_animation_is_finished)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_finished.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_finished.htm)

<a id="p-eba4bd9c3acf"></a>

## skeleton_animation_is_looping

С помощью функции можно проверить, установлена ли текущая анимация на данной дорожке для петли.

[Сигнатура и параметры skeleton_animation_is_looping](../API/Asset_Management-Sprites.md#skeleton_animation_is_looping)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_looping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_is_looping.htm)

<a id="p-ff2dad6dc087"></a>

## skeleton_animation_list

С помощью функции можно записать (прежний) список DS со всеми именами анимаций, включёнными как часть скелетного изображения. Имена будут быть струнами и затем могут быть использованы в других анимационных функциях для этих типов спрайта.

[Сигнатура и параметры skeleton_animation_list](../API/Asset_Management-Sprites.md#skeleton_animation_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_list.htm)

<a id="p-579cfd04d175"></a>

## skeleton_animation_mix

Эта функция устанавливает значение смеси между двумя наборами анимации, которые скелетная анимация объекта будет интерполироваться между.

[Сигнатура и параметры skeleton_animation_mix](../API/Asset_Management-Sprites.md#skeleton_animation_mix)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_mix.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_mix.htm)

<a id="p-03ab5fa2b03d"></a>

## skeleton_animation_set

Эта функция определяет анимацию, используемую скелетной анимацией спрайта, присвоенной объекту.

[Сигнатура и параметры skeleton_animation_set](../API/Asset_Management-Sprites.md#skeleton_animation_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set.htm)

<a id="p-120c4c56cd48"></a>

## skeleton_animation_set_ext

Эта функция присваивает данный анимационный набор скелетной анимации объекта данному номеру дорожки.

[Сигнатура и параметры skeleton_animation_set_ext](../API/Asset_Management-Sprites.md#skeleton_animation_set_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_ext.htm)

<a id="p-36261527b1e4"></a>

## skeleton_animation_set_frame

Эта функция будет определять анимацию, выделенную данной дорожке к раме, которую вы поставляете. Индекс рамы должен быть реальным значением между 0 и числом фреймов для анимации (что вы можете получить с помощью функции skeleton_animation_get_frames).

[Сигнатура и параметры skeleton_animation_set_frame](../API/Asset_Management-Sprites.md#skeleton_animation_set_frame)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_frame.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_frame.htm)

<a id="p-b7b13c31ac5c"></a>

## skeleton_animation_set_position

Эта функция будет устанавливать анимацию, отведенную данному треку, в положение, которое вы поставляете. Это положение должно быть реальным значением между 0 и 1.

[Сигнатура и параметры skeleton_animation_set_position](../API/Asset_Management-Sprites.md#skeleton_animation_set_position)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_position.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Animation/skeleton_animation_set_position.htm)

<a id="p-25e8ba937fa9"></a>

## Attachments

Skeleton Amimation sprite могут иметь "лотки", где вы можете поместить "прикрепления". Вложение - это просто изображение, которое может быть использовано в качестве реквизита спрайтного изображения, и помещается в слот, чтобы он двигался вместе с анимацией той части, где находится слот.

Этот раздел конкретно посвящен вложениям и их спрайтным изображениям, однако вы также можете установить прорези и получить информацию о них из функций, перечисленных на странице Слотов.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/Attachments.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/Attachments.htm)

<a id="p-906971c44e9e"></a>

## skeleton_attachment_create

Эта функция создает соединение для изображения скелетной анимации объекта в режиме работы с использованием sprite applicate из вашей игры.

[Сигнатура и параметры skeleton_attachment_create](../API/Asset_Management-Sprites.md#skeleton_attachment_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create.htm)

<a id="p-88f88eb752cb"></a>

## skeleton_attachment_create_colour

Эта функция создает соединение для изображения скелетной анимации объекта в режиме работы с использованием sprite изображения из вашей игры, смешанного с данным цветом и альфа-значением.

[Сигнатура и параметры skeleton_attachment_create_colour](../API/Asset_Management-Sprites.md#skeleton_attachment_create_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_create_colour.htm)

<a id="p-3387a29b225d"></a>

## skeleton_attachment_destroy

Эта функция уничтожает заказное соединение, созданное с помощью одной из функций skeleton_attachment_create/skeleton_attachment_create_colour или skeleton_attachment_replace/skeleton_attachment_replace_colour.

[Сигнатура и параметры skeleton_attachment_destroy](../API/Asset_Management-Sprites.md#skeleton_attachment_destroy)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_destroy.htm)

<a id="p-36a24435d1e5"></a>

## skeleton_attachment_exists

Данная функция возвращается, если на скелетном анимации имеется конкретное соединение с указанным именем.

[Сигнатура и параметры skeleton_attachment_exists](../API/Asset_Management-Sprites.md#skeleton_attachment_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_exists.htm)

<a id="p-3fbc2a2c7b7c"></a>

## skeleton_attachment_get

Используя эту функцию, вы можете получить имя (в виде строки) вложения для данного слота назначенного в настоящее время изображения скелетной анимации.

[Сигнатура и параметры skeleton_attachment_get](../API/Asset_Management-Sprites.md#skeleton_attachment_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_get.htm)

<a id="p-371a05d10f88"></a>

## skeleton_attachment_replace

Эта функция заменяет существующее конкретное соединение на скелетной анимации текущего объекта другим.

[Сигнатура и параметры skeleton_attachment_replace](../API/Asset_Management-Sprites.md#skeleton_attachment_replace)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace.htm)

<a id="p-3f0a8100d252"></a>

## skeleton_attachment_replace_colour

Эта функция заменяет существующее конкретное соединение на скелетном рисунке текущего объекта. Она также устанавливает цвет смеси, используемый при рисовании этого крепежа.

[Сигнатура и параметры skeleton_attachment_replace_colour](../API/Asset_Management-Sprites.md#skeleton_attachment_replace_colour)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace_colour.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_replace_colour.htm)

<a id="p-2a52e3ceda7a"></a>

## skeleton_attachment_set

С помощью функции можно установить вложение в заданное слот, где вы должны указать имена (в виде струн) слота и вложения.

[Сигнатура и параметры skeleton_attachment_set](../API/Asset_Management-Sprites.md#skeleton_attachment_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Attachments/skeleton_attachment_set.htm)

<a id="p-369faa88904f"></a>

## Bones

Как подразумевает название, скелетные анимационные изображения состоят из серии "костей", над которыми добавлена кожа для создания конечной анимации персонажей. Обычно вы хотите установить эти кости в программном обеспечении анимации (Spine) и затем экспортировать спрайтное изображение с набором уже набранных анимаций, чтобы вы могли просто переключиться между ними по мере необходимости.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/Bones.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/Bones.htm)

<a id="p-bbe6416a0fb9"></a>

## skeleton_bone_data_get

Эта функция получает информацию о преобразовании названной кости изображения скелетной анимации объекта.

[Сигнатура и параметры skeleton_bone_data_get](../API/Asset_Management-Sprites.md#skeleton_bone_data_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_get.htm)

<a id="p-9a101460f994"></a>

## skeleton_bone_data_set

Эта функция позволяет преобразовывать данные по названной кости скелетного анимации объекта.

[Сигнатура и параметры skeleton_bone_data_set](../API/Asset_Management-Sprites.md#skeleton_bone_data_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_data_set.htm)

<a id="p-0d944e57456c"></a>

## skeleton_bone_list

С помощью функции можно заполучить (прежний) список DS со всеми названиями костей, используемых как часть изображения скелетной анимации. Имена будут струны и затем могут быть использованы в других скелетных анимационных функциях для этих типов сперти изображения.

[Сигнатура и параметры skeleton_bone_list](../API/Asset_Management-Sprites.md#skeleton_bone_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_list.htm)

<a id="p-033607916825"></a>

## skeleton_bone_state_get

Эта функция собирает данные, связанные с преобразованием названной кости изображения скелетной анимации объекта.

[Сигнатура и параметры skeleton_bone_state_get](../API/Asset_Management-Sprites.md#skeleton_bone_state_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_get.htm)

<a id="p-f37a8c106143"></a>

## skeleton_bone_state_set

Эта функция собирает данные, связанные с преобразованием названной кости изображения скелетной анимации объекта.

[Сигнатура и параметры skeleton_bone_state_set](../API/Asset_Management-Sprites.md#skeleton_bone_state_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Bones/skeleton_bone_state_set.htm)

<a id="p-87518a3b07db"></a>

## Drawing And Miscellaneous

Следующие функции являются дополнительными инструментами для получения различных наборов данных о скелетной анимации:

Вы также можете использовать различные функции рисования, специально разработанные для этих типов спрайта (помимо обычных функций draw_sprite).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/Drawing_And_Miscellaneous.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/Drawing_And_Miscellaneous.htm)

<a id="p-f6f65cfec07c"></a>

## draw_enable_skeleton_blend_override

Эта функция определяет, автоматически ли переключается режим смеси по умолчанию, если в атласе скелетной анимации используется предварительно мультипликаемая альфа.

[Сигнатура и параметры draw_enable_skeleton_blend_override](../API/Asset_Management-Sprites.md#draw_enable_skeleton_blend_override)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blend_override.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blend_override.htm)

<a id="p-5ff74699621b"></a>

## draw_enable_skeleton_blendmodes

Эта функция используется для обеспечения возможности (true) или отключения (false) одноразового смешивания для скелетных изображений.

[Сигнатура и параметры draw_enable_skeleton_blendmodes](../API/Asset_Management-Sprites.md#draw_enable_skeleton_blendmodes)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blendmodes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_enable_skeleton_blendmodes.htm)

<a id="p-ca5f81880cd0"></a>

## draw_get_enable_skeleton_blend_override

Эта функция возвращает, автоматически ли переключается режим смеси по умолчанию, если атлас скелетной анимации использует предварительно мультипликаемый альфа.

[Сигнатура и параметры draw_get_enable_skeleton_blend_override](../API/Asset_Management-Sprites.md#draw_get_enable_skeleton_blend_override)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blend_override.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blend_override.htm)

<a id="p-de49a5c5f834"></a>

## draw_get_enable_skeleton_blendmodes

Данная функция возвращает, включены ли режим одноразового смешивания для скелетных спрайтов (true) или отключены (false).

[Сигнатура и параметры draw_get_enable_skeleton_blendmodes](../API/Asset_Management-Sprites.md#draw_get_enable_skeleton_blendmodes)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blendmodes.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_get_enable_skeleton_blendmodes.htm)

<a id="p-3e199c0a88ca"></a>

## draw_skeleton

Эта функция рисует скелетную анимацию.

[Сигнатура и параметры draw_skeleton](../API/Asset_Management-Sprites.md#draw_skeleton)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton.htm)

<a id="p-67c4210f15f6"></a>

## draw_skeleton_collision

Эта функция нарисует маски столкновения, связанные с данной скелетной анимацией. Вы поставляете скрипку основания, набор анимации для использования и раму для получения информации, и вы также можете установить свойства преобразования в соответствии с требованиями.

[Сигнатура и параметры draw_skeleton_collision](../API/Asset_Management-Sprites.md#draw_skeleton_collision)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_collision.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_collision.htm)

<a id="p-480dbfc2a0c2"></a>

## draw_skeleton_instance

Эта функция нарисует скелетную анимацию, отнесённую к конкретному объекту.

[Сигнатура и параметры draw_skeleton_instance](../API/Asset_Management-Sprites.md#draw_skeleton_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_instance.htm)

<a id="p-23bfa01975ca"></a>

## draw_skeleton_time

Эта функция нарисует указанную анимацию с использованием данной кожи в определенное время в анимации. Значение времени должно быть от 0 (начало) до конечной продолжительности анимации, которую вы можете найти с помощью функции skeleton_animation_get_duration().

[Сигнатура и параметры draw_skeleton_time](../API/Asset_Management-Sprites.md#draw_skeleton_time)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_time.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/draw_skeleton_time.htm)

<a id="p-787aa405804e"></a>

## skeleton_collision_draw_set

С помощью функции можно перемещаться (true) или выключаться (false), рисуя данные о столкновении для текущего скелетного изображения, используемого в объекте. Если это включено, то очерченный ящик и точная маска обнаружения столкновения будут нарисованы в виде контуров вокруг рисунка.

[Сигнатура и параметры skeleton_collision_draw_set](../API/Asset_Management-Sprites.md#skeleton_collision_draw_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_collision_draw_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_collision_draw_set.htm)

<a id="p-657eb200339b"></a>

## skeleton_get_bounds

Эта функция будет возвращать набор значений, связанных с любым определенным определённым окном для текущего установленного скелетного изображения. Вы подаете индексный номер для ограничивающего окна для получения деталей (вы можете получить общее число ограничивающих ящиков для sprite изображения с помощью функции skeleton_get_num_bounds()), и функция возвратит массив со следующими элементами:

[Сигнатура и параметры skeleton_get_bounds](../API/Asset_Management-Sprites.md#skeleton_get_bounds)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_bounds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_bounds.htm)

<a id="p-897e9a7c3ac5"></a>

## skeleton_get_minmax

Эта функция будет возвращать массив с общим предельным значением в коробке для всех отдельных окончающих коробок, приданных скелетному анимации. Вернутый массив будет состоять из 4 элементов:

[Сигнатура и параметры skeleton_get_minmax](../API/Asset_Management-Sprites.md#skeleton_get_minmax)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_minmax.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_minmax.htm)

<a id="p-aa18eb2f26be"></a>

## skeleton_get_num_bounds

Эта функция повторит число соединенных коробок, связанных с скелетным анимацией, присвоенным объектному случаю, осуществляющему код. Затем это может быть использовано вместе с функцией skeleton_get_bounds() для извлечения данных о каждом из решающих ящиков.

[Сигнатура и параметры skeleton_get_num_bounds](../API/Asset_Management-Sprites.md#skeleton_get_num_bounds)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_num_bounds.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Drawing_And_Miscellaneous/skeleton_get_num_bounds.htm)

<a id="p-bdd67ae27163"></a>

## Skeletal Animation

Функции в этом разделе предназначены только для использования с помощью спрайтных изображений, которые были импортированы из скелетного файла анимации (в частности, файлы JSON, которые экспортируются Spine) и могут использоваться для получения информации о активе анимации в вашей игре, а также для установки определенных свойств в анимацию. Эти функции могут использоваться вместе с обычными спрайтными функциями изображения и переменными, что позволяет вам (например) смешивать две скелетные анимации с использованием этих специальных функций при установлении шкалы изображения с использованием обычных переменных спрайте объекта (для дополнительной информации о переменных скрите объекта изображения см. здесь).

Разделы страницы — Tint Black Support.

Вы можете узнать больше о функциях для этих видов рисунков из следующих разделов:

МНОГИЕ функции скелетного изображения не принимают скрипчатого изображения или идентификатора объекта, поскольку они предполагают, что изображение скелета относится к текущему объекту (с помощью IDE или путем установки sprite_index). Это означает, что выполнение таких функций в другом контексте (например, глобальный сценарий или строитель) приведет к ошибке, поскольку в таких случаях нынешнее я не будет иметь скелетного спрайта.

ПРИМЕЧАНИЕ Дополнительная информация об импорте скелетных анимационных изображений, сделанных с помощью Spine, содержится в разделе &amp;quot; Импорт небитапных спрайт &amp;quot; .

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skeletal_Animation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skeletal_Animation.htm)

<a id="p-d9443c788480"></a>

## Skins

Каждая анимация скелета может иметь одну или несколько кожей. Это означает, что для создания двух или более символов можно использовать одну и ту же анимацию с различными графиками.

Для решения проблемы скелетной анимации шкуры используются следующие функции:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/Skins.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/Skins.htm)

<a id="p-e35b8b40d13a"></a>

## skeleton_skin_create

Эта функция создает новую кожа рабочего времени для скелетной анимации сперматозоидов через код.

[Сигнатура и параметры skeleton_skin_create](../API/Asset_Management-Sprites.md#skeleton_skin_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_create.htm)

<a id="p-00edd46cecc5"></a>

## skeleton_skin_get

С помощью скелетных анимационных изображений вы можете присвоить анимации отдельные текстуры (называемые "кожами"), используя одну анимацию для множества различных вещей. Эта функция возвращает название кожи (в качестве строки), которое в настоящее время присвоено скелетной анимации, которую вы используете.

[Сигнатура и параметры skeleton_skin_get](../API/Asset_Management-Sprites.md#skeleton_skin_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_get.htm)

<a id="p-c2d55d68bc60"></a>

## skeleton_skin_list

С помощью функции можно записать (прежний) список DS со всеми названиями кожи, включёнными в образ скелетной анимации. Имена будут быть струнами и затем могут быть использованы в других скелетных анимационных функциях кожи для этих типов серита.

[Сигнатура и параметры skeleton_skin_list](../API/Asset_Management-Sprites.md#skeleton_skin_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_list.htm)

<a id="p-632fdd9ff8d4"></a>

## skeleton_skin_set

Эта функция определяет кожу, используемую для рисования скелетной анимации.

[Сигнатура и параметры skeleton_skin_set](../API/Asset_Management-Sprites.md#skeleton_skin_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Skins/skeleton_skin_set.htm)

<a id="p-b7a3981b1b59"></a>

## Slots

Skeleton Amimation sprite могут иметь "лотки", где вы можете поместить "прикрепления". Вложение - это просто изображение, которое может быть использовано в качестве реквизита спрайтного изображения, и помещается в слот, чтобы он двигался вместе с анимацией той части, где находится слот.

Этот раздел посвящен конкретно слотам, их структуре и использованию, однако вы также можете установить вложения и получить информацию о них из перечисленных здесь функций.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/Slots.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/Slots.htm)

<a id="p-339f6aff2cc2"></a>

## skeleton_find_slot

С помощью функции можно найти те слоты, которые находятся в заданном положении пространства в спайн-спейне изображения, связанного с текущим случаем объекта. Вы создаете список DS и предоставляете его идентификатор вместе с x/y положение для проверки, и этот список будет населён строкой имени для каждого из имеющихся слотов вложения для спрайта (включая любые изменения вложения).

[Сигнатура и параметры skeleton_find_slot](../API/Asset_Management-Sprites.md#skeleton_find_slot)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_find_slot.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_find_slot.htm)

<a id="p-b628e71fcc0f"></a>

## skeleton_slot_alpha_get

С помощью функции можно получить значение альфа-отрезка вложения. Вы подаете имя слота (строка), и функция возвращает реальное значение для альфа между 0 и 1.

[Сигнатура и параметры skeleton_slot_alpha_get](../API/Asset_Management-Sprites.md#skeleton_slot_alpha_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_alpha_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_alpha_get.htm)

<a id="p-88a9586ad19f"></a>

## skeleton_slot_colour_get

С помощью функции можно получить цвет слота вложения. Вы подаете имя слота (строка), и функция возвращает целое значение для цвета.

[Сигнатура и параметры skeleton_slot_colour_get](../API/Asset_Management-Sprites.md#skeleton_slot_colour_get)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_get.htm)

<a id="p-c509e41e8917"></a>

## skeleton_slot_colour_set

С помощью функции можно установить цвет слота вложения и альфа, чтобы все изображения, прикрепляемые к нему, были нарисованы с этими значениями смеси. Помните, что изображение объекта может иметь смешанный цвет и альфа-установку (image_blend и image_alpha), так же как и крепление (см. функцию skeleton_attachment_create_colour()), и таким образом окончательный цвет и альфа-изображение, которое отнесено к считывающему срезу, будет представлять собой состав всех этих значений.

[Сигнатура и параметры skeleton_slot_colour_set](../API/Asset_Management-Sprites.md#skeleton_slot_colour_set)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_set.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_colour_set.htm)

<a id="p-98623484b04f"></a>

## skeleton_slot_data

С этой функцией можно записать (предсозданный) список DS с данными для каждого из имеющихся слотов вложения, которые содержит анимация. Эти данные возвращаются на форуме карты DS, которая содержит следующие пары ключей/значений:

[Сигнатура и параметры skeleton_slot_data](../API/Asset_Management-Sprites.md#skeleton_slot_data)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data.htm)

<a id="p-eebfe8d87ba5"></a>

## skeleton_slot_data_instance

С помощью функции можно заполучить (прежний) список DS с данными для каждого из имеющихся встроенных слотов для изображения Spine sprite, связанных с текущим объектом (включая любые изменения в вложения). Эти данные возвращаются на форуме карты DS, которая содержит следующие пары ключей/значений:

[Сигнатура и параметры skeleton_slot_data_instance](../API/Asset_Management-Sprites.md#skeleton_slot_data_instance)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data_instance.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_data_instance.htm)

<a id="p-a014bab7d7de"></a>

## skeleton_slot_list

С помощью функции можно записать (прежний) список DS со всеми названиями слотов, созданных как часть изображения скелетной анимации. Имена будут быть струнами и затем могут быть использованы в других скелетных слотах для этих типов спрайтного изображения.

[Сигнатура и параметры skeleton_slot_list](../API/Asset_Management-Sprites.md#skeleton_slot_list)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_list.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Skeletal_Animation/Slots/skeleton_slot_list.htm)

<a id="p-a60235a4ddd5"></a>

## Sprite Information

Нижеследующие функции могут использоваться для получения информации о спрайте снимка.

Разделы страницы — Function Reference, General, Collision Mask, Nine Slice, Texture Page.

Просьба иметь в виду, что эти функции получают информацию из спрайта основания (т.е.

Более подробную информацию о переменных объектов спрайтного изображения см. в разделе, посвященном встроенным в объект переменным.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/Sprite_Information.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/Sprite_Information.htm)

<a id="p-a1370c6e3916"></a>

## sprite_get_bbox_bottom

Эта функция возвращает относительное положение нижней части окна спрайтного изображения.

[Сигнатура и параметры sprite_get_bbox_bottom](../API/Asset_Management-Sprites.md#sprite_get_bbox_bottom)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_bottom.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_bottom.htm)

<a id="p-2fb1d692fb09"></a>

## sprite_get_bbox_left

Данная функция возвращает относительное положение левой части окна, ограничивающего изображение.

[Сигнатура и параметры sprite_get_bbox_left](../API/Asset_Management-Sprites.md#sprite_get_bbox_left)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_left.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_left.htm)

<a id="p-5a15a0dac08a"></a>

## sprite_get_bbox_mode

Эта функция вернет текущий "режим" для расчетов в привязывающей коробке. Вы подаете индекс спрайта изображения для проверки, и функция возвратит одну из постоянных, указанных ниже.

[Сигнатура и параметры sprite_get_bbox_mode](../API/Asset_Management-Sprites.md#sprite_get_bbox_mode)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| ind | Sprite Asset | Индекс спрайта изображения для проверки. |
| bboxmode_automatic | — | Автоматическая - Граница будет рассчитываться автоматически на основе допуска для изображения спрайта. |
| bboxmode_fullimage | — | Полная картинка - Ограничительная коробка будет установлена таким образом, чтобы использовать полную ширину и высоту изображения, независимо от допуска и "пустых" пикселей |
| bboxmode_manual | — | Ручное руководство - рамка для ограничения выбросов установлена вручную на значения, определяемые пользователем (либо в Sprite Editor, либо с использованием функции sprite_set_bbox) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_mode.htm)

<a id="p-dc912b037645"></a>

## sprite_get_bbox_right

Эта функция возвращает относительное положение справа от решетчатого окна изображения.

[Сигнатура и параметры sprite_get_bbox_right](../API/Asset_Management-Sprites.md#sprite_get_bbox_right)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_right.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_right.htm)

<a id="p-80bb6464f9fb"></a>

## sprite_get_bbox_top

Эта функция возвращает относительное положение верхних точек sprite, ограничивающего изображение.

[Сигнатура и параметры sprite_get_bbox_top](../API/Asset_Management-Sprites.md#sprite_get_bbox_top)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_top.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_bbox_top.htm)

<a id="p-9abccc71b19c"></a>

## sprite_get_convex_hull

Эта функция генерирует точки выпуклого корпуса для данного спрайта или одного из его субимаций и возвращает их как массив, содержащий точки как пары (x, y).

[Сигнатура и параметры sprite_get_convex_hull](../API/Asset_Management-Sprites.md#sprite_get_convex_hull)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_convex_hull.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_convex_hull.htm)

<a id="p-54ce2cb267a4"></a>

## sprite_get_height

С помощью функции можно найти высоту спрайтного актива, без трансформаций, в пикселях.

[Сигнатура и параметры sprite_get_height](../API/Asset_Management-Sprites.md#sprite_get_height)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_height.htm)

<a id="p-fac8996d6386"></a>

## sprite_get_info

Эта функция используется для извлечения информации для данного спрайта изображения. Вы подаете индекс спрайта (который может быть активом, добавленным через The Asset Browser или спрайте изображения, добавленного в режиме работы).

[Сигнатура и параметры sprite_get_info](../API/Asset_Management-Sprites.md#sprite_get_info)

Разделы страницы — General Sprite Data, Bitmap Sprite Data, Spine Sprite Data.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_info.htm)

<a id="p-c19312e01e61"></a>

## sprite_get_name

Эта функция возвращает имя как строку указанного спрайта. Это имя было указано для спрайта в древе ресурсов главного окна GameMaker.

[Сигнатура и параметры sprite_get_name](../API/Asset_Management-Sprites.md#sprite_get_name)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_name.htm)

<a id="p-42aa78a8d8bd"></a>

## sprite_get_nineslice

Эта функция возвращает Nine Slice struct для спрайтного изображения, содержащего все его свойства, установленные в Sprite Editor или с использованием sprite_set_nineslice(). Содержание этого struct подробно описано на этой странице.

[Сигнатура и параметры sprite_get_nineslice](../API/Asset_Management-Sprites.md#sprite_get_nineslice)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_nineslice.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_nineslice.htm)

<a id="p-0863b96ba950"></a>

## sprite_get_number

Спрайт должен иметь по крайней мере один анимационный рамок, и эта функция вернет как раз то количество, которое у него есть. Помните, что спрайтный анимационный рамок начинает пронумеровываться от 0, так что если эта функция возвращает 3 (проверяемый спрайт имеет 3 анимационных рамы), то они будут пронумерованы 0, 1 и 2.

[Сигнатура и параметры sprite_get_number](../API/Asset_Management-Sprites.md#sprite_get_number)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_number.htm)

<a id="p-49acb6391416"></a>

## sprite_get_speed

Функция служит для извлечения скорости спрайта изображения, как она определена для ресурса спрайта изображения в Sprite Editor. Затем возвращенное значение может быть использовано, например, для расчета количества кадров для различных image_speed.

[Сигнатура и параметры sprite_get_speed](../API/Asset_Management-Sprites.md#sprite_get_speed)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed.htm)

<a id="p-d9461a42bb63"></a>

## sprite_get_speed_type

Функция служит для извлечения спрайтного типа анимации изображения, как он определен для sprite Resource изображения в Sprite Editor. Возвращение значения будет одной из следующих постоянных:

[Сигнатура и параметры sprite_get_speed_type](../API/Asset_Management-Sprites.md#sprite_get_speed_type)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_speed_type.htm)

<a id="p-6fb10e9fc36d"></a>

## sprite_get_texture

Эта функция возвращает специальный указатель для спрайта изображения на его странице текстуры. Затем это значение может быть использовано в других производных функциях, в частности в 2D примитивных функциях, а также в GPU функций программы.

[Сигнатура и параметры sprite_get_texture](../API/Asset_Management-Sprites.md#sprite_get_texture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_texture.htm)

<a id="p-0a1d3ef85d43"></a>

## sprite_get_tpe

Эта функция возвращает особое значение, которое связано с положением данного спрайта изображения и анимации на странице текстуры, используемой вашей игрой. Таким образом, вы можете передавать значение для расширения для использования вне компилируемой игры, эффективно обходя функции рисования GameMaker и позволяя использовать спрайтное изображение в содержимом DOM, который затем может быть нарисован где угодно в окне, в котором содержится холст игры.

[Сигнатура и параметры sprite_get_tpe](../API/Asset_Management-Sprites.md#sprite_get_tpe)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_tpe.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_tpe.htm)

<a id="p-673e1460a48e"></a>

## sprite_get_uvs

Эта функция возвращает массив с координатами ультрафиолетового излучения и другими данными для текстуры спрайтной анимации на странице текстуры. Функция возвращает массив со следующими 8 элементами:

[Сигнатура и параметры sprite_get_uvs](../API/Asset_Management-Sprites.md#sprite_get_uvs)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_uvs.htm)

<a id="p-a87bd1977be8"></a>

## sprite_get_width

С помощью функции можно найти ширину спрайта базового ресурса, без изменений, в пикселях.

[Сигнатура и параметры sprite_get_width](../API/Asset_Management-Sprites.md#sprite_get_width)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_width.htm)

<a id="p-2c323949a99d"></a>

## sprite_get_xoffset

Эта функция возвращает x выравнивание происхождения данного спрайта изображения.

[Сигнатура и параметры sprite_get_xoffset](../API/Asset_Management-Sprites.md#sprite_get_xoffset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_xoffset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_xoffset.htm)

<a id="p-c17cb2e868ff"></a>

## sprite_get_yoffset

Эта функция возвращает y выравнивание происхождения данного спрайта изображения.

[Сигнатура и параметры sprite_get_yoffset](../API/Asset_Management-Sprites.md#sprite_get_yoffset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_yoffset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Information/sprite_get_yoffset.htm)

<a id="p-569fa88efd75"></a>

## Sprite Instance Variables

Эти переменные включаются по умолчанию в GameMaker объект и все связаны с спрайтным изображением, присвоенным объектному случаю в комнате. Эти переменные могут быть получены в любое время в рамках кода или действий в случае объекта и использованы для изменения того, что нарисовано и как.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/Sprite_Instance_Variables.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/Sprite_Instance_Variables.htm)

<a id="p-bcb53338a81b"></a>

## bbox_bottom

Это означает, что только переменная возвращает y положение (в помещении) нижней части ограничивающего ящика для случая объекта, где ограничивающий ящик определяется максимальной шириной и высотой маски для примера объекта (как указано в sprite_index или mask_index). Даже если спринтное изображение имеет точную маску обнаружения столкновения, он существует и используется для определенных вещей, и поэтому вы можете использовать эту переменную, чтобы найти его.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_bottom.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_bottom.htm)

<a id="p-3e6ec5048d76"></a>

## bbox_left

Это только переменная возвращает положение (вдоль оси x) в комнате левой руки ствола, ограничивающего объект, где ограничивающая коробка определяется максимальной шириной и высотой маски для объекта (как установлено sprite_index или mask_index). Даже если спринтное изображение имеет точную маску обнаружения столкновения, то она существует и используется для определенных вещей, и поэтому вы можете использовать эту переменную, чтобы найти ее.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_left.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_left.htm)

<a id="p-c225e2254e1e"></a>

## bbox_right

Эта переменная возвращает только положение в помещении (вдоль оси x) правой стороны регулирующего ящика для примера объекта, где ограничивающая коробка определяется максимальной шириной и высотой маски для примера объекта (как установлено sprite_index или mask_index). Даже если спринтное изображение имеет точную маску обнаружения столкновения, то он существует и используется для определенных вещей, и поэтому вы можете использовать эту переменную, чтобы найти его.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_right.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_right.htm)

<a id="p-114e0451c33b"></a>

## bbox_top

Эта переменная возвращает только положение в комнате (вдоль оси y) верхней части ограничивающего ящика для примера объекта, где ограничивающий ящик определяется максимальной шириной и высотой маски для примера объекта (как указано в sprite_index или mask_index). Даже если спринтное изображение имеет точную маску обнаружения столкновения, то он существует и используется для определенных вещей, и поэтому вы можете использовать эту переменную для его поиска.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_top.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/bbox_top.htm)

<a id="p-2cd7f4599f46"></a>

## image_alpha

Эта переменная используется для получения или установления альфа-значения для изображения спрайта. Альфа всегда рассчитывается как значение между 0 и 1, где 0 является полностью прозрачным и 1 полностью непрозрачным.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_alpha.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_alpha.htm)

<a id="p-8a608b158f32"></a>

## image_angle

Эта переменная объекта устанавливает угол (вращание) изображения спрайта и измеряется в градусах, справа 0o, выше 90o, слева на 180o, а вниз на 270o. Установите эту переменную на 0 для перезагрузки изображения спрайта, которое было определено в Sprite Editor.

ПРИМЕЧАНИЕ, изменяющее эту переменную, поворачивает маску обнаружения столкновения объекта соответствующим образом. См.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_angle.htm)

<a id="p-4a4113394302"></a>

## image_blend

Эта переменная контролирует "обыкновение" изображения объекта, и значение по умолчанию -1 (но также может быть c_white). Любое другое значение (включая константы внутреннего цвета, как c_red, или c_aqua) смешивает указанный цвет с оригинальным изображением.

Просьба обратить внимание на то, что вам следует попытаться ограничить смешивание на платформе HTML5 (если не использовать WebGL), поскольку каждое смешанное спрайтное изображение должно быть схвачено отдельно, и поэтому наличие многих смешанных спрайтных изображений может отрицательно сказаться на эффективности (вы также можете установить размер кэша с помощью функции sprite_set_cache_size()).

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_blend.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_blend.htm)

<a id="p-3ef08f8e5bdd"></a>

## image_index

Эта встроенная переменная содержит текущую структуру анимации объекта.

Разделы страницы — Usage Notes.

Изображение спрайта состоит из одного или нескольких анимационных рамок, которые могут сделать спрайтное изображение анимированным, когда они переключаются из одного на другой, или их можно переключить между кодами, чтобы дать различные "состояния", так же как и кнопка в окнах.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_index.htm)

<a id="p-c44904c7add7"></a>

## image_number

Для получения числа анимационных рам в спрайтном образе, которое было присвоено объектному случаю (если вам нужно количество анимационных рам для спрайтного изображения, кроме того, которое должно быть присвоено объекту, вы можете использовать sprite_get_number()). Обратите внимание, что при наличии (например) 1 анимационный рама эта переменная возвратит "1", но image_index этой анимационной рамы равно 0.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_number.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_number.htm)

<a id="p-532ddf134835"></a>

## image_speed

Эта переменная определяет скорость, в которой GameMaker будет ездить через анимационные рамки для текущего спрайтного изображения объекта. Предусмотренное значение скорости является мультипликатором, при этом значение 1 является значением по умолчанию, и установка его до 0,5 будет половина скорости анимации, как указано в Sprite Editor или редакторе картинки, при установке его на 2 удвоит его.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_speed.htm)

<a id="p-ed240a7f4702"></a>

## image_xscale

Эта переменная объекта устанавливает горизонтальное масштабирование, применяемое к спрайтному снимку, которое было присвоено текущему случаю объекта. Шкала в 1 указывает на отсутствие масштабирования (1:1), меньшее значение будет уменьшаться (0,5, например, сократится вдвое по ширине изображения спрайта), более крупные значения будут расширяться и отрицательные значения перевернут изображение спрайта и масштабировать его, если только значение не будет точно равно -1 (в этом случае изображение спрайта просто перевернуто вокруг его происхождения без масштабирования).

Изменение этой переменной позволит масштабировать маску обнаружения столкновения объекта и соответственно связать коробку. См.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_xscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_xscale.htm)

<a id="p-e4a2c2128554"></a>

## image_yscale

Эта переменная объекта устанавливает вертикальное масштабирование (вследствие оси y), применяемое к спрайтному снимку, которое было присвоено текущему случаю объекта. Шкала в 1 указывает на отсутствие масштабирования (1:1), меньшее значение будет уменьшаться (0,5, например, сократит высоту спрайта), более крупные значения будут расширяться, а отрицательные значения будут отражать спринтное изображение и масштабировать его, если только значение не является точно -1 (и в этом случае спрайтное изображение будет просто зеркалировано по оси y без масштабирования).

Изменение этой переменной позволит масштабировать маску обнаружения столкновения объекта и соответственно связать коробку. См.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_yscale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/image_yscale.htm)

<a id="p-b6883372c451"></a>

## mask_index

Эта встроенная переменная объекта содержит индекс спрайта изображения, используемого в качестве маски обнаружения столкновения для примера объекта.

Когда вы определяете объект в GameMaker, вы можете присвоить его маске для столкновений, а не той, которая соответствует определенному спрайтному имиджу.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/mask_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/mask_index.htm)

<a id="p-8ae00d91f426"></a>

## sprite_height

Считывается только переменная возвращает высоту изображения спрайта, которое было присвоено объекту. Эта высота возвращается в пикселях и будет зависеть от image_yscale.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_height.htm)

<a id="p-76cb59c37dd4"></a>

## sprite_index

Эта переменная возвращает текущий спрайт для примера объекта, или неверный идентификатор (-1), если объект не имеет спрайтного изображения, связанного с ним.

Вы можете изменить его, чтобы дать объекту другое спрайтное изображение, либо дав ему ссылку на спрайте из фильма Asset Browser, либо используя переменную, которая имеет внешне загруженный спрайт изображения, индексированный в нем.

Изменение спрайта не меняет индекса наблюдаемой в настоящее время структуры, учитывая, что в новом спрайте есть анимационный рамок для текущего кадра.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_index.htm)

<a id="p-6121bb650b5c"></a>

## sprite_width

Считывается только переменная возвращает ширину изображения спрайта, которое было присвоено объекту. Эта ширина возвращается в пикселях и будет зависеть от image_xscale.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_width.htm)

<a id="p-6684f1441c12"></a>

## sprite_xoffset

Эта переменная возвращает только локальное xoffset (х компонент происхождения, как определено в редакторе спрайта) спрайте изображения, которое было присвоено объекту. Этот xoffset возвращается в пикселях и будет зависеть от image_xscale, так что (например), если квадрат 32x32 спрайте определяется как имеющий х происхождение в 16, когда эта спрайтная картинка увеличена на 2, эта переменная возвратит 32.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_xoffset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_xoffset.htm)

<a id="p-3e44f8fbf6b9"></a>

## sprite_yoffset

Это только переменная возвращает локальный яффсет (у компонент происхождения, как он определен в редакторе спрайта) изображения, которое было присвоено объекту. Этот яффсет возвращается в пикселях и будет зависеть от image_yscale, так что (например), если квадрат 32x32 спрайте определяется как имеющий происхождение y в 16, когда эта спрайтная картинка увеличена на 2, эта переменная будет возвращена 32.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_yoffset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Instance_Variables/sprite_yoffset.htm)

<a id="p-66e5085f8057"></a>

## Sprite Manipulation

Все нижеперечисленные функции связаны с изменением самого актива (ресурса) изображения спрайта.

Разделы страницы — Function Reference, Asset Properties, Creating &amp; Modifying Sprites, Saving Sprites, Blending (HTML5), Prefetching, Vector Sprite Caching.

Это означает, что большинство этих функций будет влиять на все примеры объекта, элементы изображения, код и т.д., которые указывают на изменение изображения спрайта.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/Sprite_Manipulation.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/Sprite_Manipulation.htm)

<a id="p-af0936341d0c"></a>

## sprite_add

Эта функция добавляет изображение как спрайт и возвращает идентификатор нового спрайта.

[Сигнатура и параметры sprite_add](../API/Asset_Management-Sprites.md#sprite_add)

Разделы страницы — Platform-specific notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add.htm)

<a id="p-c03eaa7a0783"></a>

## sprite_add_ext

Эта функция загружает изображение из внешнего файла или URL асинхронно и добавляет его как новое спринтное изображение.

[Сигнатура и параметры sprite_add_ext](../API/Asset_Management-Sprites.md#sprite_add_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_ext.htm)

<a id="p-3f0e4958a033"></a>

## sprite_add_from_surface

Эта функция работает точно так же, как и sprite_create_from_surface(), только вместо создания нового спрайта из области индексированной поверхности, которую вы выбираете, она добавляет определенную площадь поверхности как новую анимацию к ранее созданному спрайте изображения (это означает, что вы не можете добавить ее непосредственно к спрайте изображения с ресурсного дерева, но скорее только к той, которая была создана ранее с поверхности, или к той, которая была воспроизведена из рисунка спрайта ресурсов с использованием sprite_duplicate()).

[Сигнатура и параметры sprite_add_from_surface](../API/Asset_Management-Sprites.md#sprite_add_from_surface)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_from_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_add_from_surface.htm)

<a id="p-527dd8dab918"></a>

## sprite_assign

Эта функция принимает два ранее созданных (или включённых) индексов изображения и копирует изображение от одного к другому. Таким образом вы можете копировать (или "клан") одно изображение в другой индекс.

[Сигнатура и параметры sprite_assign](../API/Asset_Management-Sprites.md#sprite_assign)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_assign.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_assign.htm)

<a id="p-d8d46e948847"></a>

## sprite_collision_mask

С помощью функции можно установить свойства маски обнаружения столкновения, которую должно иметь спринтное изображение. Информацию о масках изображения спрайта см.: маска обнаружения столкновения

[Сигнатура и параметры sprite_collision_mask](../API/Asset_Management-Sprites.md#sprite_collision_mask)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_collision_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_collision_mask.htm)

<a id="p-30fca019ad77"></a>

## sprite_create_from_surface

С помощью функции можно создать спрайтное изображение с ранее инициализированной поверхности (идентификатор поверхности возвращается, когда вы создаете поверхность с использованием surface_create()). Координаты x и y, которые вы затем введите в функцию, должны быть относительно (0,0) положения поверхности (верхний левый угол), а не окна игры (ни обзора, если у вас есть один актив).

[Сигнатура и параметры sprite_create_from_surface](../API/Asset_Management-Sprites.md#sprite_create_from_surface)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_create_from_surface.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_create_from_surface.htm)

<a id="p-cf106b695446"></a>

## sprite_delete

Эта функция удалит спрайт из игры, освободив любую память, которая была зарезервирована для нее. Это очень важная функция для тех моментов, когда нужно создать и изменить спрайт изображения из внешних источников (например, загрузить скрите из файла на sprite_add(), или воспроизвести рисунок спрайта с использованием sprite_duplicate()), и всегда должна использоваться для удаления тех активов, которые больше не нужны в игре, или для удаления индексированного актива с переменной перед перепрофилированием другого актива на эту переменную.

[Сигнатура и параметры sprite_delete](../API/Asset_Management-Sprites.md#sprite_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_delete.htm)

<a id="p-92333a24bf0e"></a>

## sprite_duplicate

Эта функция вернет идентификатор к вновь созданному спрайте, который является дубликатом (копией) одного входа как аргумент "индекс". Если функция не работает, -1 возвращается.

[Сигнатура и параметры sprite_duplicate](../API/Asset_Management-Sprites.md#sprite_duplicate)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_duplicate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_duplicate.htm)

<a id="p-fa49804d5f1f"></a>

## sprite_exists

Эта функция возвращает, существует ли в рамках осуществляемого проекта изображение sprite с указанным индексом или нет.

[Сигнатура и параметры sprite_exists](../API/Asset_Management-Sprites.md#sprite_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_exists.htm)

<a id="p-618c9cdef14a"></a>

## sprite_flush

Эта функция удаляет страницу текстуры для данного спрайта из памяти текстуры (VRAM). Текстура останется в RAM после промывки.

[Сигнатура и параметры sprite_flush](../API/Asset_Management-Sprites.md#sprite_flush)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush.htm)

<a id="p-cc89923df680"></a>

## sprite_flush_multi

Эта функция удаляет любое количество страниц текстуры для данных спрайтных изображений из памяти текстуры (VRAM).

[Сигнатура и параметры sprite_flush_multi](../API/Asset_Management-Sprites.md#sprite_flush_multi)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush_multi.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_flush_multi.htm)

<a id="p-ba1bed880614"></a>

## sprite_merge

Эта функция объединит спрайт, индексированный в аргументе 1 ("ind2"), с тем, который индексируется в аргументе 0 ("ind1").

[Сигнатура и параметры sprite_merge](../API/Asset_Management-Sprites.md#sprite_merge)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_merge.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_merge.htm)

<a id="p-8b13dbc9166f"></a>

## sprite_nineslice_create

Эта функция используется для создания Nine Slice struct, которая может быть изменена и затем применена к спрайтному имиджу.

[Сигнатура и параметры sprite_nineslice_create](../API/Asset_Management-Sprites.md#sprite_nineslice_create)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_nineslice_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_nineslice_create.htm)

<a id="p-cd27d1cd933f"></a>

## sprite_prefetch

Эта функция может использоваться для предварительного оформления (поместить в текстурную память) страницы текстуры с данным спрайтным изображением. Вы подаете индекс спрайта изображения, как он определен при создании актива спрайтного изображения, и страница текстуры, на которой он находится, будет загружаться в память.

[Сигнатура и параметры sprite_prefetch](../API/Asset_Management-Sprites.md#sprite_prefetch)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch.htm)

<a id="p-bad40f2d1f99"></a>

## sprite_prefetch_multi

Функция служит для предварительного оформления (помещения в текстурную память) ряда страниц текстуры, которые содержат данные скрите. Вы поставляете массив с индексами спрайта (как определено, когда вы создаёте скрипчатое изображение) и страницы текстуры, на которых они находятся, будут загружены в память.

[Сигнатура и параметры sprite_prefetch_multi](../API/Asset_Management-Sprites.md#sprite_prefetch_multi)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch_multi.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_prefetch_multi.htm)

<a id="p-039eb71d170c"></a>

## sprite_replace

Эта функция работает почти точно так же, как sprite_add, только вместо того, чтобы возвращать идентификатор спрайта, который вы импортируете, она перезаписывает ранее созданный индекс спрайта.

[Сигнатура и параметры sprite_replace](../API/Asset_Management-Sprites.md#sprite_replace)

Разделы страницы — Platform-specific notes.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_replace.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_replace.htm)

<a id="p-fdabcfd36a0b"></a>

## sprite_save

Эта функция может использоваться для сохранения любой анимации спрайта изображения для диска, придавая ему конкретное имя файла. Спрайте изображение должно быть добавлено во время работы (вы не можете сохранить спрайт изображения, добавленные через IDE), и файл должен быть сохранен с расширением *.png.

[Сигнатура и параметры sprite_save](../API/Asset_Management-Sprites.md#sprite_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save.htm)

<a id="p-06edc9614245"></a>

## sprite_save_strip

Эта функция будет создавать полосатое изображение из всех анимационных рам в спрайте, сохраняя его на диске с указанным именем файла. Спрайтное изображение должно быть добавлено во время работы (вы не можете сохранить спрайт изображения, добавленные через IDE), и файл должен быть сохранен *.png расширение.

[Сигнатура и параметры sprite_save_strip](../API/Asset_Management-Sprites.md#sprite_save_strip)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save_strip.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_save_strip.htm)

<a id="p-664a01142251"></a>

## sprite_set_alpha_from_sprite

Эта функция использует значение/насыщение одного спрайтного изображения и умножает его на альфа изображения объекта. В идеале серое изображение, используемое для создания новой альфа-карты, должно быть серым, причем белые участки должны иметь эквивалентное альфа-значение 1 (ораке), темные зоны равны альфа 0 (транспарентно), а серые зоны должны быть альфа в пределах от 0 до 1.

[Сигнатура и параметры sprite_set_alpha_from_sprite](../API/Asset_Management-Sprites.md#sprite_set_alpha_from_sprite)

Разделы страницы — Extended Example.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_alpha_from_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_alpha_from_sprite.htm)

<a id="p-8a1bd866baf9"></a>

## sprite_set_bbox

Функция служит для установления предельных значений для спрайтного изображения. Вы поставляете индекс спрайта для использования, а затем левое, верхнее, правое и нижнее значения для решающих позиций.

[Сигнатура и параметры sprite_set_bbox](../API/Asset_Management-Sprites.md#sprite_set_bbox)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox.htm)

<a id="p-23441ca08787"></a>

## sprite_set_bbox_mode

Функция служит для установления ограниченного режима шаблона для спрайтного изображения. Вы подаете индекс спрайта и режим для использования, который должен быть одной из следующих постоянных:

[Сигнатура и параметры sprite_set_bbox_mode](../API/Asset_Management-Sprites.md#sprite_set_bbox_mode)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox_mode.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_bbox_mode.htm)

<a id="p-6ab4c788a904"></a>

## sprite_set_cache_size

Эта функция используется на HTML5 для определения количества смешанных копий данного спрайта для кэша до перезаписи старых (по умолчанию - это 4).

[Сигнатура и параметры sprite_set_cache_size](../API/Asset_Management-Sprites.md#sprite_set_cache_size)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size.htm)

<a id="p-ee9996af1ab5"></a>

## sprite_set_cache_size_ext

Эта функция используется на HTML5 для определения того, сколько смешанных копий данного спрайта может быть схвачено до перезаписи старых (по умолчанию 4).

[Сигнатура и параметры sprite_set_cache_size_ext](../API/Asset_Management-Sprites.md#sprite_set_cache_size_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_cache_size_ext.htm)

<a id="p-2b9617907b7e"></a>

## sprite_set_nineslice

Данная функция используется для приложения 9-ой строки struct к спрайте изображения. Вы подаете индекс sprite и девятый срез struct для приложения, который может быть извлечен с помощью sprite_nineslice_create() или sprite_get_nineslice().

[Сигнатура и параметры sprite_set_nineslice](../API/Asset_Management-Sprites.md#sprite_set_nineslice)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_nineslice.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_nineslice.htm)

<a id="p-078a6e5384cf"></a>

## sprite_set_offset

Эта функция может использоваться для определения происхождения х и y изображения спрайта, и она принимает относительные значения, основанные на положении (0,0) как верхний левый угол изображения спрайта. Это иллюстрирует следующее изображение:

[Сигнатура и параметры sprite_set_offset](../API/Asset_Management-Sprites.md#sprite_set_offset)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_offset.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_offset.htm)

<a id="p-71fa3d307907"></a>

## sprite_set_speed

Функция служит для определения скорости и типа базовой анимации для актива спрайта. Обычно она установлена в Sprite Editor, но могут существовать моменты, когда вы должны установить её вручную для данного спрайта.

[Сигнатура и параметры sprite_set_speed](../API/Asset_Management-Sprites.md#sprite_set_speed)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| spritespeed_framespersecond | — | Вид спрайта был определен анимацией в кадрах в секунду. |
| spritespeed_framespergameframe | — | Спрайт был определен с помощью анимации в кадрах на рамку игры. |
| index | Sprite Asset | Индекс спрайта изображения для определения скорости анимации |
| speed | Real | Значение скорости для установки |
| type | Sprite Speed Constant | Тип используемой скорости |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/sprite_set_speed.htm)

<a id="p-f190c8fad054"></a>

## vector_sprite_cache_get_limit

Эта функция возвращает текущий максимальный размер в байтах векторного кэша изображения.

[Сигнатура и параметры vector_sprite_cache_get_limit](../API/Asset_Management-Sprites.md#vector_sprite_cache_get_limit)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_limit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_limit.htm)

<a id="p-45b8e77de941"></a>

## vector_sprite_cache_get_max_used

Эта функция возвращает максимальное количество памяти (в байтах), которое использовалось векторным кэшом изображения. Это значение перезапускается, если размер кэша меняется на vector_sprite_cache_limit.

[Сигнатура и параметры vector_sprite_cache_get_max_used](../API/Asset_Management-Sprites.md#vector_sprite_cache_get_max_used)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_max_used.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_max_used.htm)

<a id="p-59d0828643d1"></a>

## vector_sprite_cache_get_oldest_entry_age

Эта функция возвращает, как давно (в кадрах) была использована самая старая запись в векторном кэше. Это может быть полезно для определения того, установлен ли кэш под соответствующий размер.

[Сигнатура и параметры vector_sprite_cache_get_oldest_entry_age](../API/Asset_Management-Sprites.md#vector_sprite_cache_get_oldest_entry_age)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_oldest_entry_age.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_oldest_entry_age.htm)

<a id="p-c91709d62946"></a>

## vector_sprite_cache_get_prune_age

Данная функция возвращает количество кадров, которые могут существовать в кэше векторного спрайта, не будучи использованы до того, как будет рассмотрен вопрос об исключении.

[Сигнатура и параметры vector_sprite_cache_get_prune_age](../API/Asset_Management-Sprites.md#vector_sprite_cache_get_prune_age)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_age.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_age.htm)

<a id="p-6b9dd5953100"></a>

## vector_sprite_cache_get_prune_fraction

Эта функция возвращает часть спрайта векторного изображения, которую пытаются очистить от каждой рамы.

[Сигнатура и параметры vector_sprite_cache_get_prune_fraction](../API/Asset_Management-Sprites.md#vector_sprite_cache_get_prune_fraction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_fraction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_prune_fraction.htm)

<a id="p-fb6df08337c4"></a>

## vector_sprite_cache_get_used

Эта функция возвращает текущее количество памяти (в байтах), используемое векторным спрайте изображения.

[Сигнатура и параметры vector_sprite_cache_get_used](../API/Asset_Management-Sprites.md#vector_sprite_cache_get_used)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_used.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_get_used.htm)

<a id="p-b8691a02e8f5"></a>

## vector_sprite_cache_limit

Эта функция устанавливает максимальный размер кэша для спрайта векторных изображений. Размер по умолчанию 32 MiB.

[Сигнатура и параметры vector_sprite_cache_limit](../API/Asset_Management-Sprites.md#vector_sprite_cache_limit)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_limit.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_limit.htm)

<a id="p-f7a847be30bb"></a>

## vector_sprite_cache_prune_age

Эта функция определяет, сколько времени в кэше не должно было быть использовано до того, как его удалили с помощью логики автоматического стирания. Это значение измеряется в кадрах и должно быть 0 или более.

[Сигнатура и параметры vector_sprite_cache_prune_age](../API/Asset_Management-Sprites.md#vector_sprite_cache_prune_age)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_age.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_age.htm)

<a id="p-d2229fa2812a"></a>

## vector_sprite_cache_prune_fraction

Эта функция определяет, какую часть кэша пытаются очистить от каждого кадра. Это может быть значение от 0 до 1,0 (значение 0,0 отключит автоматическую обрезку).

[Сигнатура и параметры vector_sprite_cache_prune_fraction](../API/Asset_Management-Sprites.md#vector_sprite_cache_prune_fraction)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_fraction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprite_Manipulation/vector_sprite_cache_prune_fraction.htm)

<a id="p-6f16fd8db408"></a>

## Sprites

Sprite — это обычно визуальное изображение объектов в рамках игры, которую вы создаете, хотя они могут быть использованы для многих других целей. Sprite — это либо одно изображение, либо набор изображений, которые, когда они играют друг за другом, выглядят как петляющая анимация.

Поскольку спрайтные изображения являются неотъемлемой частью любой игры, GameMaker имеет большое число функций и переменных, которые могут быть использованы для получения информации о конкретных спрайтных изображениях или для изменения тех из них, которые находятся в вашей игре, или даже для загрузки заказных спрайтов в режиме работы из файла исходных изображений.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprites.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Sprites/Sprites.htm)
