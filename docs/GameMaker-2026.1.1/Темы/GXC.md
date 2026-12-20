# GXC

[Все разделы](../Темы.md)

<a id="p-98990383c435"></a>

## gxc_pause_movie_recording

Эта функция используется для остановки записи GXC, которая ранее была запущена с gxc_start_movie_recording().

[Сигнатура и параметры gxc_pause_movie_recording](../API/GXC.md#gxc_pause_movie_recording)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_pause_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_pause_movie_recording.htm)

<a id="p-6362057914cd"></a>

## gxc_resume_movie_recording

Эта функция используется для возобновления записи GXC, которая ранее была приостановлена на gxc_pause_movie_recording().

[Сигнатура и параметры gxc_resume_movie_recording](../API/GXC.md#gxc_resume_movie_recording)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_resume_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_resume_movie_recording.htm)

<a id="p-09dea2757d3c"></a>

## gxc_start_movie_recording

Эта функция используется для записи вызова на GXC. Вы указываете ширину, высоту и скорость рам записи, и булеан для записи звука или нет.

[Сигнатура и параметры gxc_start_movie_recording](../API/GXC.md#gxc_start_movie_recording)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| width | Real | Ширина записи |
| height | Real | Высота записи |
| fps | Real | Скорость (средний уровень) записи |
| record_audio | Boolean | Следует ли записывать звук (true) или нет (false) |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_start_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_start_movie_recording.htm)

<a id="p-b629aa0589d6"></a>

## gxc_stop_movie_recording

Эта функция используется для остановки записи GXC, которая ранее была запущена с gxc_start_movie_recording(). Она также передает запись на URL, указанный в аргументах, однако поведение отличается в зависимости от типа строки, указанной:

[Сигнатура и параметры gxc_stop_movie_recording](../API/GXC.md#gxc_stop_movie_recording)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| filename | String | Имя файла или адрес электронной почты, где запись должна быть сохранена или загружена |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_stop_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_stop_movie_recording.htm)

<a id="p-996d560aab61"></a>

## gxc_file_sync

Эта асинхронная функция синхронизирует изменения в файловой системе на платформе GX.games.

[Сигнатура и параметры gxc_file_sync](../API/GXC.md#gxc_file_sync)

| Поле или значение | Тип из таблицы | Назначение |
| --- | --- | --- |
| callback | Method or Script Function | Метод обратной связи, который должен быть выполнен при завершении синхронизации |

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/File_System/gxc_file_sync.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/File_System/gxc_file_sync.htm)

<a id="p-9b9b73b346c4"></a>

## GX.games Functions

В этом разделе излагаются функции, предусмотренные для платформы GX.games.

Разделы страницы — File System.

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/GXC_Functions.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/GXC_Functions.htm)

<a id="p-2860f524626c"></a>

## gx_share

Эта асинхронная функция используется на GX.games для обмена изображения (как буфер) или URL (как струна) через функцию обмена браузера.

[Сигнатура и параметры gx_share](../API/GXC.md#gx_share)

[Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Misc/gx_share.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Misc/gx_share.htm)
