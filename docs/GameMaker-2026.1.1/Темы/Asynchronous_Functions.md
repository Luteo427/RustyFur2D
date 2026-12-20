# Asynchronous Functions

[Все разделы](../Темы.md)

<a id="p-d0583a54b55a"></a>

## Asynchronous Functions

В контексте GameMaker асинхронная функция - это функция, которая посылает на веб-сервер или запрашивает пользовательские данные, или даже потоки данных, в то время как GameMaker продолжает работать без блокировки игры. Когда ответ на звонок по информации поступает, производится специальное Async событие, которое, в свою очередь, позволяет любому объекту с Async событием, которому поручено выполнять новый код (хотя это и не обязательно).

Почему это важно?

Это делает все работать гораздо более жидким и ненавязчивым образом.

Различные виды асинхронных функций перечислены в нижеследующих разделах:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Asynchronous_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Asynchronous_Functions.htm)

<a id="p-d275cf1d2c4c"></a>

## Cloud Saving

Сохранение облаков для Android было перенесено в расширение Google Play Services. В настоящее время перечисленные ниже функции устарели.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/Cloud_Saving.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/Cloud_Saving.htm)

<a id="p-7722353d9b43"></a>

## cloud_file_save

Эта функция отдаст файл выбранной облачной службе для хранения. Функция возвращает уникальное значение идентификатора, которое затем должно использоваться в соответствующем асинхронном событии для идентификации карты DS, которая возвращается как "отзовите" из облачной службы.

[Сигнатура и параметры cloud_file_save](../API/Asynchronous_Functions.md#cloud_file_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_file_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_file_save.htm)

<a id="p-7fae19c648ad"></a>

## cloud_string_save

Эта функция будет выполнять функцию, связанную с выбранным облачным сервисом для хранения. Функция возвращает уникальное значение идентификатора, которое затем должно использоваться в соответствующем асинхронном событии для идентификации карты DS, которая возвращается как "отзовите" от облачной службы.

[Сигнатура и параметры cloud_string_save](../API/Asynchronous_Functions.md#cloud_string_save)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_string_save.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_string_save.htm)

<a id="p-53b0c4002756"></a>

## cloud_synchronise

Эта функция обычно будет включена в начале новой игры и используется для извлечения текущего состояния облачной службы в начале игры. Функция возвращает уникальное значение идентификатора, которое затем будет использовано в Asynchroonous Cloud Avention для извлечения соответствующей информации с созданной карты DS.

[Сигнатура и параметры cloud_synchronise](../API/Asynchronous_Functions.md#cloud_synchronise)

Разделы страницы — Extended Example.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_synchronise.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Cloud_Saving/cloud_synchronise.htm)

<a id="p-8cfc4995c7ba"></a>

## Dialog

Большинство современных компьютеров и мобильных устройств не любят, когда игра прекращается, пока показана окно диалога. Они обычно интерпретируют это как игровой бегун, который остановился, и могут счесть это ошибкой и преждевременно закрыть приложение.

Ниже приводится список всех имеющихся асинхронных функций диалога:

ПРИМЕЧАНИЕ, за исключением shop_leave_rating, эти функции предназначены только для отладки и тестирования и не должны использоваться в выпущенных играх на рабочем столе, в Интернете и в мобильных целях. С этой целью вам следует создать индивидуальный пользовательский интерфейс для получения информации от игроков, с тем чтобы иметь полный контроль над тем, как выглядят и ведут себя диалоги.

ПРИМЕЧАНИЕ Эти функции не работают в режиме полного экрана на Windows как ваша игра "собственность" всего экрана. Вместо этого вы можете использовать их безграничным полным экраном, см. window_enable_borderless_fullscreen.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/Dialog.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/Dialog.htm)

<a id="p-2adcbc9ba4e1"></a>

## get_integer_async

Эта функция открывает окно и отображает сообщение, а также пространство для пользователя для ввода значения (которое будет содержать поставляемое значение по умолчанию для начала).

[Сигнатура и параметры get_integer_async](../API/Asynchronous_Functions.md#get_integer_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_integer_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_integer_async.htm)

<a id="p-b781cb4465ac"></a>

## get_login_async

Эта функция открывает окно, в котором пользователь просит ввести имя пользователя и пароль. Эти аргументы могут быть установлены как пустая строка или вы можете сохранить ранее введенные значения для использования, если вы хотите.

[Сигнатура и параметры get_login_async](../API/Asynchronous_Functions.md#get_login_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_login_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_login_async.htm)

<a id="p-2aa688a7e90f"></a>

## get_string_async

Эта функция открывает окно и отображает сообщение, а также пространство для пользователя для ввода строки (которая будет содержать поставляемую по умолчанию строку для начала).

[Сигнатура и параметры get_string_async](../API/Asynchronous_Functions.md#get_string_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_string_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/get_string_async.htm)

<a id="p-d814b9a53a11"></a>

## shop_leave_rating

Эта функция открывает диалог, зависящий от OS, где вы можете попросить пользователя записать рейтинг или комментарий к конкретной странице. Вы можете определить текст, который будет показан в диалоге, а также текст, который вы хотите указать на двух кнопках и URL, где должен быть размещен комментарий.

[Сигнатура и параметры shop_leave_rating](../API/Asynchronous_Functions.md#shop_leave_rating)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/shop_leave_rating.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/shop_leave_rating.htm)

<a id="p-5e36b00d6293"></a>

## show_message_async

Эта функция открывает окно и отображает сообщение, которое вы определяете в функции пользователю.

[Сигнатура и параметры show_message_async](../API/Asynchronous_Functions.md#show_message_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_message_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_message_async.htm)

<a id="p-133fd19741ce"></a>

## show_question_async

Эта функция открывает окно и отображает вопрос, который вы определяете в функции пользователю.

[Сигнатура и параметры show_question_async](../API/Asynchronous_Functions.md#show_question_async)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_question_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Dialog/show_question_async.htm)

<a id="p-b1f81b9ac6c6"></a>

## Facebook

Facebook является одним из самых важных сайтов социальных сетей в интернете, и многие игры и разработчики в настоящее время имеют свои собственные страницы для размещения игр и средств массовой информации. GameMaker имеет расширение, которое позволяет вам подключаться к Facebook и выполнять определенные действия и задачи, которые их API допускает.

Ниже приводятся устаревшие функции, которые были применимы только к наследию Facebook API.

Ниже перечислены функции для интеграции вашей игры с Facebook:

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Facebook/Facebook.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Facebook/Facebook.htm)

<a id="p-16cfbcfd869b"></a>

## HTTP

В этом разделе перечислены различные асинхронные функции HTTP, имеющиеся в GameMaker году.

Разделы страницы — Request Functions, URLs, Making Requests, Connection Timeout, Cross-Domain Issues, Function Reference, Requests, Timeouts, Cross-Domain.

HTTP означает протокол передачи текста, который является протоколом для коммуникации в World Wide Web.

Запросы HTTP направляются на веб-сервер, который отвечает ответом.

GameMaker позволит создать и отправить запросы HTTP с использованием функций на этой странице.

ПРИМЕЧАНИЕ Время подключения не установлено на веб-платформах.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/HTTP.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/HTTP.htm)

<a id="p-ba84b3344f2a"></a>

## http_get

Эта функция направляет запрос GET на указанный адрес для извлечения информации.

[Сигнатура и параметры http_get](../API/Asynchronous_Functions.md#http_get)

Разделы страницы — Async Callback.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get.htm)

<a id="p-68d2042567ce"></a>

## http_get_connect_timeout

Эта функция возвращает значение времени подключения в миллисекундах, используемое для запросов HTTP.

[Сигнатура и параметры http_get_connect_timeout](../API/Asynchronous_Functions.md#http_get_connect_timeout)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_connect_timeout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_connect_timeout.htm)

<a id="p-56a15f6f7a2c"></a>

## http_get_file

Эта функция соединяется с указанным URL для извлечения информации в виде файла.

[Сигнатура и параметры http_get_file](../API/Asynchronous_Functions.md#http_get_file)

Разделы страницы — Async Callback.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_file.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_file.htm)

<a id="p-5482bb157953"></a>

## http_get_request_crossorigin

Эта функция может использоваться для получения набора межродового типа для игр HTML5 и будет возвращать строки (на всех остальных платформах пустая строка " будет возвращена).

[Сигнатура и параметры http_get_request_crossorigin](../API/Asynchronous_Functions.md#http_get_request_crossorigin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_request_crossorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_get_request_crossorigin.htm)

<a id="p-bdae1c5c6b79"></a>

## http_post_string

Эта функция помещается струна с помощью метода HTTP POST.

[Сигнатура и параметры http_post_string](../API/Asynchronous_Functions.md#http_post_string)

Разделы страницы — Async Callback.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_post_string.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_post_string.htm)

<a id="p-c852d58a39c6"></a>

## http_request

Эта функция создает общий запрос HTTP и посылает его.

[Сигнатура и параметры http_request](../API/Asynchronous_Functions.md#http_request)

Разделы страницы — Async Callback.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_request.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_request.htm)

<a id="p-66662677e974"></a>

## http_set_connect_timeout

Эта функция устанавливает время подключения, используемое для запросов HTTP. Любые запросы, сделанные после вызова к этой функции, будут использовать это время.

[Сигнатура и параметры http_set_connect_timeout](../API/Asynchronous_Functions.md#http_set_connect_timeout)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_connect_timeout.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_connect_timeout.htm)

<a id="p-2b93f778fddb"></a>

## http_set_request_crossorigin

С помощью функции можно установить тип перекрестного происхождения для использования при загрузке изображений из файла (используя sprite_add()) или отправке заказных запросов HTTP на серверы (например, с использованием http_post_string()). Функция предназначена исключительно для платформы HTML5.

[Сигнатура и параметры http_set_request_crossorigin](../API/Asynchronous_Functions.md#http_set_request_crossorigin)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_request_crossorigin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/HTTP/http_set_request_crossorigin.htm)

<a id="p-e65a39194d7c"></a>

## Push Notifications

Функциональность мобильных уведомлений о движении по туловищу была разделена на дополнительные.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asynchronous_Functions/Push_Notifications/Push_Notifications.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asynchronous_Functions/Push_Notifications/Push_Notifications.htm)
