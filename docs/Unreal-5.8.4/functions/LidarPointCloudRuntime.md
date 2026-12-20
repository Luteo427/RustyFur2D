# LidarPointCloudRuntime

[Все модули](README.md)

## `` LidarPointCloud:ApplyColorToAllPoints ``

Применяет заданный цвет ко всем точкам

`` /Script/LidarPointCloudRuntime.LidarPointCloud:ApplyColorToAllPoints ``

## `` LidarPointCloud:ApplyColorToFirstPointByRay ``

Применяет заданный цвет к первой точке попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloud:ApplyColorToFirstPointByRay ``

## `` LidarPointCloud:ApplyColorToPointsByRay ``

Применяет заданный цвет ко всем точкам попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloud:ApplyColorToPointsByRay ``

## `` LidarPointCloud:ApplyColorToPointsInBox ``

Применяет заданный цвет ко всем точкам внутри кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloud:ApplyColorToPointsInBox ``

## `` LidarPointCloud:ApplyColorToPointsInSphere ``

Применяет заданный цвет ко всем точкам внутри сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloud:ApplyColorToPointsInSphere ``

## `` LidarPointCloud:BuildCollision ``

Строит сетку коллизии для облака, используя текущие настройки коллизии

`` /Script/LidarPointCloudRuntime.LidarPointCloud:BuildCollision ``

## `` LidarPointCloud:CalculateNormals ``

Вычисляет нормали для этого облака точек

`` /Script/LidarPointCloudRuntime.LidarPointCloud:CalculateNormals ``

## `` LidarPointCloud:CenterPoints ``

Центрирует это облако

`` /Script/LidarPointCloudRuntime.LidarPointCloud:CenterPoints ``

## `` LidarPointCloud:Export ``

Экспортирует это облако точек в файл с заданным именем.
Изучите поддерживаемые форматы экспорта.
Возвращает значение true, если успешно

`` /Script/LidarPointCloudRuntime.LidarPointCloud:Export ``

## `` LidarPointCloud:GetColliderPolys ``

Возвращает количество полигонов в модели столкновения или 0, если модель не построена

`` /Script/LidarPointCloudRuntime.LidarPointCloud:GetColliderPolys ``

## `` LidarPointCloud:GetDataSize ``

Возвращает объём памяти в Мбайтах, необходимый для хранения облака точек.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:GetDataSize ``

## `` LidarPointCloud:GetNumLODs ``

Завершение интерфейса UObject.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:GetNumLODs ``

## `` LidarPointCloud:GetPointsAsCopies ``

Возвращает массив с копиями точек из дерева
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение; в противном случае они будут указаны относительно центра облака.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:GetPointsAsCopies ``

## `` LidarPointCloud:GetPointsInBoxAsCopies ``

Возвращает массив с копиями точек в пределах заданного кубоида
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение; в противном случае они будут указаны относительно центра облака.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:GetPointsInBoxAsCopies ``

## `` LidarPointCloud:GetPointsInSphereAsCopies ``

Возвращает массив копий точек в пределах заданной сферы
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение; в противном случае они будут указаны относительно центра облака.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:GetPointsInSphereAsCopies ``

## `` LidarPointCloud:HasCollisionData ``

Возвращает значение true, если в октадереве построена коллизия

`` /Script/LidarPointCloudRuntime.LidarPointCloud:HasCollisionData ``

## `` LidarPointCloud:HasPointsByRay ``

Возвращает значение true, если по заданному лучу есть точки попадания.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:HasPointsByRay ``

## `` LidarPointCloud:HasPointsInBox ``

Возвращает значение true, если в заданном кубоиде есть какие-либо точки.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:HasPointsInBox ``

## `` LidarPointCloud:HasPointsInSphere ``

Возвращает значение true, если в заданной сфере есть какие-либо точки.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:HasPointsInSphere ``

## `` LidarPointCloud:HideAll ``

Помечает все точки как скрытые

`` /Script/LidarPointCloudRuntime.LidarPointCloud:HideAll ``

## `` LidarPointCloud:Initialize ``

Повторно инициализирует ресурс с новыми границами.
Предупреждение: это приведёт к удалению всех существующих данных!

`` /Script/LidarPointCloudRuntime.LidarPointCloud:Initialize ``

## `` LidarPointCloud:InsertPoint ``

Вставляет заданную точку в структуру октадерева.
Если для bRefreshPointsBounds установлено значение false, обязательно вызовите RefreshBounds() вручную, иначе центрирование облака может работать неправильно.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:InsertPoint ``

## `` LidarPointCloud:InsertPoints ``

Вставляет группу точек в многопоточную структуру октадерева.
Если для bRefreshPointsBounds установлено значение false, обязательно вызовите RefreshBounds() вручную, иначе центрирование облака может работать неправильно.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:InsertPoints ``

## `` LidarPointCloud:IsCentered ``

Возвращает значение true, если облако центрировано.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:IsCentered ``

## `` LidarPointCloud:IsFullyLoaded ``

Возвращает значение true, если облако полностью и постоянно загружено.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:IsFullyLoaded ``

## `` LidarPointCloud:LineTraceMulti ``

Выполняет тест рейкастинга для облака точек.
Заполняет результатами массив OutHits.
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение, в противном случае они будут указаны относительно центра облака.
Возвращает значение true при наличии попаданий.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:LineTraceMulti ``

## `` LidarPointCloud:LineTraceSingle ``

Выполняет тест рейкастинга для облака точек. При попадании возвращает указатель, в противном случае — nullptr.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:LineTraceSingle ``

## `` LidarPointCloud:LoadAllNodes ``

Постоянно загружает все узлы.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:LoadAllNodes ``

## `` LidarPointCloud:MarkPointVisibilityDirty ``

Этот параметр следует вызывать, если вручную были внесены какие-либо изменения в видимость отдельных точек.
Если он не отмечен как несохранённый, отрисовка может работать неоптимально.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:MarkPointVisibilityDirty ``

## `` LidarPointCloud:Merge ``

Объединяет данное облако точек с указанными

`` /Script/LidarPointCloudRuntime.LidarPointCloud:Merge ``

## `` LidarPointCloud:MergeSingle ``

Объединяет данное облако точек с указанным

`` /Script/LidarPointCloudRuntime.LidarPointCloud:MergeSingle ``

## `` LidarPointCloud:RefreshBounds ``

Пересчитывает и обновляет границы точек.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RefreshBounds ``

## `` LidarPointCloud:Reimport ``

Повторно импортирует облако из оригинального файла источника, перезаписывая любую текущую информацию о точке.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:Reimport ``

## `` LidarPointCloud:RemoveCollision ``

Удаляет сетку коллизии из облака.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemoveCollision ``

## `` LidarPointCloud:RemoveFirstPointByRay ``

Удаляет первую точку попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemoveFirstPointByRay ``

## `` LidarPointCloud:RemoveHiddenPoints ``

Удаляет все скрытые точки

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemoveHiddenPoints ``

## `` LidarPointCloud:RemovePoint ``

Пытается удалить указанную точку.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemovePoint ``

## `` LidarPointCloud:RemovePointsByRay ``

Удаляет все точки попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemovePointsByRay ``

## `` LidarPointCloud:RemovePointsInBox ``

Удаляет все точки в пределах указанного кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemovePointsInBox ``

## `` LidarPointCloud:RemovePointsInSphere ``

Удаляет все точки в пределах указанной сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RemovePointsInSphere ``

## `` LidarPointCloud:RestoreOriginalCoordinates ``

Восстанавливает оригинальные координаты

`` /Script/LidarPointCloudRuntime.LidarPointCloud:RestoreOriginalCoordinates ``

## `` LidarPointCloud:SetData ``

Повторно инициализирует облако с новым набором данных.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:SetData ``

## `` LidarPointCloud:SetLocationOffset ``

Применяет указанное смещение к этому облаку точек.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:SetLocationOffset ``

## `` LidarPointCloud:SetVisibilityOfFirstPointByRay ``

Устанавливает видимость первой точки попадания заданного луча.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:SetVisibilityOfFirstPointByRay ``

## `` LidarPointCloud:SetVisibilityOfPointsByRay ``

Устанавливает видимость точек попадания заданного луча.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:SetVisibilityOfPointsByRay ``

## `` LidarPointCloud:SetVisibilityOfPointsInBox ``

Устанавливает видимость точек в пределах указанного кубоида.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:SetVisibilityOfPointsInBox ``

## `` LidarPointCloud:SetVisibilityOfPointsInSphere ``

Устанавливает видимость точек в пределах указанной сферы.

`` /Script/LidarPointCloudRuntime.LidarPointCloud:SetVisibilityOfPointsInSphere ``

## `` LidarPointCloud:UnhideAll ``

Помечает все точки как видимые

`` /Script/LidarPointCloudRuntime.LidarPointCloud:UnhideAll ``

## `` LidarPointCloudBlueprintLibrary:AlignClouds ``

Выравнивает переданные облака с учётом относительного смещения их исходных координат. Содержит значение центровки группы.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:AlignClouds ``

## `` LidarPointCloudBlueprintLibrary:ApplyColorToFirstPointByRay ``

Применяет заданный цвет к первой точке попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ApplyColorToFirstPointByRay ``

## `` LidarPointCloudBlueprintLibrary:ApplyColorToPointsByRay ``

Применяет заданный цвет ко всем точкам попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ApplyColorToPointsByRay ``

## `` LidarPointCloudBlueprintLibrary:ApplyColorToPointsInBox ``

Применяет заданный цвет ко всем точкам внутри кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ApplyColorToPointsInBox ``

## `` LidarPointCloudBlueprintLibrary:ApplyColorToPointsInSphere ``

Применяет заданный цвет ко всем точкам внутри сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ApplyColorToPointsInSphere ``

## `` LidarPointCloudBlueprintLibrary:ArePointsByRay ``

Возвращает значение true, если по заданному лучу есть точки попадания.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ArePointsByRay ``

## `` LidarPointCloudBlueprintLibrary:ArePointsInBox ``

Возвращает значение true, если в заданном кубоиде есть какие-либо точки.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ArePointsInBox ``

## `` LidarPointCloudBlueprintLibrary:ArePointsInSphere ``

Возвращает значение true, если в заданной сфере есть какие-либо точки.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ArePointsInSphere ``

## `` LidarPointCloudBlueprintLibrary:Conv_LidarPointCloudNormalToVector ``

Преобразует нормаль облака точек лидара в вектор

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:Conv_LidarPointCloudNormalToVector ``

## `` LidarPointCloudBlueprintLibrary:Conv_VectorToLidarPointCloudNormal ``

Преобразует вектор в нормаль облака точек лидара

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:Conv_VectorToLidarPointCloudNormal ``

## `` LidarPointCloudBlueprintLibrary:CreatePointCloudEmpty ``

Возвращает новый, пустой объект облака точек.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:CreatePointCloudEmpty ``

## `` LidarPointCloudBlueprintLibrary:CreatePointCloudFromData ``

Возвращает новый объект облака точек, созданный на основе предоставленных данных.
Предупреждение: если используется асинхронная обработка, проверьте, чтобы данные не стали недействительны во время обработки!

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:CreatePointCloudFromData ``

## `` LidarPointCloudBlueprintLibrary:CreatePointCloudFromFile ``

Возвращает новый объект облака точек, импортированный с использованием настроек по умолчанию.
При использовании функции асинхронности процесс выполняется в фоновом режиме, не блокируя игровой поток.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:CreatePointCloudFromFile ``

## `` LidarPointCloudBlueprintLibrary:ExportPointCloudToFile ``

Экспортирует облако точек в файл с заданным именем.
Изучите поддерживаемые форматы экспорта.
Возвращает значение true, если успешно

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:ExportPointCloudToFile ``

## `` LidarPointCloudBlueprintLibrary:GetPointsInBoxAsCopies ``

Возвращает массив с копиями точек в пределах указанного кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:GetPointsInBoxAsCopies ``

## `` LidarPointCloudBlueprintLibrary:GetPointsInSphereAsCopies ``

Возвращает массив с копиями точек в пределах заданной сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:GetPointsInSphereAsCopies ``

## `` LidarPointCloudBlueprintLibrary:LineTraceMulti ``

Выполняет трассировку столкновения вдоль заданной линии и возвращает все встреченные попадания, включая первое блокирующее попадание.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:LineTraceMulti ``

## `` LidarPointCloudBlueprintLibrary:LineTraceSingle ``

Выполняет трассировку столкновений вдоль заданной линии и возвращает первое встреченное блокирующее попадание.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:LineTraceSingle ``

## `` LidarPointCloudBlueprintLibrary:NormalFromVector ``

Устанавливает заданную нормаль, используя предоставленный вектор

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:NormalFromVector ``

## `` LidarPointCloudBlueprintLibrary:RemoveFirstPointByRay ``

Удаляет первую точку попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:RemoveFirstPointByRay ``

## `` LidarPointCloudBlueprintLibrary:RemovePointsByRay ``

Удаляет все точки попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:RemovePointsByRay ``

## `` LidarPointCloudBlueprintLibrary:RemovePointsInBox ``

Удаляет все точки в пределах указанного кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:RemovePointsInBox ``

## `` LidarPointCloudBlueprintLibrary:RemovePointsInSphere ``

Удаляет все точки в пределах указанной сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:RemovePointsInSphere ``

## `` LidarPointCloudBlueprintLibrary:SetVisibilityOfFirstPointByRay ``

Устанавливает видимость первой точки попадания заданного луча.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:SetVisibilityOfFirstPointByRay ``

## `` LidarPointCloudBlueprintLibrary:SetVisibilityOfPointsByRay ``

Устанавливает видимость точек попадания заданного луча.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:SetVisibilityOfPointsByRay ``

## `` LidarPointCloudBlueprintLibrary:SetVisibilityOfPointsInBox ``

Устанавливает видимость точек в пределах указанного кубоида.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:SetVisibilityOfPointsInBox ``

## `` LidarPointCloudBlueprintLibrary:SetVisibilityOfPointsInSphere ``

Устанавливает видимость точек в пределах указанной сферы.

`` /Script/LidarPointCloudRuntime.LidarPointCloudBlueprintLibrary:SetVisibilityOfPointsInSphere ``

## `` LidarPointCloudComponent:ApplyColorToFirstPointByRay ``

Применяет заданный цвет к первой точке попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:ApplyColorToFirstPointByRay ``

## `` LidarPointCloudComponent:ApplyColorToPointsByRay ``

Применяет заданный цвет ко всем точкам попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:ApplyColorToPointsByRay ``

## `` LidarPointCloudComponent:ApplyColorToPointsInBox ``

Применяет заданный цвет ко всем точкам внутри кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:ApplyColorToPointsInBox ``

## `` LidarPointCloudComponent:ApplyColorToPointsInSphere ``

Применяет заданный цвет ко всем точкам внутри сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:ApplyColorToPointsInSphere ``

## `` LidarPointCloudComponent:ApplyRenderingParameters ``

Применяет к выбранному материалу определённые параметры отрисовки (яркость, насыщенность и т. д.)

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:ApplyRenderingParameters ``

## `` LidarPointCloudComponent:GetPointShape ``

Возвращает текущую форму из точек

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:GetPointShape ``

## `` LidarPointCloudComponent:GetPointsInBoxAsCopies ``

Заполняет массив копиями точек в пределах заданного кубоида.
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение; в противном случае они будут указаны относительно центра облака.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:GetPointsInBoxAsCopies ``

## `` LidarPointCloudComponent:GetPointsInSphereAsCopies ``

Заполняет массив копиями точек в пределах заданной сферы.
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение; в противном случае они будут указаны относительно центра облака.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:GetPointsInSphereAsCopies ``

## `` LidarPointCloudComponent:HasPointsByRay ``

Возвращает значение true, если по заданному лучу есть точки попадания.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:HasPointsByRay ``

## `` LidarPointCloudComponent:HasPointsInBox ``

Возвращает значение true, если в заданном кубоиде есть какие-либо точки.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:HasPointsInBox ``

## `` LidarPointCloudComponent:HasPointsInSphere ``

Возвращает значение true, если в заданной сфере есть какие-либо точки.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:HasPointsInSphere ``

## `` LidarPointCloudComponent:LineTraceMulti ``

Выполняет тест рейкастинга для облака точек.
Заполняет результатами массив OutHits.
При выборе ReturnWorldSpace местоположения точек будут преобразованы в абсолютное значение, в противном случае они будут указаны относительно центра облака.
Возвращает значение true при наличии попаданий.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:LineTraceMulti ``

## `` LidarPointCloudComponent:LineTraceSingle ``

Выполняет тест рейкастинга для облака точек. При попадании возвращает указатель, в противном случае — nullptr.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:LineTraceSingle ``

## `` LidarPointCloudComponent:RemoveFirstPointByRay ``

Удаляет первую точку попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:RemoveFirstPointByRay ``

## `` LidarPointCloudComponent:RemovePointsByRay ``

Удаляет все точки попадания заданного луча

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:RemovePointsByRay ``

## `` LidarPointCloudComponent:RemovePointsInBox ``

Удаляет все точки в пределах указанного кубоида

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:RemovePointsInBox ``

## `` LidarPointCloudComponent:RemovePointsInSphere ``

Удаляет все точки в пределах указанной сферы

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:RemovePointsInSphere ``

## `` LidarPointCloudComponent:SetPointShape ``

Устанавливает новую форму точки

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:SetPointShape ``

## `` LidarPointCloudComponent:SetVisibilityOfFirstPointByRay ``

Устанавливает видимость первой точки попадания заданного луча.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:SetVisibilityOfFirstPointByRay ``

## `` LidarPointCloudComponent:SetVisibilityOfPointsByRay ``

Устанавливает видимость точек попадания заданного луча.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:SetVisibilityOfPointsByRay ``

## `` LidarPointCloudComponent:SetVisibilityOfPointsInBox ``

Устанавливает видимость точек в пределах указанного кубоида.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:SetVisibilityOfPointsInBox ``

## `` LidarPointCloudComponent:SetVisibilityOfPointsInSphere ``

Устанавливает видимость точек в пределах указанной сферы.

`` /Script/LidarPointCloudRuntime.LidarPointCloudComponent:SetVisibilityOfPointsInSphere ``

