# AppleARKitFaceSupport

[Все модули](README.md)

## `` AppleARKitFaceMeshComponent:CreateMesh ``

Создать исходную сетку лица из необработанных данных сетки

@param  Vertices                        Буфер вершин всех их положений, используемых для этой секции сетки.
@param  Triangles                       Буфер индекса, указывающий, какие вершины составляют каждый треугольник. Длина должна быть кратной 3.
@param  UV0                                     Необязательный массив координат текстур для каждой вершины. Если предоставлено, должно быть той же длины, что и массив вершин.

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:CreateMesh ``

## `` AppleARKitFaceMeshComponent:GetFaceBlendShapeAmount ``

Возвращает значение указанной переходной формы

@param BlendShape                    Переходная форма для запроса

@return Возвращает текущую степень применения переходной формы

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:GetFaceBlendShapeAmount ``

## `` AppleARKitFaceMeshComponent:GetLastUpdateFrameNumber ``

Возвращает номер кадра, который в последний раз использовался для обновления данного компонента

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:GetLastUpdateFrameNumber ``

## `` AppleARKitFaceMeshComponent:GetLastUpdateTimestamp ``

Возвращает отметку времени, которая в последний раз использовалась для обновления данного компонента

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:GetLastUpdateTimestamp ``

## `` AppleARKitFaceMeshComponent:GetTransform ``

Получить преобразование, обнаруженное камерой дополненной реальности

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:GetTransform ``

## `` AppleARKitFaceMeshComponent:OnRep_RemoteCurves ``

Объединяет значения дельты кривых граней и передаёт их LiveLink

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:OnRep_RemoteCurves ``

## `` AppleARKitFaceMeshComponent:PublishViaLiveLink ``

Запускает публикацию LiveLink данных этого компонента лица, чтобы они могли использоваться системой анимации

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:PublishViaLiveLink ``

## `` AppleARKitFaceMeshComponent:ServerUpdateFaceCurves ``

Отправляет обновлённые кривые от клиента на сервер, чтобы он мог реплицировать их на другие клиенты

@param ClientCurves Набор обновлённых кривых клиента

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:ServerUpdateFaceCurves ``

## `` AppleARKitFaceMeshComponent:SetAutoBind ``

Если для автоматической привязки задано значение true, то этот компонент будет обновляться каждый такт на основе локальных данных отслеживания лица. Если автоматическая привязка отключена, то тактовые сигналы тоже отключены

@param       bAutoBind                       true для включения, false для отключения

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:SetAutoBind ``

## `` AppleARKitFaceMeshComponent:SetBlendShapeAmount ``

Устанавливает величину для данной переходной формы

@param  BlendShape                      Изменяемая переходная форма 
@param  Amount                          Степень влияния переходной формы (от 0 до 1)

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:SetBlendShapeAmount ``

## `` AppleARKitFaceMeshComponent:SetBlendShapes ``

Задать все переходные формы для этого экземпляра из набора переходных форм

@param BlendShapes                     Набор переходных форм, соответствующих сетке лица

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:SetBlendShapes ``

## `` AppleARKitFaceMeshComponent:UpdateMesh ``

Обновляет вершины сетки лица. Топология и развёртка не изменяются после создания, поэтому обновляются только вершины

@param  Vertices                        Буфер вершин всех их положений, используемых для этой секции сетки.

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:UpdateMesh ``

## `` AppleARKitFaceMeshComponent:UpdateMeshFromBlendShapes ``

Создать/заменить сетку лица из текущего набора переходных форм, если устройство поддерживает её

`` /Script/AppleARKitFaceSupport.AppleARKitFaceMeshComponent:UpdateMeshFromBlendShapes ``

