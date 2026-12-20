# CaptureManagerIngestBlueprint

[Все модули](README.md)

## `` CaptureManagerIngestBlueprintLibrary:CancelIngest ``

Отменить процессы импорта из очереди или выполняющийся процесс импорта по его идентификатору.

Процессы импорта из очереди удаляются сразу, а их делегат события ошибки запускается с
сообщением об отмене. Выполняющиеся процессы импорта получают сигнал об остановке: узлы преобразования прерываются
при следующей проверке отмены, а частичный рабочий каталог очищается.

@param IngestId      Идентификатор, возвращаемый функцией асинхронного импорта.
@return                              True, если был найден идентификатор импорта и инициирован процесс отмены.
                                             False, если уже было завершено, отменено или недопустимо.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:CancelIngest ``

## `` CaptureManagerIngestBlueprintLibrary:FindTakeDirectories ``

Сканирует каталог на предмет содержимого, связанного с захватом, и возвращает список найденного.

Возвращает одну запись на каталог с хотя бы одним распознанным дефектом захвата
(видео, последовательность изображений, звук, калибровка или архив .cptake).

Массивы файлов заполняются только путём сканирования файловой системы, а не путём анализа метаданных .cptake.
Если для bIsTakeArchive задано значение true, а массивы файлов пусты, манифест .cptake будет
определяющим каталогом. Передать путь к каталогу непосредственно в импорт архива дублей.

@param SearchDirectory               Корневой каталог для поиска.
@param bRecursive                    Если true, выполнить рекурсивное переключение во вложенные каталоги. Прекращение рекурсии
                                                             в каталогах, содержащих дефекты захвата.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:FindTakeDirectories ``

## `` CaptureManagerIngestBlueprintLibrary:IngestCalibration ``

Асинхронно импортировать отдельный файл калибровки (.json). Формат (OpenCV или Unreal) определяется автоматически.

@param CalibrationFilePath           Путь к файлу JSON калибровки.
@param CalibrationName                       Название для ресурса калибровки. Должно быть уникальным для каждого импорта — определяет путь выходного ресурса. Если у нескольких файлов калибровки будут одинаковые имена (к примеру, calib.json), рекомендуется использовать имя родительской папки, чтобы различать их.
@param OnSuccess                                     Вызывается в потоке игры, если импорт удаётся выполнить успешно.
@param OnFailure                                     Вызывается в потоке игры, если импорт выполнить не удаётся.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestCalibration ``

## `` CaptureManagerIngestBlueprintLibrary:IngestCalibrationSync ``

Импортировать отдельный файл калибровки (.json). Формат (OpenCV или Unreal) определяется автоматически.
Создаёт ресурс данных видеозахвата без видеозаписи и одну запись калибровки камеры.
Доступ к калибровке через FootageCaptureData->CameraCalibrations[0].

@param CalibrationFilePath           Путь к файлу JSON калибровки.
@param CalibrationName                       Название для ресурса калибровки. Должно быть уникальным для каждого импорта — определяет путь выходного ресурса. Если у нескольких файлов калибровки будут одинаковые имена (к примеру, calib.json), рекомендуется использовать имя родительской папки, чтобы различать их.
@param OutErrorMessage                       Установка при сбое; описывает причину сбоя.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestCalibrationSync ``

## `` CaptureManagerIngestBlueprintLibrary:IngestLiveLinkFace ``

Асинхронно импортировать захват лица LiveLink. Поддерживает как текущий формат .cptake, так и формат лица LiveLink до версии 5.6.

@param TakeDirectoryPath             Путь к каталогу дубля, содержащему данные захвата лица LiveLink.
@param Params                                Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OnSuccess                             Вызывается в потоке игры при успешном выполнении импорта.
@param OnFailure                             Вызывается в потоке игры, если выполнить импорт не удаётся.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestLiveLinkFace ``

## `` CaptureManagerIngestBlueprintLibrary:IngestLiveLinkFaceSync ``

Импортировать захват лица LiveLink. Поддерживает как текущий формат .cptake, так и формат лица LiveLink до версии 5.6.

@param TakeDirectoryPath             Путь к каталогу дубля, содержащему данные захвата лица LiveLink.
@param Params                                Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OutErrorMessage               Установка при сбое; описывает причину сбоя.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestLiveLinkFaceSync ``

## `` CaptureManagerIngestBlueprintLibrary:IngestMonoVideo ``

Импортировать видеофайл с одной камеры (.mp4 или .mov) асинхронно.

@param VideoFilePath                 Путь к видеофайлу.
@param AudioFilePath                 Необязательно. Путь к отдельному звуковому файлу. Оставить пустым, чтобы использовать встроенный звук (если он присутствует).
@param Slate                                 Необязательно. Название монтажного кадра для импортированного дубля. Получено из имени файла видео (если пусто).
@param TakeNumber                    Необязательно. Номер дубля. По умолчанию значение равно 1, если меньше 1.
@param Params                                Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OnSuccess                             Вызывается в потоке игры при успешном выполнении импорта.
@param OnFailure                             Вызывается в потоке игры, если выполнить импорт не удаётся.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestMonoVideo ``

## `` CaptureManagerIngestBlueprintLibrary:IngestMonoVideoSync ``

Импортировать видеофайл с одной камеры (.mp4 или .mov).

@param VideoFilePath                 Путь к видеофайлу.
@param AudioFilePath                 Необязательно. Путь к отдельному звуковому файлу. Оставить пустым, чтобы использовать встроенный звук (если он присутствует).
@param Slate                                 Необязательно. Название монтажного кадра для импортированного дубля. Получено из имени файла видео (если пусто).
@param TakeNumber                    Необязательно. Номер дубля. По умолчанию значение равно 1, если меньше 1.
@param Params                                Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OutErrorMessage               Установка при сбое; описывает причину сбоя.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestMonoVideoSync ``

## `` CaptureManagerIngestBlueprintLibrary:IngestStereoVideo ``

Асинхронно импортировать стерео-видео с двух камер. Передать два видеофайла (.mp4/.mov) или две папки с последовательностями изображений.

@param VideoPathA                            Путь к первому видеофайлу или папке с последовательностью изображений. Становится основной камерой по умолчанию для обработки MHA.
@param VideoPathB                            Путь ко второму видеофайлу или папке с последовательностью изображений. Должен быть того же типа, что и первое видео (оба файла или обе папки). Становится вторичным отображением, преобразуется автоматически.
@param AudioFilePath                         Необязательно. Путь к выделенному звуковому файлу. Оставить пустым, если нет отдельного звука.
@param CalibrationFilePath           Необязательно. Путь к файлу калибровки (.json). Формат (OpenCV или Unreal) определяется автоматически на основе структуры JSON. Оставить пустым, если недоступно.
@param Slate                                         Необязательно. Название монтажного кадра для импортированного дубля. Получено из имени файла первого видео (если пусто).
@param TakeNumber                            Необязательно. Номер дубля. По умолчанию значение равно 1, если меньше 1.
@param Params                                        Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OnSuccess                                     Вызывается в потоке игры, если импорт удаётся выполнить успешно.
@param OnFailure                                     Вызывается в потоке игры, если импорт выполнить не удаётся.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestStereoVideo ``

## `` CaptureManagerIngestBlueprintLibrary:IngestStereoVideoSync ``

Импортировать стерео-видео с двух камер. Передать два видеофайла (.mp4/.mov) или две папки с последовательностями изображений.

@param VideoPathA                            Путь к первому видеофайлу или папке с последовательностью изображений. Становится основной камерой по умолчанию для обработки MHA.
@param VideoPathB                            Путь ко второму видеофайлу или папке с последовательностью изображений. Должен быть того же типа, что и первое видео (оба файла или обе папки). Становится вторичным отображением, преобразуется автоматически.
@param AudioFilePath                         Необязательно. Путь к выделенному звуковому файлу. Оставить пустым, если нет отдельного звука.
@param CalibrationFilePath           Необязательно. Путь к файлу калибровки (.json). Формат (OpenCV или Unreal) определяется автоматически на основе структуры JSON. Оставить пустым, если недоступно.
@param Slate                                         Необязательно. Название монтажного кадра для импортированного дубля. Получено из имени файла первого видео (если пусто).
@param TakeNumber                            Необязательно. Номер дубля. По умолчанию значение равно 1, если меньше 1.
@param Params                                        Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OutErrorMessage                       Установка при сбое; описывает причину сбоя.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestStereoVideoSync ``

## `` CaptureManagerIngestBlueprintLibrary:IngestTakeArchive ``

Импортировать архив дубля (.cptake) асинхронно. Принимает путь к каталогу или прямой путь к файлу .cptake.
Монтажный кадр, номер дубля и информация об устройстве считываются из метаданных архива.

@param TakeArchivePath               Путь к каталогу дубля или файлу .cptake. Если указан каталог, выполняется поиск файла .cptake автоматически.
@param Params                                Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OnSuccess                             Вызывается в потоке игры при успешном выполнении импорта.
@param OnFailure                             Вызывается в потоке игры, если выполнить импорт не удаётся.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestTakeArchive ``

## `` CaptureManagerIngestBlueprintLibrary:IngestTakeArchiveSync ``

Импортировать архив дубля (.cptake). Принимает путь к каталогу или прямой путь к файлу .cptake.
Монтажный кадр, номер дубля и информация об устройстве считываются из метаданных архива.

@param TakeArchivePath               Путь к каталогу дубля или файлу .cptake. Если указан каталог, выполняется поиск файла .cptake автоматически.
@param Params                                Настройки преобразования (формат пикселя, вращение, выходные форматы).
@param OutErrorMessage               Установка при сбое; описывает причину сбоя.

`` /Script/CaptureManagerIngestBlueprint.CaptureManagerIngestBlueprintLibrary:IngestTakeArchiveSync ``

