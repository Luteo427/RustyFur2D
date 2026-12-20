# AnimToTexture

[Все модули](README.md)

## `` AnimToTextureDataAsset:GetIndexFromAnimSequence ``

Находит индекс AnimSequence в массиве анимаций.
Возвращаются только включённые элементы.
Если не найдено, возвращается –1.

`` /Script/AnimToTexture.AnimToTextureDataAsset:GetIndexFromAnimSequence ``

## `` AnimToTextureInstancePlaybackLibrary:BatchUpdateInstancesAutoPlayData ``

Обновляет все экземпляры заданными значениями Transforms и AutoPlayData
@param bMarkRenderStateDirty: если true, то изменения вступают в силу мгновенно. При обновлении нескольких экземпляров устанавливайте значение true только для последнего экземпляра

`` /Script/AnimToTexture.AnimToTextureInstancePlaybackLibrary:BatchUpdateInstancesAutoPlayData ``

## `` AnimToTextureInstancePlaybackLibrary:BatchUpdateInstancesFrameData ``

Обновляет все экземпляры заданными значениями Transforms и FrameData
@param bMarkRenderStateDirty: если true, то изменения вступают в силу мгновенно. При обновлении нескольких экземпляров устанавливайте значение true только для последнего экземпляра

`` /Script/AnimToTexture.AnimToTextureInstancePlaybackLibrary:BatchUpdateInstancesFrameData ``

## `` AnimToTextureInstancePlaybackLibrary:GetAutoPlayDataFromDataAsset ``

Возвращает AutoPlayData с начальным и конечным кадрами для заданного AnimationIndex.
Если AnimationIndex выходит за пределы диапазона, возвращается значение false.

`` /Script/AnimToTexture.AnimToTextureInstancePlaybackLibrary:GetAutoPlayDataFromDataAsset ``

## `` AnimToTextureInstancePlaybackLibrary:SetupInstancedMeshComponent ``

Добавляет экземпляры и выделяет необходимые CustomData.
@param bAutoPlay: Если true, будут выделены требуемые CustomData для работы с AutoPlayData. Если false, будут выделены FrameData./

`` /Script/AnimToTexture.AnimToTextureInstancePlaybackLibrary:SetupInstancedMeshComponent ``

## `` AnimToTextureInstancePlaybackLibrary:UpdateInstanceAutoPlayData ``

Обновляет один экземпляр заданными значениями AutoPlayData
@param bMarkRenderStateDirty: если true, то изменения вступают в силу мгновенно. При обновлении нескольких экземпляров устанавливайте значение true только для последнего экземпляра

`` /Script/AnimToTexture.AnimToTextureInstancePlaybackLibrary:UpdateInstanceAutoPlayData ``

## `` AnimToTextureInstancePlaybackLibrary:UpdateInstanceFrameData ``

* Обновляет один экземпляр заданными значениями FrameData
@param bMarkRenderStateDirty: если true, то изменения вступают в силу мгновенно. При обновлении нескольких экземпляров устанавливайте значение true только для последнего экземпляра

`` /Script/AnimToTexture.AnimToTextureInstancePlaybackLibrary:UpdateInstanceFrameData ``

