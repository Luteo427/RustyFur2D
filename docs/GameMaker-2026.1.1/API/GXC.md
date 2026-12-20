# GXC

[Алфавитный указатель](../Функции.md)

## gx_share

`gx_share(content, [title], [text], [filename])` → `Real`

**Статус** — Pure=`false`.

Эта функция делится буфером или url с использованием Web Share API (только Emprigen). Содержимое буфера будет совместно использоваться в качестве файла изображения. Возвращение 0 после успеха, -1 по ошибке. share_complete социальное асинковое событие будет спущено, когда доля будет завершена или отключится.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `content` | `Id.Buffer|String` | Обязательный | URL для обмена или индекс буфера для обмена (должен содержать данные с изображением PNG). |
| `title` | `String` | Необязательный | Название диалога обмена (факультативно). |
| `text` | `String` | Необязательный | Текст диалога обмена (факультативно). |
| `filename` | `String` | Необязательный | Имя файла должно быть представлено в диалоге обмена (факультативно). |

Подсказка имён компилятора — `gx_share(buffer,[title],[text],[filename])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function shares a buffer or a url using the Web Share API (Emscripten only). The buffer contents will be shared as an image file. Returns 0 on success, -1 on error. A share_complete social async event will be triggered when the share completes or fails.

`content` — The URL to share or the index of the buffer to share (must contain PNG image data).

`title` — The title for the share dialog (optional).

`text` — The text for the share dialog (optional).

`filename` — The filename to be presented in the share dialog (optional).

</details>

**Особенности применения**

- Функция возвращает 0 в случае успеха или -1 в случае ошибки.
- В конце страницы вы можете ознакомиться с примером, который можно найти в образе.

[Карточка темы](../Темы/GXC.md#p-2860f524626c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Misc/gx_share.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Misc/gx_share.htm)

## gxc_file_sync

`gxc_file_sync([callback],...)`

**Статус** — объявление только в fnames, модуль Opera GX.

Эта асинхронная функция синхронизирует изменения в файловой системе на платформе GX.games.

| Аргумент fnames | Назначение |
| --- | --- |
| `[callback]` | Необязательная функция, вызываемая после синхронизации. |
| `...` | Дополнительные аргументы по объявлению модуля. |

**Особенности применения**

- Вы должны называть эту функцию, когда вы можете назвать ее более чем одной игрой, например, Live Wolpaper и Game Strip, пишет и читает из файловой системы и вы хотите получить изменения, сделанные другой игрой в текущей.
- Из-за типа файловой системы, используемой в GameMaker при работе на GX.games, изменения, сделанные одной игрой, не будут автоматически забираться другой.
- Функция требует обратного вызова, который называется, когда синхронизация завершена.

[Карточка темы](../Темы/GXC.md#p-996d560aab61) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/File_System/gxc_file_sync.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/File_System/gxc_file_sync.htm)

## gxc_pause_movie_recording

`gxc_pause_movie_recording()`

**Статус** — объявление только в fnames, модуль Opera GX.

Эта функция используется для остановки записи GXC, которая ранее была запущена с gxc_start_movie_recording().

**Особенности применения**

- Это задержит запись фильма GXC, если ключ от побега будет нажат.

[Карточка темы](../Темы/GXC.md#p-98990383c435) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_pause_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_pause_movie_recording.htm)

## gxc_resume_movie_recording

`gxc_resume_movie_recording()`

**Статус** — объявление только в fnames, модуль Opera GX.

Эта функция используется для возобновления записи GXC, которая ранее была приостановлена на gxc_pause_movie_recording().

**Особенности применения**

- Это возобновит запись фильма, который в настоящее время приостановлен, если нажатие на входной ключ.

[Карточка темы](../Темы/GXC.md#p-6362057914cd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_resume_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_resume_movie_recording.htm)

## gxc_start_movie_recording

`gxc_start_movie_recording(width,height,fps,record_audio)`

**Статус** — объявление только в fnames, модуль Opera GX.

Эта функция используется для записи вызова на GXC. Вы указываете ширину, высоту и скорость рам записи, и булеан для записи звука или нет.

| Аргумент fnames | Назначение |
| --- | --- |
| `width` | Ширина записи в пикселях. |
| `height` | Высота записи в пикселях. |
| `fps` | Число кадров за секунду. |
| `record_audio` | При true включается запись звука. |

**Особенности применения**

- Это позволит начать видеозапись с разрешения 320x240 на 4 кадрах в секунду без записи звука.

[Карточка темы](../Темы/GXC.md#p-09dea2757d3c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_start_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_start_movie_recording.htm)

## gxc_stop_movie_recording

`gxc_stop_movie_recording(filename)`

**Статус** — объявление только в fnames, модуль Opera GX.

Эта функция используется для остановки записи GXC, которая ранее была запущена с gxc_start_movie_recording(). Она также передает запись на URL, указанный в аргументах, однако поведение отличается в зависимости от типа строки, указанной:

| Аргумент fnames | Назначение |
| --- | --- |
| `filename` | Имя файла или адрес назначения записи. Обработка зависит от вида строки. |

**Особенности применения**

- Метод URL следует использовать в тех случаях, когда запись требуется загружать в GXC, и файл должен сохраняться на месте только для проверки того, была ли запись успешной.

[Карточка темы](../Темы/GXC.md#p-b629aa0589d6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_stop_movie_recording.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/GXC/Challenges/gxc_stop_movie_recording.htm)
