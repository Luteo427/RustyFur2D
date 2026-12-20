# Web And HTML5

[Все разделы](../Темы.md)

<a id="p-d7586902cd28"></a>

## Web And HTML5

GameMaker предусматривает различные функции для взаимодействия с Интернетом или сервером, и они могут использоваться на всех имеющихся целевых платформах.

Помимо перечисленных выше общих функций, цель HTML5 имеет некоторые дополнительные веб-функции, которые специально разработаны для использования в играх, которые ее преследуют:

Помимо этих функций для модуля целевых показателей HTML5, существует также специальная переменная JavaScript, которая может использоваться в тех редких случаях, когда содержимое папки html5game хранится в совершенно другом месте (URL).

Также стоит отметить, что вы можете пометить функции сценария с помощью префикса gmallback_, что означает, что они не будут запутаны, когда вы будете составлять проект для HTML5.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/Web_And_HTML5.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/Web_And_HTML5.htm)

<a id="p-2614923830df"></a>

## analytics_event

Эта функция будет направлена конкретно указанному тексту поставщику анализа, который вы создали через параметры игры HTML5. Функция служит для создания индивидуального анализа для отслеживания чего-то вне сферы применения провайдера.

[Сигнатура и параметры analytics_event](../API/Web_And_HTML5.md#analytics_event)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event.htm)

<a id="p-19c81c992335"></a>

## analytics_event_ext

Данная функция отправит указанный текст поставщику анализа, который вы установили через параметры HTML5. Функция служит для создания индивидуального анализа для отслеживания чего-то, не относящегося к сфере использования провайдера, а также будет принимать индивидуальные параметры/пары значений, где параметр является струной и значение плавающего числа.

[Сигнатура и параметры analytics_event_ext](../API/Web_And_HTML5.md#analytics_event_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/analytics_event_ext.htm)

<a id="p-cf731ed81b1f"></a>

## browser_height

Эта переменная содержит высоту (в пикселях) браузера, в которой заводится игра. Если нет браузера, то размер окна возвращается.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_height.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_height.htm)

<a id="p-08219880e589"></a>

## browser_input_capture

С помощью функции можно установить, должно ли окно браузера улавливать все вводимые данные (настроить его на false) или же игра должна улавливать вход (настроить его на true). Заметьте, что эта функция предназначена только для модуля HTML5.

[Сигнатура и параметры browser_input_capture](../API/Web_And_HTML5.md#browser_input_capture)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_input_capture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_input_capture.htm)

<a id="p-42799eefa344"></a>

## browser_width

Эта переменная содержит ширину (в пикселях) браузера, в которой игра заводится. Если нет браузера, то размер окна возвращается.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_width.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/browser_width.htm)

<a id="p-a60019b9f1aa"></a>

## clickable_add

С помощью функции можно создать заказ, кликовой значок, который действует как "butt" вне поля игры, но внутри самого окна браузера. Функция возвращает идентификационное значение, которое должно храниться в переменной, которая будет использоваться во всех дополнительных функциях кнопки, которые будут содержать ссылку на новый клик.

[Сигнатура и параметры clickable_add](../API/Web_And_HTML5.md#clickable_add)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add.htm)

<a id="p-8b625ccf2d28"></a>

## clickable_add_ext

С помощью функции можно создать заказ, кликовой значок, который действует как "butt" вне поля игры, но внутри самого окна браузера. Функция возвращает идентификационное значение, которое должно храниться в переменной, которая будет использоваться во всех дополнительных функциях кнопки, которые будут содержать ссылку на новый клик.

[Сигнатура и параметры clickable_add_ext](../API/Web_And_HTML5.md#clickable_add_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_add_ext.htm)

<a id="p-5799e2430a88"></a>

## clickable_change

С помощью функции можно изменить изображение спрайта и положение кликаемого значка, ранее созданного на clickable_add(). Обратите внимание, что это положение основано на окне, а не на холсте (0,0) и что изображение спрайта должно быть указано непосредственно со страницы текстуры (см.: sprite_get_tpe()).

[Сигнатура и параметры clickable_change](../API/Web_And_HTML5.md#clickable_change)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change.htm)

<a id="p-5e08163c6c0e"></a>

## clickable_change_ext

С помощью функции можно изменить изображение спрайта и положение кликаемого значка, ранее созданного на clickable_add(). Помните, что положение основано на окне, а не на холсте (0,0) и что изображение спрайта должно быть указано непосредственно со страницы текстуры (см.: sprite_get_tpe()).

[Сигнатура и параметры clickable_change_ext](../API/Web_And_HTML5.md#clickable_change_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_change_ext.htm)

<a id="p-f3702a506043"></a>

## clickable_delete

Эта функция должна использоваться для удаления кликаемого пиктограммы, ранее созданной с clickable_add() из окна игры.

[Сигнатура и параметры clickable_delete](../API/Web_And_HTML5.md#clickable_delete)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_delete.htm)

<a id="p-0570c7d8dde5"></a>

## clickable_exists

Данная функция возвращает, создан ли значок DOM с указанным индексом, или нет. Обратите внимание, что значение, используемое для проверки, должно быть инициализировано ранее, иначе вы получите ошибку, которая приведет к закрытию GameMaker.

[Сигнатура и параметры clickable_exists](../API/Web_And_HTML5.md#clickable_exists)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_exists.htm)

<a id="p-c267e83ed9ad"></a>

## clickable_set_style

Эта функция позволяет установить свойства стиля CSS для данной кнопки с помощью пар ключей/значений в представленной DS Карте. Вы должны были создать как элемент кнопки (используя clickable_add()), так и DS Карту и предоставить хранимые индексы каждому из них в качестве аргументов.

[Сигнатура и параметры clickable_set_style](../API/Web_And_HTML5.md#clickable_set_style)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_set_style.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/clickable_set_style.htm)

<a id="p-23d5d2eabf94"></a>

## url_get_domain

Вы можете использовать это для получения домена, где играет ваша игра HTML5.

[Сигнатура и параметры url_get_domain](../API/Web_And_HTML5.md#url_get_domain)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_get_domain.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_get_domain.htm)

<a id="p-7643cfdf3da0"></a>

## url_open

Это откроет указанный URL на браузере выбранного мишени устройства или, если вы используете модуль HTML5, в открытом браузере.

[Сигнатура и параметры url_open](../API/Web_And_HTML5.md#url_open)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open.htm)

<a id="p-3e182b16a158"></a>

## url_open_ext

Это откроет указанный URL на браузере выбранного мишени устройства или, если вы используете модуль HTML5, в открытом браузере.

[Сигнатура и параметры url_open_ext](../API/Web_And_HTML5.md#url_open_ext)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_ext.htm)

<a id="p-503dcb7b76ed"></a>

## url_open_full

Это откроет указанный URL на браузере выбранного мишени устройства или, если вы используете модуль HTML5, в открытом браузере.

[Сигнатура и параметры url_open_full](../API/Web_And_HTML5.md#url_open_full)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_full.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/url_open_full.htm)

<a id="p-65deac2f38cf"></a>

## webgl_enabled

Эта переменная считывает, включена ли Веб-GL (true) или нет (false) для вашей игры.

ПРИМЕЧАНИЕ Эта переменная содержит только правильное значение для тех игр, которые проходят через браузер (т.е. HTML5), на всех других платформах, которые она будет содержать true.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Web_And_HTML5/webgl_enabled.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Web_And_HTML5/webgl_enabled.htm)
