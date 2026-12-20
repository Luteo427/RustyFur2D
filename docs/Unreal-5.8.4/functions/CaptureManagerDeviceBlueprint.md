# CaptureManagerDeviceBlueprint

[Все модули](README.md)

## `` CaptureManagerDeviceBatchDownloadLibrary:CancelBatchDownload ``

Отменить пакетную загрузку. Текущий дубль завершается с ошибкой «Отменено»
а остальные дубли пропускаются.

@param Session  Дескриптор сеанса из ConnectToDevice.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBatchDownloadLibrary:CancelBatchDownload ``

## `` CaptureManagerDeviceBatchDownloadLibrary:DownloadDeviceTakesBatch ``

Загрузить несколько дублей последовательно из подключённого устройства.

@param Session                Дескриптор сеанса из ConnectToDevice.
@param Takes                  Дубли для загрузки (из GetDeviceTakes, с возможностью фильтрации).
@param DownloadRootDirectory  Локальный каталог для загрузки. Подкаталоги создаются для каждого дубля. Если подкаталог уже существует, он сначала будет удалён.
@param OnTakeSuccess          Вызывается в игровом потоке по завершении каждого дубля.
@param OnTakeFailed           Вызывается в игровом потоке при сбое каждого дубля.
@param OnTakeProgress         Вызывается в игровом потоке с информацией о ходе загрузки (от 0,0 до 1,0) для каждого дубля.
@param OnAllComplete Вызывается в игровом потоке после обработки всех дублей.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBatchDownloadLibrary:DownloadDeviceTakesBatch ``

## `` CaptureManagerDeviceBatchDownloadLibrary:DownloadDeviceTakesBatchSync ``

Последовательно загружить несколько дублей с подключённого устройства, блокируя выполнение до завершения всех загрузок.

@param Session                Дескриптор сеанса из ConnectToDevice.
@param Takes                  Дубли для загрузки (из GetDeviceTakes, с возможностью фильтрации).
@param DownloadRootDirectory  Локальный каталог для загрузки. Подкаталоги создаются для каждого дубля. Если подкаталог уже существует, он сначала будет удалён.
@return                       Возвращает результаты для каждого дубля со статусом успеха/сбоя и путями.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBatchDownloadLibrary:DownloadDeviceTakesBatchSync ``

## `` CaptureManagerDeviceBlueprintLibrary:CancelDeviceDownload ``

Отменить активную загрузку по имени дубля.
Для обратного вызова OnFailure загрузки будет вызвана ошибка отмены.

@param Session       Дескриптор сеанса из ConnectToDevice.
@param TakeName      Название дубля, загрузку которого нужно отменить.
@param ErrorMessage  Заполняется при сбое описанием причины, по которой не удалось выполнить отмену.
@return              Возвращает true, если загрузка для этого дубля была найдена и её отмена была инициирована. False, если для этого дубля нет активной загрузки.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:CancelDeviceDownload ``

## `` CaptureManagerDeviceBlueprintLibrary:ConnectToDevice ``

Подключиться к устройству (например, LiveLink Face на iPhone/iPad) по IP-адресу.
Возвращает дескриптор сеанса через OnSuccess, используемый всеми последующими операциями устройства.

Примечание: устройство использует второй порт для передачи файлов, сообщаемый во время
подключения. Если загрузки завершаются ошибкой (при успешном подключении), проверьте, что
этот порт также доступен через любые брандмауэры.

@param DeviceName      Необязательное отображаемое название устройства. Сохраняется в сеансе для использования в журналах и сообщениях об ошибках. По умолчанию — «IP:Port», если значение пусто.
@param IpAddress       IP-адрес устройства.
@param Port            По умолчанию: 14785.
@param TimeoutSeconds Максимальное время ожидания подключения.
@param OnSuccess       Вызывается в игровом потоке при подключении.
@param OnFailure       Вызывается в игровом потоке при сбое подключения или истечении времени ожидания.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:ConnectToDevice ``

## `` CaptureManagerDeviceBlueprintLibrary:ConnectToDeviceSync ``

Подключиться к устройству и блокировать выполнение до подключения или истечения времени ожидания.
Предназначено для сценариев Python и других случаев, где допустима блокировка выполнения.

@param DeviceName      Необязательное отображаемое название устройства. По умолчанию — «IP:Port», если значение пусто.
@param IpAddress       IP-адрес устройства.
@param Port            По умолчанию: 14785.
@param TimeoutSeconds Максимальное время ожидания подключения.
@param ErrorCode Код ошибки при сбое.
@param ErrorMessage    Описание ошибки при сбое.
@return                Возвращает дескриптор сеанса в случае успеха, nullptr в случае сбоя.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:ConnectToDeviceSync ``

## `` CaptureManagerDeviceBlueprintLibrary:DisconnectDevice ``

Отключиться от устройства и освободить сеанс
Отменяет все выполняемые загрузки. Безопасно вызывать с пустым сеансом.

@param Session     Дескриптор сеанса для отключения.
@param OnComplete Вызывается в игровом потоке после полного завершения сеанса.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:DisconnectDevice ``

## `` CaptureManagerDeviceBlueprintLibrary:DisconnectDeviceSync ``

Отключиться от устройства, блокируя выполнение до полного завершения отключения.
Отменяет все выполняемые загрузки. Безопасно вызывать с пустым сеансом.

@param Session  Дескриптор сеанса для отключения.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:DisconnectDeviceSync ``

## `` CaptureManagerDeviceBlueprintLibrary:DownloadDeviceTake ``

Загрузить дубль из подключённого устройства в локальный каталог.
Загруженный каталог можно напрямую передать в Ingest Live Link Face.

@param Session                Дескриптор сеанса из ConnectToDevice.
@param TakeName               Название дубля для загрузки (из GetDeviceTakes).
@param DownloadRootDirectory  Локальный каталог для загрузки. Подкаталог с названием дубля создаётся автоматически. Если подкаталог уже существует, он сначала будет удален.
@param OnSuccess              Вызывается в игровом потоке после завершении загрузки.
@param OnFailure                             Вызывается в игровом потоке при сбое во время импорта.
@param OnProgress             Вызывается в игровом потоке с информацией о ходе загрузки (от 0,0 до 1,0).

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:DownloadDeviceTake ``

## `` CaptureManagerDeviceBlueprintLibrary:DownloadDeviceTakeSync ``

Загрузить дубль с подключённого устройства, блокируя выполнение до завершения загрузки.
Возвращённый каталог можно передать непосредственно в Ingest Live Link Face.

@param Session                Дескриптор сеанса из ConnectToDevice.
@param TakeName               Название дубля для загрузки (из GetDeviceTakes).
@param DownloadRootDirectory  Локальный каталог для загрузки. Подкаталог с названием дубля создаётся автоматически. Если подкаталог уже существует, он сначала будет удален.
@param ErrorCode              Код ошибки при сбое.
@param ErrorMessage           Описание ошибки при сбое.
@return                       Возвращает полный путь к загруженному каталогу дублей. При ошибке остаётся пустым.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:DownloadDeviceTakeSync ``

## `` CaptureManagerDeviceBlueprintLibrary:GetDeviceTakes ``

Получить список дублей, доступных на подключённом устройстве.

@param Session    Дескриптор сеанса из ConnectToDevice.
@param OnSuccess  Вызывается в игровом потоке при успешном получении данных.
@param OnFailure                             Вызывается в игровом потоке при сбое во время импорта.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:GetDeviceTakes ``

## `` CaptureManagerDeviceBlueprintLibrary:GetDeviceTakesSync ``

Получить список дублей, доступных на подключённом устройстве, блокируя выполнение до завершения операции.

@param Session       Дескриптор сеанса из ConnectToDevice.
@param     ErrorCode Код ошибки при сбое.
@param ErrorMessage  Описание ошибки при сбое.
@return             Возвращает массив информации о дубле. Пусто при сбое или отсутствии дублей.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceBlueprintLibrary:GetDeviceTakesSync ``

## `` CaptureManagerDeviceTakeFiltersLibrary:FilterTakesByDateRange ``

Фильтровать дубли по диапазону дат. Любую из границ можно не указывать — оставьте
контакт неподключённым в схеме или передайте FDateTime() в C++.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:FilterTakesByDateRange ``

## `` CaptureManagerDeviceTakeFiltersLibrary:FilterTakesBySlate ``

Фильтровать дубли по названию монтажного кадра. Поддерживает подстановочный знак (*). Без учёта регистра.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:FilterTakesBySlate ``

## `` CaptureManagerDeviceTakeFiltersLibrary:GetLargestTakes ``

Вернуть N крупнейших дублей по общему размеру файлов, отсортированных по убыванию размера.
Передать 1, чтобы получить самый большой дубль. Передать 0 или отрицательное значение, чтобы вернуть все отсортированные дубли.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:GetLargestTakes ``

## `` CaptureManagerDeviceTakeFiltersLibrary:GetLatestSlate ``

Вернуть все дубли из последнего монтажного кадра. Находит самый новый дубль,
затем возвращает все дубли с одним и тем же названием монтажного кадра.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:GetLatestSlate ``

## `` CaptureManagerDeviceTakeFiltersLibrary:GetLatestTakes ``

Вернуть N самых недавних дублей, отсортированных от новых к старым.
Передать 1, чтобы получить последний дубль. Передать 0 или отрицательное значение, чтобы вернуть все отсортированные дубли.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:GetLatestTakes ``

## `` CaptureManagerDeviceTakeFiltersLibrary:GetOldestTakes ``

Вернуть N самых старых дублей, отсортированных от старых к новым.
Передать 1, чтобы получить самый первый дубль. Передать 0 или отрицательное значение, чтобы вернуть все отсортированные дубли.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:GetOldestTakes ``

## `` CaptureManagerDeviceTakeFiltersLibrary:GetSmallestTakes ``

Вернуть N самых коротких дублей по общему размеру файлов, отсортированных по возрастанию размера.
Передать 1, чтобы получить самый короткий дубль. Передать 0 или отрицательное значение, чтобы вернуть все отсортированные дубли.

`` /Script/CaptureManagerDeviceBlueprint.CaptureManagerDeviceTakeFiltersLibrary:GetSmallestTakes ``

