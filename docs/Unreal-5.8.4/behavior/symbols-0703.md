# Записи 702001–703000

[По модулям](README.md) · [Предыдущий том](symbols-0702.md) · [Следующий том](symbols-0704.md)

<a id="sym-702001"></a>

## FOpenCVHelper::ProjectPoints

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 804 · function

```
bool FOpenCVHelper::ProjectPoints(const TArray<FVector> & ObjectPoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const FTransform & CameraPose,TArray<FVector2f> & OutImagePoints)
```

AST · строки 804–817

```
806 Объявляет — TArray<FVector2D> OutImagePointsDoublePrecision;
807 Если (ProjectPoints(ObjectPoints, FocalLength, ImageCenter, DistortionParameters, CameraPose, OutImagePointsDoublePrecision))
809   Перебор — for (const FVector2D& Point : OutImagePointsDoublePrecision)
811     Вызывает OutImagePoints.Add(FVector2f(Point.X, Point.Y))
814   Возвращает true
816 Возвращает false
```

<a id="sym-702002"></a>

## FOpenCVHelper::ProjectPoints

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 819 · function

```
bool FOpenCVHelper::ProjectPoints(const TArray<FVector> & ObjectPoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const FTransform & CameraPose,TArray<FVector2D> & OutImagePoints)
```

AST · строки 819–858

```
821 Ветка препроцессора — #if WITH_OPENCV
822   Объявляет — const int32 NumPoints = ObjectPoints.Num();
825   Объявляет — TArray<FVector> CvObjectPoints;
826   Вызывает CvObjectPoints.Reserve(NumPoints)
828   Перебор — for (const FVector& ObjectPoint : ObjectPoints)
830     Вызывает CvObjectPoints.Add(FOpenCVHelper::ConvertUnrealToOpenCV(ObjectPoint))
833   Объявляет — cv::Mat ObjectPointsMat = cv::Mat(NumPoints, 1, CV_64FC3, (void*)CvObjectPoints.GetData());
835   Объявляет — cv::Mat Rotation;
836   Объявляет — cv::Mat Translation;
837   Вызывает FOpenCVHelper::MakeObjectVectorsFromCameraPose(CameraPose, Rotation, Translation)
840   Объявляет — cv::Mat CameraMatrix = cv::Mat::eye(3, 3, CV_64F);
842   Записывает в CameraMatrix.at<double>(0, 0) значение FocalLength.X
843   Записывает в CameraMatrix.at<double>(1, 1) значение FocalLength.Y
844   Записывает в CameraMatrix.at<double>(0, 2) значение ImageCenter.X
845   Записывает в CameraMatrix.at<double>(1, 2) значение ImageCenter.Y
847   Объявляет — cv::Mat DistortionParametersMat = cv::Mat(DistortionParameters.Num(), 1, CV_32FC1, (void*)DistortionParameters.GetData());
849   Вызывает OutImagePoints.Init(FVector2D(0.0, 0.0), NumPoints)
850   Объявляет — cv::Mat ImagePointsMat = cv::Mat(NumPoints, 1, CV_64FC2, (void*)OutImagePoints.GetData());
852   Вызывает cv::projectPoints(ObjectPointsMat, Rotation, Translation, CameraMatrix, DistortionParametersMat, ImagePointsMat)
854   Возвращает true
855   Ветка препроцессора — #else
856     Возвращает false
```

<a id="sym-702003"></a>

## FOpenCVHelper::FitLine3D

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 860 · function

```
bool FOpenCVHelper::FitLine3D(const TArray<FVector> & InPoints,FVector & OutLine,FVector & OutPointOnLine)
```

AST · строки 860–887

```
862 Ветка препроцессора — #if WITH_OPENCV
863   Объявляет — const int32 NumPoints = InPoints.Num();
865   Если (NumPoints < 2)
867     Возвращает false
870   Объявляет — cv::Mat PointsMat(NumPoints, 1, CV_64FC3, (void*)InPoints.GetData());
873   Объявляет — constexpr int CParam = 0;
874   Объявляет — constexpr double RadiusAccuracy = 0.01;
875   Объявляет — constexpr double AngleAccuracy = 0.01;
877   Объявляет — cv::Vec6f LineAndPoint;
878   Вызывает cv::fitLine(PointsMat, LineAndPoint, cv::DIST_L2, CParam, RadiusAccuracy, AngleAccuracy)
880   Записывает в OutLine значение FVector(LineAndPoint[0], LineAndPoint[1], LineAndPoint[2])
881   Записывает в OutPointOnLine значение FVector(LineAndPoint[3], LineAndPoint[4], LineAndPoint[5])
883   Возвращает true
884   Ветка препроцессора — #else
885     Возвращает false
```

<a id="sym-702004"></a>

## FOpenCVHelper::ComputeReprojectionError

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 890 · function

```
double FOpenCVHelper::ComputeReprojectionError(const FTransform & CameraPose,const cv::Mat & CameraIntrinsicMatrix,const std::vector<cv::Point3f> & Points3d,const std::vector<cv::Point2f> & Points2d)
```

AST · строки 890–942

```
893 Объявляет — const int32 NumPoints3d = Points3d.size();
894 Объявляет — const int32 NumPoints2d = Points2d.size();
895 Если ((NumPoints3d == 0) || (NumPoints2d == 0) || (NumPoints3d != NumPoints2d))
897   Возвращает -1.0
900 Объявляет — const FMatrix CameraPoseMatrix = CameraPose.ToMatrixNoScale();
902 Объявляет — const cv::Mat Tcam = (cv::Mat_<double>(3, 1) << CameraPoseMatrix.M[3][0], CameraPoseMatrix.M[3][1], CameraPoseMatrix.M[3][2]);
904 Объявляет — cv::Mat Rcam = cv::Mat::zeros(3, 3, cv::DataType<double>::type);
905 Цикл — for (int32 Column = 0; Column < 3; ++Column)
907   Объявляет — FVector ColVec = CameraPoseMatrix.GetColumn(Column);
908   Записывает в Rcam.at<double>(Column, 0) значение ColVec.X
909   Записывает в Rcam.at<double>(Column, 1) значение ColVec.Y
910   Записывает в Rcam.at<double>(Column, 2) значение ColVec.Z
913 Объявляет — const cv::Mat Robj = Rcam.t();
915 Объявляет — cv::Mat Rrod;
916 Вызывает cv::Rodrigues(Robj, Rrod)
918 Объявляет — const cv::Mat Tobj = -Rcam.inv() * Tcam;
920 Объявляет — std::vector<cv::Point2f> ReprojectedPoints2d;
923 Вызывает cv::projectPoints(Points3d, Rrod, Tobj, CameraIntrinsicMatrix, cv::noArray(), ReprojectedPoints2d)
925 Если (ReprojectedPoints2d.size() != NumPoints2d)
927   Возвращает -1.0
931 Объявляет — double ReprojectionError = 0.0;
932 Цикл — for (int32 Index = 0; Index < NumPoints2d; ++Index)
934   Объявляет — const cv::Point2f& A = Points2d[Index];
935   Объявляет — const cv::Point2f& B = ReprojectedPoints2d[Index];
936   Объявляет — const cv::Point2f Diff = A - B;
938   Обновляет ReprojectionError операцией += с (Diff.x * Diff.x) + (Diff.y * Diff.y)
941 Возвращает ReprojectionError
```

<a id="sym-702005"></a>

## FOpenCVHelper::ComputeReprojectionError

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 945 · function

```
double FOpenCVHelper::ComputeReprojectionError(const TArray<FVector> & ObjectPoints,const TArray<FVector2f> & ImagePoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const FTransform & CameraPose)
```

AST · строки 945–1002

```
947 Ветка препроцессора — #if WITH_OPENCV
949   Объявляет — const int32 NumPoints3d = ObjectPoints.Num();
950   Объявляет — const int32 NumPoints2d = ImagePoints.Num();
951   Если ((NumPoints3d == 0) || (NumPoints2d == 0) || (NumPoints3d != NumPoints2d))
953     Возвращает -1.0
957   Объявляет — cv::Mat CameraMatrix = cv::Mat::eye(3, 3, CV_64F);
959   Записывает в CameraMatrix.at<double>(0, 0) значение FocalLength.X
960   Записывает в CameraMatrix.at<double>(1, 1) значение FocalLength.Y
961   Записывает в CameraMatrix.at<double>(0, 2) значение ImageCenter.X
962   Записывает в CameraMatrix.at<double>(1, 2) значение ImageCenter.Y
964   Объявляет — cv::Mat Rotation;
965   Объявляет — cv::Mat Translation;
966   Вызывает FOpenCVHelper::MakeObjectVectorsFromCameraPose(CameraPose, Rotation, Translation)
969   Объявляет — TArray<FVector3f> CvObjectPoints;
970   Перебор — for (const FVector& Point : ObjectPoints)
972     Объявляет — FVector CvPoint = ConvertUnrealToOpenCV(Point);
973     Вызывает CvObjectPoints.Add(FVector3f(CvPoint.X, CvPoint.Y, CvPoint.Z))
976   Объявляет — TArray<FVector2f> ProjectedPoints;
977   Вызывает ProjectedPoints.Init(FVector2f(), NumPoints2d)
979   Объявляет — cv::Mat ObjectPointsMat = cv::Mat(ObjectPoints.Num(), 1, CV_32FC3, (void*)CvObjectPoints.GetData());
980   Объявляет — cv::Mat ProjectedPointsMat = cv::Mat(ProjectedPoints.Num(), 1, CV_32FC2, (void*)ProjectedPoints.GetData());
983   Вызывает cv::projectPoints(ObjectPointsMat, Rotation, Translation, CameraMatrix, cv::noArray(), ProjectedPointsMat)
985   Если (ProjectedPoints.Num() != NumPoints2d)
987     Возвращает -1.0
991   Объявляет — double ReprojectionError = 0.0;
992   Цикл — for (int32 Index = 0; Index < NumPoints2d; ++Index)
994     Объявляет — const FVector2f Diff = ProjectedPoints[Index] - ImagePoints[Index];
995     Обновляет ReprojectionError операцией += с (Diff.X * Diff.X) + (Diff.Y * Diff.Y)
998   Возвращает ReprojectionError
999   Ветка препроцессора — #else
1000     Возвращает -1.0f
```

<a id="sym-702006"></a>

## FOpenCVLensDistortionParametersBase::ConvertToOpenCVDistortionCoefficients

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 1005 · function

```
cv::Mat FOpenCVLensDistortionParametersBase::ConvertToOpenCVDistortionCoefficients() const
```

AST · строки 1005–1029

```
1007 Если (bUseFisheyeModel)
1009   Объявляет — cv::Mat DistortionCoefficients(1, 4, CV_64F);
1010   Записывает в DistortionCoefficients.at<double>(0) значение K1
1011   Записывает в DistortionCoefficients.at<double>(1) значение K2
1012   Записывает в DistortionCoefficients.at<double>(2) значение K3
1013   Записывает в DistortionCoefficients.at<double>(3) значение K4
1014   Возвращает DistortionCoefficients
1016 Иначе
1018   Объявляет — cv::Mat DistortionCoefficients(1, 8, CV_64F);
1019   Записывает в DistortionCoefficients.at<double>(0) значение K1
1020   Записывает в DistortionCoefficients.at<double>(1) значение K2
1021   Записывает в DistortionCoefficients.at<double>(2) значение P1
1022   Записывает в DistortionCoefficients.at<double>(3) значение P2
1023   Записывает в DistortionCoefficients.at<double>(4) значение K3
1024   Записывает в DistortionCoefficients.at<double>(5) значение K4
1025   Записывает в DistortionCoefficients.at<double>(6) значение K5
1026   Записывает в DistortionCoefficients.at<double>(7) значение K6
1027   Возвращает DistortionCoefficients
```

<a id="sym-702007"></a>

## FOpenCVLensDistortionParametersBase::CreateOpenCVCameraMatrix

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 1031 · function

```
cv::Mat FOpenCVLensDistortionParametersBase::CreateOpenCVCameraMatrix(const FVector2D & InImageSize) const
```

AST · строки 1031–1039

```
1033 Объявляет — cv::Mat CameraMatrix = cv::Mat::eye(3, 3, CV_64F);
1034 Записывает в CameraMatrix.at<double>(0, 0) значение F.X * InImageSize.X
1035 Записывает в CameraMatrix.at<double>(1, 1) значение F.Y * InImageSize.Y
1036 Записывает в CameraMatrix.at<double>(0, 2) значение C.X * InImageSize.X
1037 Записывает в CameraMatrix.at<double>(1, 2) значение C.Y * InImageSize.Y
1038 Возвращает CameraMatrix
```

<a id="sym-702008"></a>

## FOpenCVHelper::IdentifyCharucoCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 1043 · function

```
bool FOpenCVHelper::IdentifyCharucoCorners(TArray<FColor> & Image,FIntPoint ImageSize,const FCharucoBoardConfig & BoardConfig,FCharucoCorners & OutCorners,const FIntRect & ROI)
```

AST · строки 1043–1208

```
1045 Ветка препроцессора — #if WITH_OPENCV
1046   Если (Image.IsEmpty())
1048     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: Image is empty")
1049     Возвращает false
1053   Объявляет — const int32 RequiredPixels = ImageSize.X * ImageSize.Y;
1054   Если (Image.Num() < RequiredPixels)
1056     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: Image buffer too small. Expected %d pixels, got %d", RequiredPixels, Image.Num())
1058     Возвращает false
1062   Если (BoardConfig.SquaresX <= 0 || BoardConfig.SquaresY <= 0)
1064     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: Invalid board dimensions (%d x %d squares). Must be positive.", BoardConfig.SquaresX, BoardConfig.SquaresY)
1066     Возвращает false
1069   Если (BoardConfig.SquareSize <= 0.0f || BoardConfig.MarkerSize <= 0.0f)
1071     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: Invalid sizes (SquareSize: %f, MarkerSize: %f). Must be positive.", BoardConfig.SquareSize, BoardConfig.MarkerSize)
1073     Возвращает false
1076   Если (BoardConfig.MarkerSize >= BoardConfig.SquareSize)
1078     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: MarkerSize (%f) must be smaller than SquareSize (%f).", BoardConfig.MarkerSize, BoardConfig.SquareSize)
1080     Возвращает false
1085   Объявляет — cv::Ptr<cv::aruco::Dictionary> Dictionary = UE::Aruco::Private::GetArucoDictionary(BoardConfig.Dictionary);
1087   Если (Dictionary == nullptr)
1089     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: Invalid ArUco dictionary")
1090     Возвращает false
1095   Объявляет — cv::Ptr<cv::aruco::CharucoBoard> CharucoBoard = cv::aruco::CharucoBoard::create( BoardConfig.SquaresX, BoardConfig.SquaresY, BoardConfig.SquareSize, BoardConfig.MarkerSize, Dictionary );
1105   Объявляет — cv::Mat CvImage(ImageSize.Y, ImageSize.X, CV_8UC4, Image.GetData());
1106   Объявляет — cv::Mat GrayImage;
1107   Вызывает cv::cvtColor(CvImage, GrayImage, cv::COLOR_BGRA2GRAY)
1111   Объявляет — bool bUsingROI = (ROI.Width() > 0 && ROI.Height() > 0);
1112   Объявляет — cv::Mat ProcessingImage = GrayImage;
1113   Объявляет — FIntPoint ROIOffset = FIntPoint::ZeroValue;
1115   Если (bUsingROI)
1119     Объявляет — int ROILeft = FMath::Clamp(ROI.Min.X, 0, ImageSize.X - 1);
1120     Объявляет — int ROITop = FMath::Clamp(ROI.Min.Y, 0, ImageSize.Y - 1);
1121     Объявляет — int ROIRight = FMath::Clamp(ROI.Max.X, ROILeft + 1, ImageSize.X);
1122     Объявляет — int ROIBottom = FMath::Clamp(ROI.Max.Y, ROITop + 1, ImageSize.Y);
1124     Записывает в ROIOffset значение FIntPoint(ROILeft, ROITop)
1125     Объявляет — cv::Rect ROIRect(ROILeft, ROITop, ROIRight - ROILeft, ROIBottom - ROITop);
1127     Записывает в ProcessingImage значение GrayImage(ROIRect)
1129     Вызывает UE_LOGF(LogOpenCVHelper, Verbose, "IdentifyCharucoCorners: Using ROI (%d,%d) to (%d,%d), size %dx%d", ROILeft, ROITop, ROIRight, ROIBottom, ProcessingImage.cols, ProcessingImage.rows)
1135   Объявляет — std::vector<int> MarkerIds;
1136   Объявляет — std::vector<std::vector<cv::Point2f>> MarkerCorners;
1137   Объявляет — cv::Ptr<cv::aruco::DetectorParameters> Parameters = cv::aruco::DetectorParameters::create();
1139   Вызывает cv::aruco::detectMarkers(ProcessingImage, Dictionary, MarkerCorners, MarkerIds, Parameters)
1143   Если (MarkerIds.empty())
1145     Вызывает UE_LOGF(LogOpenCVHelper, Warning, "IdentifyCharucoCorners: No ArUco markers detected")
1146     Возвращает false
1151   Вызывает OutCorners.Markers.Empty()
1153   Цикл — for (size_t MarkerIdx = 0; MarkerIdx < MarkerIds.size(); MarkerIdx++)
1155     Объявляет — FArucoMarker Marker;
1156     Записывает в Marker.MarkerID значение MarkerIds[MarkerIdx]
1158     Объявляет — constexpr int32 CornersPerMarker = 4;
1160     Цикл — for (int32 CornerIdx = 0; CornerIdx < CornersPerMarker; CornerIdx++)
1162       Объявляет — const float X = MarkerCorners[MarkerIdx][CornerIdx].x + (bUsingROI ? ROIOffset.X : 0);
1163       Объявляет — const float Y = MarkerCorners[MarkerIdx][CornerIdx].y + (bUsingROI ? ROIOffset.Y : 0);
1165       Записывает в Marker.Corners[CornerIdx] значение FVector2f(X, Y)
1168     Вызывает OutCorners.Markers.Add(Marker)
1172   Объявляет — std::vector<cv::Point2f> CharucoCorners;
1173   Объявляет — std::vector<int> CharucoIds;
1175   Если (MarkerIds.size() > 0)
1177     Вызывает cv::aruco::interpolateCornersCharuco(MarkerCorners, MarkerIds, ProcessingImage, CharucoBoard, CharucoCorners, CharucoIds)
1181   Если (CharucoIds.empty())
1183     Вызывает UE_LOGF(LogOpenCVHelper, Warning, "IdentifyCharucoCorners: No Charuco corners detected")
1184     Возвращает false
1188   Вызывает OutCorners.Corners.Empty()
1189   Вызывает OutCorners.CornerIds.Empty()
1191   Цикл — for (size_t CornerIdx = 0; CornerIdx < CharucoCorners.size(); CornerIdx++)
1193     Объявляет — const float X = CharucoCorners[CornerIdx].x + (bUsingROI ? ROIOffset.X : 0);
1194     Объявляет — const float Y = CharucoCorners[CornerIdx].y + (bUsingROI ? ROIOffset.Y : 0);
1196     Вызывает OutCorners.Corners.Add(FVector2f(X, Y))
1197     Вызывает OutCorners.CornerIds.Add(CharucoIds[CornerIdx])
1200   Вызывает UE_LOGF(LogOpenCVHelper, Verbose, "IdentifyCharucoCorners: Detected %d Charuco corners and %d ArUco markers", OutCorners.Corners.Num(), OutCorners.Markers.Num())
1203   Возвращает true
1204   Ветка препроцессора — #else
1205     Вызывает UE_LOGF(LogOpenCVHelper, Error, "IdentifyCharucoCorners: OpenCV not available")
1206     Возвращает false
```

<a id="sym-702009"></a>

## FOpenCVHelper::DrawCharucoCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 1211 · function

```
bool FOpenCVHelper::DrawCharucoCorners(const FCharucoCorners & Corners,UTexture2D * DebugTexture)
```

AST с фрагментами · строки 1211–1381

```
1213 Ветка препроцессора — #if WITH_OPENCV
1215   Если (!DebugTexture)
1217     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: Invalid texture (null)")
1218     Возвращает false
1221   Объявляет — FTexturePlatformData* PlatData = DebugTexture->GetPlatformData();
1222   Если (!PlatData || PlatData->Mips.Num() == 0)
1224     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: Missing platform data or mips")
1225     Возвращает false
1228   Если (PlatData->PixelFormat != PF_B8G8R8A8)
1230     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: Unsupported PixelFormat. Expected PF_B8G8R8A8, got %d", (int32)PlatData->PixelFormat)
1231     Возвращает false
1234   Объявляет — const int32 Width = DebugTexture->GetSizeX();
1235   Объявляет — const int32 Height = DebugTexture->GetSizeY();
1237   Если (Width <= 0 || Height <= 0)
1239     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: Invalid texture size %dx%d", Width, Height)
1240     Возвращает false
1243   Объявляет — FTexture2DMipMap& Mip = PlatData->Mips[0];
1244   Объявляет — uint8* TextureData = static_cast<uint8*>(Mip.BulkData.Lock(LOCK_READ_WRITE));
1246   Операция — ON_SCOPE_EXIT { if (Mip.BulkData.IsLocked()) { Mip.BulkData.Unlock(); } }
1254   Если (!TextureData)
1256     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: Failed to lock texture bulk data")
1257     Возвращает false
1260   Объявляет — const int32 BytesPerPixel = 4;
1262   Объявляет — const SIZE_T ExpectedSize = SIZE_T(Width) * SIZE_T(Height) * SIZE_T(BytesPerPixel);
1263   Объявляет — const SIZE_T BulkSize = Mip.BulkData.GetBulkDataSize();
1265   Если (BulkSize < ExpectedSize)
1267     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: BulkData too small. Expected >= %llu, got %llu", (unsigned long long)ExpectedSize, (unsigned long long)BulkSize)
1270     Вызывает Mip.BulkData.Unlock()
1271     Возвращает false
1274   Объявляет — const size_t Step = size_t(Width) * size_t(BytesPerPixel);
1275   Объявляет — cv::Mat CvImageBGRA(Height, Width, CV_8UC4, TextureData, Step);
1279   Объявляет — cv::Mat CvImageBGR;
1280   Вызывает cv::cvtColor(CvImageBGRA, CvImageBGR, cv::COLOR_BGRA2BGR)
1282   Объявляет — const bool bHasCharuco = !Corners.Corners.IsEmpty() && !Corners.CornerIds.IsEmpty();
1283   Объявляет — const bool bHasMarkers = !Corners.Markers.IsEmpty();
1285   Если (!bHasCharuco && !bHasMarkers)
1287     Вызывает Mip.BulkData.Unlock()
1288     Вызывает DebugTexture->UpdateResource()
1290     Возвращает true
1293   Если (bHasCharuco && (Corners.Corners.Num() != Corners.CornerIds.Num()))
1295     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: corners/ids size mismatch (%d vs %d)", Corners.Corners.Num(), Corners.CornerIds.Num())
1298     Вызывает Mip.BulkData.Unlock()
1299     Возвращает false
1302   Объявляет — std::vector<cv::Point2f> CharucoCorners;
1303   Объявляет — std::vector<int> CharucoIds;
1305   Если (bHasCharuco)
1307     Вызывает CharucoCorners.reserve(Corners.Corners.Num())
1308     Перебор — for (const FVector2f& Corner : Corners.Corners)
1310       Вызывает CharucoCorners.emplace_back(Corner.X, Corner.Y)
1313     Вызывает CharucoIds.reserve(Corners.CornerIds.Num())
1314     Перебор — for (int32 CornerId : Corners.CornerIds)
1316       Вызывает CharucoIds.push_back((int)CornerId)
1320   Объявляет — std::vector<std::vector<cv::Point2f>> MarkerCornerQuads;
1321   Объявляет — std::vector<int> MarkerIds;
1323   Если (bHasMarkers)
1325     Вызывает MarkerCornerQuads.reserve(Corners.Markers.Num())
1326     Вызывает MarkerIds.reserve(Corners.Markers.Num())
1328     Перебор — for (const FArucoMarker& ArucoMarker : Corners.Markers)
1330       Объявляет — std::vector<cv::Point2f> CornerQuad;
1332       Вызывает CornerQuad.reserve(4)
1334       Объявляет — constexpr int32 CornersPerAruco = 4;
1336       Цикл — for (int32 CornerIdx = 0; CornerIdx < CornersPerAruco; ++CornerIdx)
1338         Объявляет — const FVector2f& Corner = ArucoMarker.Corners[CornerIdx];
1339         Вызывает CornerQuad.emplace_back(Corner.X, Corner.Y)
1342       Вызывает MarkerCornerQuads.push_back(std::move(CornerQuad))
1343       Вызывает MarkerIds.push_back((int)ArucoMarker.MarkerID)
1347   Если (bHasCharuco)
1350     Цикл — for (size_t CornerIdx = 0; CornerIdx < CharucoCorners.size(); ++CornerIdx)
1352       Вызывает cv::circle(CvImageBGR, CharucoCorners[CornerIdx], 5, cv::Scalar(0, 255, 0), -1)
1355   Если (bHasMarkers)
1358     Перебор — for (const std::vector<cv::Point2f>& MarkerCornerQuad : MarkerCornerQuads)
1360       Цикл — for (size_t CornerQuadIdx = 0; CornerQuadIdx < MarkerCornerQuad.size(); ++CornerQuadIdx)
1362         Вызывает cv::line(CvImageBGR, MarkerCornerQuad[CornerQuadIdx], MarkerCornerQuad[(CornerQuadIdx + 1) % MarkerCornerQuad.size()], cv::Scalar(255, 0, 255), 2)
1368   Вызывает cv::cvtColor(CvImageBGR, CvImageBGRA, cv::COLOR_BGR2BGRA)
1370   Вызывает Mip.BulkData.Unlock()
1371   Вызывает DebugTexture->UpdateResource()
1373   Возвращает true
1375   Ветка препроцессора — #else
1377     Вызывает UE_LOGF(LogOpenCVHelper, Error, "DrawCharucoCorners: OpenCV not available (WITH_OPENCV=0)")
1378     Возвращает false
```

<a id="sym-702010"></a>

## FOpenCVHelper::GenerateCharucoBoard

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelper.cpp, строка 1384 · function

```
UTexture2D * FOpenCVHelper::GenerateCharucoBoard(const FCharucoBoardConfig & BoardConfig,FIntPoint ImageSize,int32 MarginSize)
```

AST с фрагментами · строки 1384–1504

```
1386 Ветка препроцессора — #if WITH_OPENCV
1389   Если (ImageSize.X <= 0 || ImageSize.Y <= 0)
1391     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: Invalid image dimensions (%d x %d). Must be positive.", ImageSize.X, ImageSize.Y)
1393     Возвращает nullptr
1396   Если (BoardConfig.SquaresX <= 0 || BoardConfig.SquaresY <= 0)
1398     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: Invalid board dimensions (%d x %d squares). Must be positive.", BoardConfig.SquaresX, BoardConfig.SquaresY)
1400     Возвращает nullptr
1403   Если (BoardConfig.SquareSize <= 0.0f || BoardConfig.MarkerSize <= 0.0f)
1405     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: Invalid sizes (SquareSize: %f, MarkerSize: %f). Must be positive.", BoardConfig.SquareSize, BoardConfig.MarkerSize)
1407     Возвращает nullptr
1410   Если (BoardConfig.MarkerSize >= BoardConfig.SquareSize)
1412     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: MarkerSize (%f) must be smaller than SquareSize (%f).", BoardConfig.MarkerSize, BoardConfig.SquareSize)
1414     Возвращает nullptr
1417   Если (MarginSize < 0)
1419     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: MarginSize (%d) cannot be negative.", MarginSize)
1420     Возвращает nullptr
1425   Объявляет — cv::Ptr<cv::aruco::Dictionary> Dictionary = UE::Aruco::Private::GetArucoDictionary(BoardConfig.Dictionary);
1427   Если (Dictionary == nullptr)
1429     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: Invalid ArUco dictionary")
1430     Возвращает nullptr
1435   Объявляет — cv::Ptr<cv::aruco::CharucoBoard> CharucoBoard = cv::aruco::CharucoBoard::create( BoardConfig.SquaresX, BoardConfig.SquaresY, BoardConfig.SquareSize, BoardConfig.MarkerSize, Dictionary );
1445   Объявляет — cv::Mat BoardImage;
1446   Вызывает CharucoBoard->draw(cv::Size(ImageSize.X, ImageSize.Y), BoardImage, MarginSize, 1)
1450   Объявляет — cv::Mat BoardImageBGRA;
1451   Вызывает cv::cvtColor(BoardImage, BoardImageBGRA, cv::COLOR_GRAY2BGRA)
1455   Объявляет — UTexture2D* NewTexture = UTexture2D::CreateTransient(ImageSize.X, ImageSize.Y, PF_B8G8R8A8);
1457   Если (!NewTexture)
1459     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: Failed to create texture")
1460     Возвращает nullptr
1465   Объявляет — FTexture2DMipMap& Mip = NewTexture->GetPlatformData()->Mips[0];
1467   Объявляет — uint8* TextureData = static_cast<uint8*>(Mip.BulkData.Lock(LOCK_READ_WRITE));
1469   Операция — ON_SCOPE_EXIT { if (Mip.BulkData.IsLocked()) { Mip.BulkData.Unlock(); } }
1477   Если (!TextureData)
1479     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: Failed to lock texture bulk data")
1481     Вызывает NewTexture->MarkAsGarbage()
1482     Возвращает nullptr
1485   Объявляет — const SIZE_T BufferSize = Mip.BulkData.GetBulkDataSize();
1486   Если (!SafeCopyMatToBuffer(BoardImageBGRA, TextureData, BufferSize))
1488     Вызывает NewTexture->MarkAsGarbage()
1489     Возвращает nullptr
1492   Вызывает Mip.BulkData.Unlock()
1494   Вызывает NewTexture->UpdateResource()
1496   Вызывает UE_LOGF(LogOpenCVHelper, Log, "GenerateCharucoBoard: Generated %dx%d Charuco board with %dx%d squares", ImageSize.X, ImageSize.Y, BoardConfig.SquaresX, BoardConfig.SquaresY)
1499   Возвращает NewTexture
1500   Ветка препроцессора — #else
1501     Вызывает UE_LOGF(LogOpenCVHelper, Error, "GenerateCharucoBoard: OpenCV not available")
1502     Возвращает nullptr
```

<a id="sym-702011"></a>

## OpenCVHelperModule::UnrealMalloc

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 23 · function

```
void * OpenCVHelperModule::UnrealMalloc(size_t Count,uint32_t Alignment)
```

AST · строки 23–33

```
25 Объявляет — void* Address = FMemory::Malloc(static_cast<SIZE_T>(Count), static_cast<uint32>(Alignment));
28 Объявляет — FScopeLock Lock(&UnrealAllocationsSetMutex);
29 Вызывает UnrealAllocationsSet.Add(Address)
32 Возвращает Address
```

<a id="sym-702012"></a>

## OpenCVHelperModule::UnrealFree

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 35 · function

```
void OpenCVHelperModule::UnrealFree(void * Original)
```

AST · строки 35–50

```
39 Объявляет — FScopeLock Lock(&UnrealAllocationsSetMutex);
41 Если (!UnrealAllocationsSet.Contains(Original))
43   Завершает вызов без значения
46 Вызывает UnrealAllocationsSet.Remove(Original)
49 Вызывает FMemory::Free(Original)
```

<a id="sym-702013"></a>

## FOpenCVHelperModule::FOpenCVHelperModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 58 · prototype

```
FOpenCVHelperModule::FOpenCVHelperModule()
```

[Разбор связанной реализации](symbols-0703.md#sym-702016)

<a id="sym-702014"></a>

## FOpenCVHelperModule::StartupModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 62 · prototype

```
void FOpenCVHelperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0703.md#sym-702017)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-702015"></a>

## FOpenCVHelperModule::ShutdownModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 63 · prototype

```
void FOpenCVHelperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0703.md#sym-702018)

<a id="sym-702016"></a>

## FOpenCVHelperModule::FOpenCVHelperModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 69 · function

```
FOpenCVHelperModule::FOpenCVHelperModule()
```

AST · строки 69–71

```
70 Инициализирует — : OpenCvDllHandle(nullptr)
71 Пустое тело функции.
```

<a id="sym-702017"></a>

## FOpenCVHelperModule::StartupModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 73 · function

```
void FOpenCVHelperModule::StartupModule()
```

AST · строки 73–99

```
75 Объявляет — const FString PluginDir = IPluginManager::Get().FindPlugin(TEXT("OpenCV"))->GetBaseDir();
77 Ветка препроцессора — #if WITH_OPENCV
79   Ветка препроцессора — #if defined(OPENCV_DLL_NAME)
80     Объявляет — const FString OpenCvBinPath = PluginDir / TEXT(UE_STRINGIZE(OPENCV_PLATFORM_PATH));
81     Объявляет — const FString DLLPath = OpenCvBinPath / TEXT(UE_STRINGIZE(OPENCV_DLL_NAME));
83     Вызывает FPlatformProcess::PushDllDirectory(*OpenCvBinPath)
84     Записывает в OpenCvDllHandle значение FPlatformProcess::GetDllHandle(*DLLPath)
85     Вызывает FPlatformProcess::PopDllDirectory(*OpenCvBinPath)
87     Если (OpenCvDllHandle == nullptr)
89       Завершает вызов без значения
96   Вызывает cv::unreal::SetMallocAndFree(&OpenCVHelperModule::UnrealMalloc, &OpenCVHelperModule::UnrealFree)
```

<a id="sym-702018"></a>

## FOpenCVHelperModule::ShutdownModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 101 · function

```
void FOpenCVHelperModule::ShutdownModule()
```

AST · строки 101–113

```
103 Ветка препроцессора — #if WITH_OPENCV
104   Если (OpenCvDllHandle)
106     Вызывает FPlatformProcess::FreeDllHandle(OpenCvDllHandle)
107     Записывает в OpenCvDllHandle значение nullptr
```

<a id="sym-702019"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Private/OpenCVHelperModule.cpp, строка 115 · prototype

```
IMPLEMENT_MODULE(FOpenCVHelperModule,OpenCVHelper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-702020"></a>

## IOpenCVHelperModule::~IOpenCVHelperModule

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/IOpenCVHelperModule.h, строка 15 · prototype

```
IOpenCVHelperModule::~IOpenCVHelperModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-702021"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVBlueprintFunctionLibrary.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenCVBlueprintFunctionLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-702022"></a>

## FOpenCVArucoDetectedMarker::FOpenCVArucoDetectedMarker

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVBlueprintFunctionLibrary.h, строка 42 · function

```
FOpenCVArucoDetectedMarker::FOpenCVArucoDetectedMarker()
```

AST · строки 42–45

```
43 Инициализирует — : Id(-1)
44 Пустое тело функции.
```

<a id="sym-702023"></a>

## UOpenCVBlueprintFunctionLibrary::OpenCVChessboardDetectCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVBlueprintFunctionLibrary.h, строка 74 · prototype

```
UE_API int32 UOpenCVBlueprintFunctionLibrary::OpenCVChessboardDetectCorners(const UTextureRenderTarget2D * InRenderTarget,const FIntPoint InPatternSize,const bool bDebugDrawCorners,UTexture2D * & OutDebugTexture,TArray<FVector2D> & OutDetectedCorners)
```

[Разбор связанной реализации](symbols-0702.md#sym-701979)

Комментарий исходника

```
Detects a camera calibration chessboard in the supplied image

@param InRenderTarget Input image in which to search for a chessboard
@param InPatternSize Number of interior corners on the physical chessboard (rows, columns)
@param bDebugDrawCorners If true, output a Texture2D showing the detected corner debug info overlaid on the input image
@param OutDebugTexture Output debug image (required if bDebugDrawCorners is True)
@param OutDetectedCorners Output array of corners detected in the input image
@return Total number of corners detected in the input image
```

<a id="sym-702024"></a>

## UOpenCVBlueprintFunctionLibrary::OpenCVArucoDetectMarkers

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVBlueprintFunctionLibrary.h, строка 91 · prototype

```
UE_API int32 UOpenCVBlueprintFunctionLibrary::OpenCVArucoDetectMarkers(const UTextureRenderTarget2D * InRenderTarget,const EOpenCVArucoDictionary InDictionary,const EOpenCVArucoDictionarySize InDictionarySize,const bool bDebugDrawMarkers,const bool bEstimatePose,const float InMarkerLengthInMeters,const FOpenCVLensDistortionParametersBase & InLensDistortionParameters,UTexture2D * & OutDebugTexture,TArray<FOpenCVArucoDetectedMarker> & OutDetectedMarkers)
```

[Разбор связанной реализации](symbols-0702.md#sym-701980)

Комментарий исходника

```
Detects all ArUco markers in the supplied image

@param InRenderTarget Input image in which to search for markers
@param InDictionary Which ArUco marker dictionary to use for detection
@param InDictionarySize The size of the ArUco marker dictionary
@param bDebugDrawMarkers If true, output a Texture2D showing the detected marker debug info overlaid on the input image
@param bEstimatePose If true, return the 3D pose for each marker relative to the camera position
@param InMarkerLengthInMeters Length in meters of one side of the physical marker (required if bEstimatePose is True)
@param InCameraCalibrationParameters Lens distortion parameters for the incoming image (required if bEstimatePose is True)
@param OutDebugTexture Output debug image (required if bDebugDrawMarkers is True)
@param OutDetectedMarkers Output array of markers detected in the input image
@return Total number of markers detected in the input image
```

<a id="sym-702025"></a>

## FOpenCVHelper::UnitVectorFromAxisEnum

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 134 · function

```
const FVector & FOpenCVHelper::UnitVectorFromAxisEnum(const EAxis Axis)
```

Границы Ctags · строки 134–137

```
136 Возвращает UnitVectors[std::underlying_type_t<EAxis>(Axis)]
```

<a id="sym-702026"></a>

## FOpenCVHelper::ConvertCoordinateSystem

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 140 · prototype

```
void FOpenCVHelper::ConvertCoordinateSystem(FTransform & Transform,const EAxis DstXInSrcAxis,const EAxis DstYInSrcAxis,const EAxis DstZInSrcAxis)
```

[Разбор связанной реализации](symbols-0702.md#sym-701984)

Комментарий исходника

```
Converts in-place the coordinate system of the given FTransform by specifying the source axes in terms of the destination axes
```

<a id="sym-702027"></a>

## FOpenCVHelper::ConvertUnrealToOpenCV

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 143 · prototype

```
void FOpenCVHelper::ConvertUnrealToOpenCV(FTransform & Transform)
```

[Разбор связанной реализации](symbols-0702.md#sym-701985)

Комментарий исходника

```
Converts in-place an FTransform in Unreal coordinates to OpenCV coordinates
```

<a id="sym-702028"></a>

## FOpenCVHelper::ConvertOpenCVToUnreal

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 146 · prototype

```
void FOpenCVHelper::ConvertOpenCVToUnreal(FTransform & Transform)
```

[Разбор связанной реализации](symbols-0702.md#sym-701986)

Комментарий исходника

```
Converts in-place an FTransform in OpenCV coordinates to Unreal coordinates
```

<a id="sym-702029"></a>

## FOpenCVHelper::ConvertUnrealToOpenCV

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 149 · prototype

```
FVector FOpenCVHelper::ConvertUnrealToOpenCV(const FVector & Transform)
```

[Разбор связанной реализации](symbols-0702.md#sym-701987)

Комментарий исходника

```
Converts an FVector in Unreal coordinates to OpenCV coordinates
```

<a id="sym-702030"></a>

## FOpenCVHelper::ConvertOpenCVToUnreal

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 152 · prototype

```
FVector FOpenCVHelper::ConvertOpenCVToUnreal(const FVector & Transform)
```

[Разбор связанной реализации](symbols-0702.md#sym-701988)

Комментарий исходника

```
Converts an FTransform in OpenCV coordinates to Unreal coordinates
```

<a id="sym-702031"></a>

## FOpenCVHelper::TextureFromCvMat

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 165 · prototype

```
UTexture2D * FOpenCVHelper::TextureFromCvMat(cv::Mat & Mat,const FString * PackagePath=nullptr,const FName * TextureName=nullptr)
```

[Разбор связанной реализации](symbols-0702.md#sym-701989)

Комментарий исходника

```
Creates a Texture from the given Mat, if its properties (e.g. pixel format) are supported.

@param Mat The OpenCV Mat to convert.
@param PackagePath Optional path to a package to create the texture in.
@param TextureName Optional name for the texture. Required if PackagePath is not nullptr.

@return Texture created out of the given OpenCV Mat.
```

<a id="sym-702032"></a>

## FOpenCVHelper::TextureFromCvMat

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 166 · prototype

```
UTexture2D * FOpenCVHelper::TextureFromCvMat(cv::Mat & Mat,UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0702.md#sym-701991)

<a id="sym-702033"></a>

## FOpenCVHelper::MakeCameraPoseFromObjectVectors

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 173 · prototype

```
void FOpenCVHelper::MakeCameraPoseFromObjectVectors(const cv::Mat & InRotation,const cv::Mat & InTranslation,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0702.md#sym-701992)

Комментарий исходника

```
Takes a rotation vector (in rodrigues form) and translation vector that represent a change of basis from object space to camera space (in OpenCV's coordinate system),
inverts them to generate a camera pose, and converts it to an FTransform in UE's coordinate system. 
The input rotation and translation vectors are expected to match the form of an "rvec" and "tvec" that are generated functions like cv::calibrateCamera() and cv::solvePnP()
```

<a id="sym-702034"></a>

## FOpenCVHelper::MakeObjectVectorsFromCameraPose

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 180 · prototype

```
void FOpenCVHelper::MakeObjectVectorsFromCameraPose(const FTransform & InTransform,cv::Mat & OutRotation,cv::Mat & OutTranslation)
```

[Разбор связанной реализации](symbols-0702.md#sym-701993)

Комментарий исходника

```
Takes a camera pose transform in UE's coordinate system, converts it to a rotation vector (in rodrigues form) and translation vector (in OpenCV's coordinate system),
and inverts them to generate vectors that represent a change of basis from object space to camera space.
The output rotation and translation vectors are expected to match the form of an "rvec" and "tvec" that are consumed by functions like cv::calibrateCamera() and cv::solvePnP()
```

<a id="sym-702035"></a>

## FOpenCVHelper::IdentifyArucoMarkers

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 184 · prototype

```
bool FOpenCVHelper::IdentifyArucoMarkers(TArray<FColor> & Image,FIntPoint ImageSize,EArucoDictionary DictionaryName,TArray<FArucoMarker> & OutMarkers)
```

[Разбор связанной реализации](symbols-0702.md#sym-701994)

Комментарий исходника

```
Identify a set of aruco markers in the input image that belong to the input aruco dictionary, and output the marker IDs and the 2D coordinates of the 4 corners of each marker
```

<a id="sym-702036"></a>

## FOpenCVHelper::DrawArucoMarkers

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 187 · prototype

```
bool FOpenCVHelper::DrawArucoMarkers(const TArray<FArucoMarker> & Markers,UTexture2D * DebugTexture)
```

[Разбор связанной реализации](symbols-0702.md#sym-701995)

Комментарий исходника

```
Draw a debug view of the input aruco markers on top of the input texture
```

<a id="sym-702037"></a>

## FOpenCVHelper::IdentifyCheckerboard

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 190 · prototype

```
bool FOpenCVHelper::IdentifyCheckerboard(TArray<FColor> & Image,FIntPoint ImageSize,FIntPoint CheckerboardDimensions,TArray<FVector2f> & OutCorners)
```

[Разбор связанной реализации](symbols-0702.md#sym-701996)

Комментарий исходника

```
Identify a checkerboard pattern in the input image with the given checkerboard dimensions (columns x rows), and output the 2D coordinates of the intersections between each checkerboard square
```

<a id="sym-702038"></a>

## FOpenCVHelper::IdentifyCheckerboard

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 193 · prototype

```
bool FOpenCVHelper::IdentifyCheckerboard(TArray<FColor> & Image,FIntPoint ImageSize,FIntRect RegionOfInterest,FIntPoint CheckerboardDimensions,TArray<FVector2f> & OutCorners)
```

[Разбор связанной реализации](symbols-0702.md#sym-701997)

Комментарий исходника

```
Identify a checkerboard pattern in a region of interest of the input image with the given checkerboard dimensions (columns x rows), and output the 2D coordinates of the intersections between each checkerboard square
```

<a id="sym-702039"></a>

## FOpenCVHelper::DrawCheckerboardCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 196 · prototype

```
bool FOpenCVHelper::DrawCheckerboardCorners(const TArray<FVector2f> & Corners,FIntPoint CheckerboardDimensions,UTexture2D * DebugTexture)
```

[Разбор связанной реализации](symbols-0702.md#sym-701998)

Комментарий исходника

```
Draw a debug view of the input checkerboard corners on top of the input texture
```

<a id="sym-702040"></a>

## FOpenCVHelper::DrawCheckerboardCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 199 · prototype

```
bool FOpenCVHelper::DrawCheckerboardCorners(const TArray<FVector2D> & Corners,FIntPoint CheckerboardDimensions,UTexture2D * DebugTexture)
```

[Разбор связанной реализации](symbols-0702.md#sym-701999)

Комментарий исходника

```
Draw a debug view of the input checkerboard corners on top of the input texture
```

<a id="sym-702041"></a>

## FOpenCVHelper::SolvePnP

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 202 · prototype

```
bool FOpenCVHelper::SolvePnP(const TArray<FVector> & ObjectPoints,const TArray<FVector2f> & ImagePoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,FTransform & OutCameraPose)
```

[Разбор связанной реализации](symbols-0702.md#sym-702000)

Комментарий исходника

```
Compute the camera pose that minimizes the reprojection error of the input object points and image points
```

<a id="sym-702042"></a>

## FOpenCVHelper::ProjectPoints

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 205 · prototype

```
bool FOpenCVHelper::ProjectPoints(const TArray<FVector> & ObjectPoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const FTransform & CameraPose,TArray<FVector2f> & OutImagePoints)
```

[Разбор связанной реализации](symbols-0703.md#sym-702001)

Комментарий исходника

```
Project the input object points to the 2D image plane defined by the input camera intrinsics and camera pose
```

<a id="sym-702043"></a>

## FOpenCVHelper::ProjectPoints

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 208 · prototype

```
bool FOpenCVHelper::ProjectPoints(const TArray<FVector> & ObjectPoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const TArray<float> & DistortionParameters,const FTransform & CameraPose,TArray<FVector2D> & OutImagePoints)
```

[Разбор связанной реализации](symbols-0703.md#sym-702002)

Комментарий исходника

```
Project the input object points to the 2D image plane defined by the input camera intrinsics and camera pose
```

<a id="sym-702044"></a>

## FOpenCVHelper::FitLine3D

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 211 · prototype

```
bool FOpenCVHelper::FitLine3D(const TArray<FVector> & InPoints,FVector & OutLine,FVector & OutPointOnLine)
```

[Разбор связанной реализации](symbols-0703.md#sym-702003)

Комментарий исходника

```
Find a 3D fit line that passes through the input points, as well as a point on that line
```

<a id="sym-702045"></a>

## FOpenCVHelper::ComputeReprojectionError

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 215 · prototype

```
double FOpenCVHelper::ComputeReprojectionError(const FTransform & CameraPose,const cv::Mat & CameraIntrinsicMatrix,const std::vector<cv::Point3f> & Points3d,const std::vector<cv::Point2f> & Points2d)
```

[Разбор связанной реализации](symbols-0703.md#sym-702004)

<a id="sym-702046"></a>

## FOpenCVHelper::ComputeReprojectionError

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 219 · prototype

```
double FOpenCVHelper::ComputeReprojectionError(const TArray<FVector> & ObjectPoints,const TArray<FVector2f> & ImagePoints,const FVector2D & FocalLength,const FVector2D & ImageCenter,const FTransform & CameraPose)
```

[Разбор связанной реализации](symbols-0703.md#sym-702005)

Комментарий исходника

```
Project the 3D objects points to the 2D image plane represented by the input camera intrinsics and pose, and compute the reprojection error (euclidean distance) between the input image points and the reprojected points
```

<a id="sym-702047"></a>

## FOpenCVHelper::IdentifyCharucoCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 222 · prototype

```
bool FOpenCVHelper::IdentifyCharucoCorners(TArray<FColor> & Image,FIntPoint ImageSize,const FCharucoBoardConfig & BoardConfig,FCharucoCorners & OutCorners,const FIntRect & ROI=FIntRect ())
```

[Разбор связанной реализации](symbols-0703.md#sym-702008)

Комментарий исходника

```
Identify Charuco corners in the input image with the given board configuration, and output the detected corners and their IDs
```

<a id="sym-702048"></a>

## FOpenCVHelper::DrawCharucoCorners

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 225 · prototype

```
bool FOpenCVHelper::DrawCharucoCorners(const FCharucoCorners & Corners,UTexture2D * DebugTexture)
```

[Разбор связанной реализации](symbols-0703.md#sym-702009)

Комментарий исходника

```
Draw a debug view of the input Charuco corners on top of the input texture
```

<a id="sym-702049"></a>

## FOpenCVHelper::GenerateCharucoBoard

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 228 · prototype

```
UTexture2D * FOpenCVHelper::GenerateCharucoBoard(const FCharucoBoardConfig & BoardConfig,FIntPoint ImageSize,int32 MarginSize=10)
```

[Разбор связанной реализации](symbols-0703.md#sym-702010)

Комментарий исходника

```
Generate a Charuco board image with the given configuration for display or printing
```

<a id="sym-702050"></a>

## FOpenCVLensDistortionParametersBase::FOpenCVLensDistortionParametersBase

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 245 · function

```
FOpenCVLensDistortionParametersBase::FOpenCVLensDistortionParametersBase()
```

AST · строки 245–258

```
246 Инициализирует — : K1(0.f) , K2(0.f) , P1(0.f) , P2(0.f) , K3(0.f) , K4(0.f) , K5(0.f) , K6(0.f) , F(FVector2D(1.f, 1.f)) , C(FVector2D(0.5f, 0.5f)) , bUseFisheyeModel(false)
257 Пустое тело функции.
```

<a id="sym-702051"></a>

## FOpenCVLensDistortionParametersBase::ConvertToOpenCVDistortionCoefficients

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 263 · prototype

```
cv::Mat FOpenCVLensDistortionParametersBase::ConvertToOpenCVDistortionCoefficients() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702006)

Комментарий исходника

```
Convert internal coefficients to OpenCV matrix representation
```

<a id="sym-702052"></a>

## FOpenCVLensDistortionParametersBase::CreateOpenCVCameraMatrix

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 266 · prototype

```
cv::Mat FOpenCVLensDistortionParametersBase::CreateOpenCVCameraMatrix(const FVector2D & InImageSize) const
```

[Разбор связанной реализации](symbols-0703.md#sym-702007)

Комментарий исходника

```
Convert internal normalized camera matrix to OpenCV pixel scaled matrix representation.
```

<a id="sym-702053"></a>

## FOpenCVLensDistortionParametersBase::operator ==

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 271 · function

```
bool FOpenCVLensDistortionParametersBase::operator ==(const FOpenCVLensDistortionParametersBase & Other) const
```

AST · строки 271–284

```
273 Возвращает (K1 == Other.K1 && K2 == Other.K2 && P1 == Other.P1 && P2 == Other.P2 && K3 == Other.K3 && K4 == Other.K4 && K5 == Other.K5 && K6 == Other.K6 && F == Other.F && C == Other.C && bUseFisheyeModel == Other.bUseFisheyeModel)
```

<a id="sym-702054"></a>

## FOpenCVLensDistortionParametersBase::operator !=

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 287 · function

```
bool FOpenCVLensDistortionParametersBase::operator !=(const FOpenCVLensDistortionParametersBase & Other) const
```

AST · строки 287–290

```
289 Возвращает !(*this == Other)
```

<a id="sym-702055"></a>

## FOpenCVLensDistortionParametersBase::IsIdentity

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 293 · function

```
bool FOpenCVLensDistortionParametersBase::IsIdentity() const
```

AST · строки 293–305

```
295 Возвращает (K1 == 0.0f && K2 == 0.0f && P1 == 0.0f && P2 == 0.0f && K3 == 0.0f && K4 == 0.0f && K5 == 0.0f && K6 == 0.0f && F == FVector2D(1.0f, 1.0f) && C == FVector2D(0.5f, 0.5f))
```

<a id="sym-702056"></a>

## FOpenCVLensDistortionParametersBase::IsSet

Plugins/Runtime/OpenCV/Source/OpenCVHelper/Public/OpenCVHelper.h, строка 307 · function

```
bool FOpenCVLensDistortionParametersBase::IsSet() const
```

AST · строки 307–310

```
309 Возвращает *this != FOpenCVLensDistortionParametersBase()
```

<a id="sym-702057"></a>

## cv::unreal::SetMallocAndFree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/include/opencv2/unreal.hpp, строка 18 · prototype

```
CV_EXPORTS_W void cv::unreal::SetMallocAndFree(TUnrealMalloc,TUnrealFree)
```

Комментарий исходника

```
Replaces the malloc and free functions used in the operator new/delete overrides
```

<a id="sym-702058"></a>

## cv::unreal::UnrealMalloc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 12 · prototype

```
std::atomic<TUnrealMalloc> cv::unreal::UnrealMalloc(nullptr)
```

Комментарий исходника

```
Keeps pointer to Unreal's FMemory::Malloc
```

<a id="sym-702059"></a>

## cv::unreal::UnrealFree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 15 · prototype

```
std::atomic<TUnrealFree> cv::unreal::UnrealFree(nullptr)
```

Комментарий исходника

```
Keeps pointer to Unreal's FMemory::Free
```

<a id="sym-702060"></a>

## cv::unreal::SetMallocAndFree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 17 · function

```
void cv::unreal::SetMallocAndFree(TUnrealMalloc InUnrealMalloc,TUnrealFree InUnrealFree)
```

AST · строки 17–24

```
22 Записывает в UnrealFree значение InUnrealFree
23 Записывает в UnrealMalloc значение InUnrealMalloc
```

<a id="sym-702061"></a>

## operator new

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 30 · function

```
void * operator new(std::size_t size)
```

AST · строки 30–34

```
32 Объявляет — const cv::unreal::TUnrealMalloc UnrealMalloc = cv::unreal::UnrealMalloc;
33 Возвращает UnrealMalloc ? UnrealMalloc(size, 0) : malloc(size)
```

<a id="sym-702062"></a>

## operator new

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 36 · function

```
void * operator new(std::size_t size,const std::nothrow_t &)
```

AST · строки 36–40

```
38 Объявляет — const cv::unreal::TUnrealMalloc UnrealMalloc = cv::unreal::UnrealMalloc;
39 Возвращает UnrealMalloc ? UnrealMalloc(size, 0) : malloc(size)
```

<a id="sym-702063"></a>

## operator new[]

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 42 · function

```
void * operator new[](std::size_t size)
```

AST · строки 42–46

```
44 Объявляет — const cv::unreal::TUnrealMalloc UnrealMalloc = cv::unreal::UnrealMalloc;
45 Возвращает UnrealMalloc ? UnrealMalloc(size, 0) : malloc(size)
```

<a id="sym-702064"></a>

## operator new[]

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 48 · function

```
void * operator new[](std::size_t size,const std::nothrow_t &)
```

AST · строки 48–52

```
50 Объявляет — const cv::unreal::TUnrealMalloc UnrealMalloc = cv::unreal::UnrealMalloc;
51 Возвращает UnrealMalloc ? UnrealMalloc(size, 0) : malloc(size)
```

<a id="sym-702065"></a>

## operator delete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 56 · function

```
void operator delete(void * p)
```

AST · строки 56–60

```
58 Объявляет — const cv::unreal::TUnrealFree UnrealFree = cv::unreal::UnrealFree;
59 Операция — UnrealFree ? UnrealFree(p) : free(p)
```

<a id="sym-702066"></a>

## operator delete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 62 · function

```
void operator delete(void * p,const std::nothrow_t &)
```

AST · строки 62–66

```
64 Объявляет — const cv::unreal::TUnrealFree UnrealFree = cv::unreal::UnrealFree;
65 Операция — UnrealFree ? UnrealFree(p) : free(p)
```

<a id="sym-702067"></a>

## operator delete[]

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 68 · function

```
void operator delete[](void * p)
```

AST · строки 68–72

```
70 Объявляет — const cv::unreal::TUnrealFree UnrealFree = cv::unreal::UnrealFree;
71 Операция — UnrealFree ? UnrealFree(p) : free(p)
```

<a id="sym-702068"></a>

## operator delete[]

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/UnrealModules/unreal/src/unreal.cpp, строка 74 · function

```
void operator delete[](void * p,const std::nothrow_t &)
```

AST · строки 74–78

```
76 Объявляет — const cv::unreal::TUnrealFree UnrealFree = cv::unreal::UnrealFree;
77 Операция — UnrealFree ? UnrealFree(p) : free(p)
```

<a id="sym-702069"></a>

## cv::aruco::DetectorParameters::DetectorParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 152 · prototype

```
cv::aruco::DetectorParameters::DetectorParameters()
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается DetectorParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-702070"></a>

## cv::aruco::DetectorParameters::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 153 · prototype

```
CV_WRAP Ptr<DetectorParameters> cv::aruco::DetectorParameters::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-702071"></a>

## cv::aruco::DetectorParameters::readDetectorParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 154 · prototype

```
CV_WRAP bool cv::aruco::DetectorParameters::readDetectorParameters(const FileNode & fn,Ptr<DetectorParameters> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-702072"></a>

## cv::aruco::detectMarkers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 221 · prototype

```
CV_EXPORTS_W void cv::aruco::detectMarkers(InputArray image,const Ptr<Dictionary> & dictionary,OutputArrayOfArrays corners,OutputArray ids,const Ptr<DetectorParameters> & parameters=DetectorParameters::create (),OutputArrayOfArrays rejectedImgPoints=noArray (),InputArray cameraMatrix=noArray (),InputArray distCoeff=noArray ())
```

Комментарий исходника

```
@brief Basic marker detection

@param image input image
@param dictionary indicates the type of markers that will be searched
@param corners vector of detected marker corners. For each marker, its four corners
are provided, (e.g std::vector<std::vector<cv::Point2f> > ). For N detected markers,
the dimensions of this array is Nx4. The order of the corners is clockwise.
@param ids vector of identifiers of the detected markers. The identifier is of type int
(e.g. std::vector<int>). For N detected markers, the size of ids is also N.
The identifiers have the same order than the markers in the imgPoints array.
@param parameters marker detection parameters
@param rejectedImgPoints contains the imgPoints of those squares whose inner code has not a
correct codification. Useful for debugging purposes.
@param cameraMatrix optional input 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeff optional vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements

Performs marker detection in the input image. Only markers included in the specific dictionary
are searched. For each detected marker, it returns the 2D position of its corner in the image
and its corresponding identifier.
Note that this function does not perform pose estimation.
@sa estimatePoseSingleMarkers,  estimatePoseBoard
```

<a id="sym-702073"></a>

## cv::aruco::estimatePoseSingleMarkers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 256 · prototype

```
CV_EXPORTS_W void cv::aruco::estimatePoseSingleMarkers(InputArrayOfArrays corners,float markerLength,InputArray cameraMatrix,InputArray distCoeffs,OutputArray rvecs,OutputArray tvecs,OutputArray _objPoints=noArray ())
```

Комментарий исходника

```
@brief Pose estimation for single markers

@param corners vector of already detected markers corners. For each marker, its four corners
are provided, (e.g std::vector<std::vector<cv::Point2f> > ). For N detected markers,
the dimensions of this array should be Nx4. The order of the corners should be clockwise.
@sa detectMarkers
@param markerLength the length of the markers' side. The returning translation vectors will
be in the same unit. Normally, unit is meters.
@param cameraMatrix input 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeffs vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param rvecs array of output rotation vectors (@sa Rodrigues) (e.g. std::vector<cv::Vec3d>).
Each element in rvecs corresponds to the specific marker in imgPoints.
@param tvecs array of output translation vectors (e.g. std::vector<cv::Vec3d>).
Each element in tvecs corresponds to the specific marker in imgPoints.
@param _objPoints array of object points of all the marker corners

This function receives the detected markers and returns their pose estimation respect to
the camera individually. So for each marker, one rotation and translation vector is returned.
The returned transformation is the one that transforms points from each marker coordinate system
to the camera coordinate system.
The marker corrdinate system is centered on the middle of the marker, with the Z axis
perpendicular to the marker plane.
The coordinates of the four corners of the marker in its own coordinate system are:
(-markerLength/2, markerLength/2, 0), (markerLength/2, markerLength/2, 0),
(markerLength/2, -markerLength/2, 0), (-markerLength/2, -markerLength/2, 0)
```

<a id="sym-702074"></a>

## cv::aruco::Board::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 283 · prototype

```
CV_WRAP Ptr<Board> cv::aruco::Board::create(InputArrayOfArrays objPoints,const Ptr<Dictionary> & dictionary,InputArray ids)
```

Комментарий исходника

```
@brief Provide way to create Board by passing necessary data. Specially needed in Python.

@param objPoints array of object points of all the marker corners in the board
@param dictionary the dictionary of markers employed for this board
@param ids vector of the identifiers of the markers in the board
```

<a id="sym-702075"></a>

## cv::aruco::Board::setIds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 294 · prototype

```
CV_WRAP void cv::aruco::Board::setIds(InputArray ids)
```

Комментарий исходника

```
@brief Set ids vector

@param ids vector of the identifiers of the markers in the board (should be the same size
as objPoints)

Recommended way to set ids vector, which will fail if the size of ids does not match size
of objPoints.
```

<a id="sym-702076"></a>

## cv::aruco::GridBoard::draw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 329 · prototype

```
CV_WRAP void cv::aruco::GridBoard::draw(Size outSize,OutputArray img,int marginSize=0,int borderBits=1)
```

Комментарий исходника

```
@brief Draw a GridBoard

@param outSize size of the output image in pixels.
@param img output image with the board. The size of this image will be outSize
and the board will be on the center, keeping the board proportions.
@param marginSize minimum margins (in pixels) of the board in the output image
@param borderBits width of the marker borders.

This function return the image of the GridBoard, ready to be printed.
```

<a id="sym-702077"></a>

## cv::aruco::GridBoard::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 346 · prototype

```
CV_WRAP Ptr<GridBoard> cv::aruco::GridBoard::create(int markersX,int markersY,float markerLength,float markerSeparation,const Ptr<Dictionary> & dictionary,int firstMarker=0)
```

Комментарий исходника

```
@brief Create a GridBoard object

@param markersX number of markers in X direction
@param markersY number of markers in Y direction
@param markerLength marker side length (normally in meters)
@param markerSeparation separation between two markers (same unit as markerLength)
@param dictionary dictionary of markers indicating the type of markers
@param firstMarker id of first marker in dictionary to use on board.
@return the output GridBoard object

This functions creates a GridBoard object given the number of markers in each direction and
the marker size and marker separation.
```

<a id="sym-702078"></a>

## cv::aruco::GridBoard::getGridSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 352 · function

```
CV_WRAP Size cv::aruco::GridBoard::getGridSize() const
```

Возвращает результат Size с аргументами _markersX, _markersY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает Size(_markersX, _markersY)
```

<a id="sym-702079"></a>

## cv::aruco::GridBoard::getMarkerLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 357 · function

```
CV_WRAP float cv::aruco::GridBoard::getMarkerLength() const
```

AST · строки 357–357

```
357 Возвращает _markerLength
```

<a id="sym-702080"></a>

## cv::aruco::GridBoard::getMarkerSeparation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 362 · function

```
CV_WRAP float cv::aruco::GridBoard::getMarkerSeparation() const
```

AST · строки 362–362

```
362 Возвращает _markerSeparation
```

<a id="sym-702081"></a>

## cv::aruco::estimatePoseBoard

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 406 · prototype

```
CV_EXPORTS_W int cv::aruco::estimatePoseBoard(InputArrayOfArrays corners,InputArray ids,const Ptr<Board> & board,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,bool useExtrinsicGuess=false)
```

Комментарий исходника

```
@brief Pose estimation for a board of markers

@param corners vector of already detected markers corners. For each marker, its four corners
are provided, (e.g std::vector<std::vector<cv::Point2f> > ). For N detected markers, the
dimensions of this array should be Nx4. The order of the corners should be clockwise.
@param ids list of identifiers for each marker in corners
@param board layout of markers in the board. The layout is composed by the marker identifiers
and the positions of each marker corner in the board reference system.
@param cameraMatrix input 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeffs vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param rvec Output vector (e.g. cv::Mat) corresponding to the rotation vector of the board
(see cv::Rodrigues). Used as initial guess if not empty.
@param tvec Output vector (e.g. cv::Mat) corresponding to the translation vector of the board.
@param useExtrinsicGuess defines whether initial guess for \b rvec and \b tvec will be used or not.
Used as initial guess if not empty.

This function receives the detected markers and returns the pose of a marker board composed
by those markers.
A Board of marker has a single world coordinate system which is defined by the board layout.
The returned transformation is the one that transforms points from the board coordinate system
to the camera coordinate system.
Input markers that are not included in the board layout are ignored.
The function returns the number of markers from the input employed for the board pose estimation.
Note that returning a 0 means the pose has not been estimated.
```

<a id="sym-702082"></a>

## cv::aruco::refineDetectedMarkers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 444 · prototype

```
CV_EXPORTS_W void cv::aruco::refineDetectedMarkers(InputArray image,const Ptr<Board> & board,InputOutputArrayOfArrays detectedCorners,InputOutputArray detectedIds,InputOutputArrayOfArrays rejectedCorners,InputArray cameraMatrix=noArray (),InputArray distCoeffs=noArray (),float minRepDistance=10.f,float errorCorrectionRate=3.f,bool checkAllOrders=true,OutputArray recoveredIdxs=noArray (),const Ptr<DetectorParameters> & parameters=DetectorParameters::create ())
```

Комментарий исходника

```
@brief Refind not detected markers based on the already detected and the board layout

@param image input image
@param board layout of markers in the board.
@param detectedCorners vector of already detected marker corners.
@param detectedIds vector of already detected marker identifiers.
@param rejectedCorners vector of rejected candidates during the marker detection process.
@param cameraMatrix optional input 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeffs optional vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param minRepDistance minimum distance between the corners of the rejected candidate and the
reprojected marker in order to consider it as a correspondence.
@param errorCorrectionRate rate of allowed erroneous bits respect to the error correction
capability of the used dictionary. -1 ignores the error correction step.
@param checkAllOrders Consider the four posible corner orders in the rejectedCorners array.
If it set to false, only the provided corner order is considered (default true).
@param recoveredIdxs Optional array to returns the indexes of the recovered candidates in the
original rejectedCorners array.
@param parameters marker detection parameters

This function tries to find markers that were not detected in the basic detecMarkers function.
First, based on the current detected marker and the board layout, the function interpolates
the position of the missing markers. Then it tries to find correspondence between the reprojected
markers and the rejected candidates based on the minRepDistance and errorCorrectionRate
parameters.
If camera parameters and distortion coefficients are provided, missing markers are reprojected
using projectPoint function. If not, missing marker projections are interpolated using global
homography, and all the marker corners in the board must have the same Z coordinate.
```

<a id="sym-702083"></a>

## cv::aruco::drawDetectedMarkers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 470 · prototype

```
CV_EXPORTS_W void cv::aruco::drawDetectedMarkers(InputOutputArray image,InputArrayOfArrays corners,InputArray ids=noArray (),Scalar borderColor=Scalar (0,255,0))
```

Комментарий исходника

```
@brief Draw detected markers in image

@param image input/output image. It must have 1 or 3 channels. The number of channels is not
altered.
@param corners positions of marker corners on input image.
(e.g std::vector<std::vector<cv::Point2f> > ). For N detected markers, the dimensions of
this array should be Nx4. The order of the corners should be clockwise.
@param ids vector of identifiers for markers in markersCorners .
Optional, if not provided, ids are not painted.
@param borderColor color of marker borders. Rest of colors (text color and first corner color)
are calculated based on this one to improve visualization.

Given an array of detected marker corners and its corresponding ids, this functions draws
the markers in the image. The marker borders are painted and the markers identifiers if provided.
Useful for debugging purposes.
```

<a id="sym-702084"></a>

## cv::aruco::drawAxis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 494 · prototype

```
CV_EXPORTS_W void cv::aruco::drawAxis(InputOutputArray image,InputArray cameraMatrix,InputArray distCoeffs,InputArray rvec,InputArray tvec,float length)
```

Комментарий исходника

```
@brief Draw coordinate system axis from pose estimation

@param image input/output image. It must have 1 or 3 channels. The number of channels is not
altered.
@param cameraMatrix input 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeffs vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param rvec rotation vector of the coordinate system that will be drawn. (@sa Rodrigues).
@param tvec translation vector of the coordinate system that will be drawn.
@param length length of the painted axis in the same unit than tvec (usually in meters)

Given the pose estimation of a marker or board, this function draws the axis of the world
coordinate system, i.e. the system centered on the marker/board. Useful for debugging purposes.

@deprecated use cv::drawFrameAxes
```

<a id="sym-702085"></a>

## cv::aruco::drawMarker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 511 · prototype

```
CV_EXPORTS_W void cv::aruco::drawMarker(const Ptr<Dictionary> & dictionary,int id,int sidePixels,OutputArray img,int borderBits=1)
```

Комментарий исходника

```
@brief Draw a canonical marker image

@param dictionary dictionary of markers indicating the type of markers
@param id identifier of the marker that will be returned. It has to be a valid id
in the specified dictionary.
@param sidePixels size of the image in pixels
@param img output image with the marker
@param borderBits width of the marker border.

This function returns a marker image in its canonical form (i.e. ready to be printed)
```

<a id="sym-702086"></a>

## cv::aruco::drawPlanarBoard

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 531 · prototype

```
CV_EXPORTS_W void cv::aruco::drawPlanarBoard(const Ptr<Board> & board,Size outSize,OutputArray img,int marginSize=0,int borderBits=1)
```

Комментарий исходника

```
@brief Draw a planar board
@sa _drawPlanarBoardImpl

@param board layout of the board that will be drawn. The board should be planar,
z coordinate is ignored
@param outSize size of the output image in pixels.
@param img output image with the board. The size of this image will be outSize
and the board will be on the center, keeping the board proportions.
@param marginSize minimum margins (in pixels) of the board in the output image
@param borderBits width of the marker borders.

This function return the image of a planar board, ready to be printed. It assumes
the Board layout specified is planar by ignoring the z coordinates of the object points.
```

<a id="sym-702087"></a>

## cv::aruco::_drawPlanarBoardImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 539 · prototype

```
void cv::aruco::_drawPlanarBoardImpl(Board * board,Size outSize,OutputArray img,int marginSize=0,int borderBits=1)
```

Комментарий исходника

```
@brief Implementation of drawPlanarBoard that accepts a raw Board pointer.
```

<a id="sym-702088"></a>

## cv::aruco::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 580 · prototype

```
cv::aruco::CV_EXPORTS_AS(calibrateCameraArucoExtended)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Calibrate a camera using aruco markers

@param corners vector of detected marker corners in all frames.
The corners should have the same format returned by detectMarkers (see #detectMarkers).
@param ids list of identifiers for each marker in corners
@param counter number of markers in each frame so that corners and ids can be split
@param board Marker Board layout
@param imageSize Size of the image used only to initialize the intrinsic camera matrix.
@param cameraMatrix Output 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$ . If CV\_CALIB\_USE\_INTRINSIC\_GUESS
and/or CV_CALIB_FIX_ASPECT_RATIO are specified, some or all of fx, fy, cx, cy must be
initialized before calling the function.
@param distCoeffs Output vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param rvecs Output vector of rotation vectors (see Rodrigues ) estimated for each board view
(e.g. std::vector<cv::Mat>>). That is, each k-th rotation vector together with the corresponding
k-th translation vector (see the next output parameter description) brings the board pattern
from the model coordinate space (in which object points are specified) to the world coordinate
space, that is, a real position of the board pattern in the k-th pattern view (k=0.. *M* -1).
@param tvecs Output vector of translation vectors estimated for each pattern view.
@param stdDeviationsIntrinsics Output vector of standard deviations estimated for intrinsic parameters.
Order of deviations values:
\f$(f_x, f_y, c_x, c_y, k_1, k_2, p_1, p_2, k_3, k_4, k_5, k_6 , s_1, s_2, s_3,
s_4, \tau_x, \tau_y)\f$ If one of parameters is not estimated, it's deviation is equals to zero.
@param stdDeviationsExtrinsics Output vector of standard deviations estimated for extrinsic parameters.
Order of deviations values: \f$(R_1, T_1, \dotsc , R_M, T_M)\f$ where M is number of pattern views,
\f$R_i, T_i\f$ are concatenated 1x3 vectors.
@param perViewErrors Output vector of average re-projection errors estimated for each pattern view.
@param flags flags Different flags  for the calibration process (see #calibrateCamera for details).
@param criteria Termination criteria for the iterative optimization algorithm.

This function calibrates a camera using an Aruco Board. The function receives a list of
detected markers from several views of the Board. The process is similar to the chessboard
calibration in calibrateCamera(). The function returns the final re-projection error.
```

<a id="sym-702089"></a>

## cv::aruco::calibrateCameraAruco

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 591 · prototype

```
CV_EXPORTS_W double cv::aruco::calibrateCameraAruco(InputArrayOfArrays corners,InputArray ids,InputArray counter,const Ptr<Board> & board,Size imageSize,InputOutputArray cameraMatrix,InputOutputArray distCoeffs,OutputArrayOfArrays rvecs=noArray (),OutputArrayOfArrays tvecs=noArray (),int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,DBL_EPSILON))
```

Комментарий исходника

```
@brief It's the same function as #calibrateCameraAruco but without calibration error estimation.
```

<a id="sym-702090"></a>

## cv::aruco::getBoardObjectAndImagePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco.hpp, строка 608 · prototype

```
CV_EXPORTS_W void cv::aruco::getBoardObjectAndImagePoints(const Ptr<Board> & board,InputArrayOfArrays detectedCorners,InputArray detectedIds,OutputArray objPoints,OutputArray imgPoints)
```

Комментарий исходника

```
@brief Given a board configuration and a set of detected markers, returns the corresponding
image points and object points to call solvePnP

@param board Marker board layout.
@param detectedCorners List of detected marker corners of the board.
@param detectedIds List of identifiers for each marker.
@param objPoints Vector of vectors of board marker points in the board coordinate space.
@param imgPoints Vector of vectors of the projections of board marker corner points.
```

<a id="sym-702091"></a>

## cv::aruco::CharucoBoard::draw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 83 · prototype

```
CV_WRAP void cv::aruco::CharucoBoard::draw(Size outSize,OutputArray img,int marginSize=0,int borderBits=1)
```

Комментарий исходника

```
@brief Draw a ChArUco board

@param outSize size of the output image in pixels.
@param img output image with the board. The size of this image will be outSize
and the board will be on the center, keeping the board proportions.
@param marginSize minimum margins (in pixels) of the board in the output image
@param borderBits width of the marker borders.

This function return the image of the ChArUco board, ready to be printed.
```

<a id="sym-702092"></a>

## cv::aruco::CharucoBoard::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 100 · prototype

```
CV_WRAP Ptr<CharucoBoard> cv::aruco::CharucoBoard::create(int squaresX,int squaresY,float squareLength,float markerLength,const Ptr<Dictionary> & dictionary)
```

Комментарий исходника

```
@brief Create a CharucoBoard object

@param squaresX number of chessboard squares in X direction
@param squaresY number of chessboard squares in Y direction
@param squareLength chessboard square side length (normally in meters)
@param markerLength marker side length (same unit than squareLength)
@param dictionary dictionary of markers indicating the type of markers.
The first markers in the dictionary are used to fill the white chessboard squares.
@return the output CharucoBoard object

This functions creates a CharucoBoard object given the number of squares in each direction
and the size of the markers and chessboard squares.
```

<a id="sym-702093"></a>

## cv::aruco::CharucoBoard::getChessboardSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 106 · function

```
CV_WRAP Size cv::aruco::CharucoBoard::getChessboardSize() const
```

Возвращает результат Size с аргументами _squaresX, _squaresY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает Size(_squaresX, _squaresY)
```

<a id="sym-702094"></a>

## cv::aruco::CharucoBoard::getSquareLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 111 · function

```
CV_WRAP float cv::aruco::CharucoBoard::getSquareLength() const
```

AST · строки 111–111

```
111 Возвращает _squareLength
```

<a id="sym-702095"></a>

## cv::aruco::CharucoBoard::getMarkerLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 116 · function

```
CV_WRAP float cv::aruco::CharucoBoard::getMarkerLength() const
```

AST · строки 116–116

```
116 Возвращает _markerLength
```

<a id="sym-702096"></a>

## cv::aruco::CharucoBoard::_getNearestMarkerCorners

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 119 · prototype

```
void cv::aruco::CharucoBoard::_getNearestMarkerCorners()
```

Реализация для этой записи пока не установлена.

<a id="sym-702097"></a>

## cv::aruco::interpolateCornersCharuco

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 158 · prototype

```
CV_EXPORTS_W int cv::aruco::interpolateCornersCharuco(InputArrayOfArrays markerCorners,InputArray markerIds,InputArray image,const Ptr<CharucoBoard> & board,OutputArray charucoCorners,OutputArray charucoIds,InputArray cameraMatrix=noArray (),InputArray distCoeffs=noArray (),int minMarkers=2)
```

Комментарий исходника

```
@brief Interpolate position of ChArUco board corners
@param markerCorners vector of already detected markers corners. For each marker, its four
corners are provided, (e.g std::vector<std::vector<cv::Point2f> > ). For N detected markers, the
dimensions of this array should be Nx4. The order of the corners should be clockwise.
@param markerIds list of identifiers for each marker in corners
@param image input image necesary for corner refinement. Note that markers are not detected and
should be sent in corners and ids parameters.
@param board layout of ChArUco board.
@param charucoCorners interpolated chessboard corners
@param charucoIds interpolated chessboard corners identifiers
@param cameraMatrix optional 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeffs optional vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param minMarkers number of adjacent markers that must be detected to return a charuco corner

This function receives the detected markers and returns the 2D position of the chessboard corners
from a ChArUco board using the detected Aruco markers. If camera parameters are provided,
the process is based in an approximated pose estimation, else it is based on local homography.
Only visible corners are returned. For each corner, its corresponding identifier is
also returned in charucoIds.
The function returns the number of interpolated corners.
```

<a id="sym-702098"></a>

## cv::aruco::estimatePoseCharucoBoard

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 185 · prototype

```
CV_EXPORTS_W bool cv::aruco::estimatePoseCharucoBoard(InputArray charucoCorners,InputArray charucoIds,const Ptr<CharucoBoard> & board,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,bool useExtrinsicGuess=false)
```

Комментарий исходника

```
@brief Pose estimation for a ChArUco board given some of their corners
@param charucoCorners vector of detected charuco corners
@param charucoIds list of identifiers for each corner in charucoCorners
@param board layout of ChArUco board.
@param cameraMatrix input 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$
@param distCoeffs vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param rvec Output vector (e.g. cv::Mat) corresponding to the rotation vector of the board
(see cv::Rodrigues).
@param tvec Output vector (e.g. cv::Mat) corresponding to the translation vector of the board.
@param useExtrinsicGuess defines whether initial guess for \b rvec and \b tvec will be used or not.

This function estimates a Charuco board pose from some detected corners.
The function checks if the input corners are enough and valid to perform pose estimation.
If pose estimation is valid, returns true, else returns false.
```

<a id="sym-702099"></a>

## cv::aruco::drawDetectedCornersCharuco

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 204 · prototype

```
CV_EXPORTS_W void cv::aruco::drawDetectedCornersCharuco(InputOutputArray image,InputArray charucoCorners,InputArray charucoIds=noArray (),Scalar cornerColor=Scalar (255,0,0))
```

Комментарий исходника

```
@brief Draws a set of Charuco corners
@param image input/output image. It must have 1 or 3 channels. The number of channels is not
altered.
@param charucoCorners vector of detected charuco corners
@param charucoIds list of identifiers for each corner in charucoCorners
@param cornerColor color of the square surrounding each corner

This function draws a set of detected Charuco corners. If identifiers vector is provided, it also
draws the id of each corner.
```

<a id="sym-702100"></a>

## cv::aruco::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 244 · prototype

```
cv::aruco::CV_EXPORTS_AS(calibrateCameraCharucoExtended)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Calibrate a camera using Charuco corners

@param charucoCorners vector of detected charuco corners per frame
@param charucoIds list of identifiers for each corner in charucoCorners per frame
@param board Marker Board layout
@param imageSize input image size
@param cameraMatrix Output 3x3 floating-point camera matrix
\f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$ . If CV\_CALIB\_USE\_INTRINSIC\_GUESS
and/or CV_CALIB_FIX_ASPECT_RATIO are specified, some or all of fx, fy, cx, cy must be
initialized before calling the function.
@param distCoeffs Output vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6],[s_1, s_2, s_3, s_4]])\f$ of 4, 5, 8 or 12 elements
@param rvecs Output vector of rotation vectors (see Rodrigues ) estimated for each board view
(e.g. std::vector<cv::Mat>>). That is, each k-th rotation vector together with the corresponding
k-th translation vector (see the next output parameter description) brings the board pattern
from the model coordinate space (in which object points are specified) to the world coordinate
space, that is, a real position of the board pattern in the k-th pattern view (k=0.. *M* -1).
@param tvecs Output vector of translation vectors estimated for each pattern view.
@param stdDeviationsIntrinsics Output vector of standard deviations estimated for intrinsic parameters.
Order of deviations values:
\f$(f_x, f_y, c_x, c_y, k_1, k_2, p_1, p_2, k_3, k_4, k_5, k_6 , s_1, s_2, s_3,
s_4, \tau_x, \tau_y)\f$ If one of parameters is not estimated, it's deviation is equals to zero.
@param stdDeviationsExtrinsics Output vector of standard deviations estimated for extrinsic parameters.
Order of deviations values: \f$(R_1, T_1, \dotsc , R_M, T_M)\f$ where M is number of pattern views,
\f$R_i, T_i\f$ are concatenated 1x3 vectors.
@param perViewErrors Output vector of average re-projection errors estimated for each pattern view.
@param flags flags Different flags  for the calibration process (see #calibrateCamera for details).
@param criteria Termination criteria for the iterative optimization algorithm.

This function calibrates a camera using a set of corners of a  Charuco Board. The function
receives a list of detected corners and its identifiers from several views of the Board.
The function returns the final re-projection error.
```

<a id="sym-702101"></a>

## cv::aruco::calibrateCameraCharuco

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 254 · prototype

```
CV_EXPORTS_W double cv::aruco::calibrateCameraCharuco(InputArrayOfArrays charucoCorners,InputArrayOfArrays charucoIds,const Ptr<CharucoBoard> & board,Size imageSize,InputOutputArray cameraMatrix,InputOutputArray distCoeffs,OutputArrayOfArrays rvecs=noArray (),OutputArrayOfArrays tvecs=noArray (),int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,DBL_EPSILON))
```

Комментарий исходника

```
@brief It's the same function as #calibrateCameraCharuco but without calibration error estimation.
```

<a id="sym-702102"></a>

## cv::aruco::detectCharucoDiamond

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 284 · prototype

```
CV_EXPORTS_W void cv::aruco::detectCharucoDiamond(InputArray image,InputArrayOfArrays markerCorners,InputArray markerIds,float squareMarkerLengthRate,OutputArrayOfArrays diamondCorners,OutputArray diamondIds,InputArray cameraMatrix=noArray (),InputArray distCoeffs=noArray ())
```

Комментарий исходника

```
@brief Detect ChArUco Diamond markers

@param image input image necessary for corner subpixel.
@param markerCorners list of detected marker corners from detectMarkers function.
@param markerIds list of marker ids in markerCorners.
@param squareMarkerLengthRate rate between square and marker length:
squareMarkerLengthRate = squareLength/markerLength. The real units are not necessary.
@param diamondCorners output list of detected diamond corners (4 corners per diamond). The order
is the same than in marker corners: top left, top right, bottom right and bottom left. Similar
format than the corners returned by detectMarkers (e.g std::vector<std::vector<cv::Point2f> > ).
@param diamondIds ids of the diamonds in diamondCorners. The id of each diamond is in fact of
type Vec4i, so each diamond has 4 ids, which are the ids of the aruco markers composing the
diamond.
@param cameraMatrix Optional camera calibration matrix.
@param distCoeffs Optional camera distortion coefficients.

This function detects Diamond markers from the previous detected ArUco markers. The diamonds
are returned in the diamondCorners and diamondIds parameters. If camera calibration parameters
are provided, the diamond search is based on reprojection. If not, diamond search is based on
homography. Homography is faster than reprojection but can slightly reduce the detection rate.
```

<a id="sym-702103"></a>

## cv::aruco::drawDetectedDiamonds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 310 · prototype

```
CV_EXPORTS_W void cv::aruco::drawDetectedDiamonds(InputOutputArray image,InputArrayOfArrays diamondCorners,InputArray diamondIds=noArray (),Scalar borderColor=Scalar (0,0,255))
```

Комментарий исходника

```
@brief Draw a set of detected ChArUco Diamond markers

@param image input/output image. It must have 1 or 3 channels. The number of channels is not
altered.
@param diamondCorners positions of diamond corners in the same format returned by
detectCharucoDiamond(). (e.g std::vector<std::vector<cv::Point2f> > ). For N detected markers,
the dimensions of this array should be Nx4. The order of the corners should be clockwise.
@param diamondIds vector of identifiers for diamonds in diamondCorners, in the same format
returned by detectCharucoDiamond() (e.g. std::vector<Vec4i>).
Optional, if not provided, ids are not painted.
@param borderColor color of marker borders. Rest of colors (text color and first corner color)
are calculated based on this one.

Given an array of detected diamonds, this functions draws them in the image. The marker borders
are painted and the markers identifiers if provided.
Useful for debugging purposes.
```

<a id="sym-702104"></a>

## cv::aruco::drawCharucoDiamond

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 331 · prototype

```
CV_EXPORTS_W void cv::aruco::drawCharucoDiamond(const Ptr<Dictionary> & dictionary,Vec4i ids,int squareLength,int markerLength,OutputArray img,int marginSize=0,int borderBits=1)
```

Комментарий исходника

```
@brief Draw a ChArUco Diamond marker

@param dictionary dictionary of markers indicating the type of markers.
@param ids list of 4 ids for each ArUco marker in the ChArUco marker.
@param squareLength size of the chessboard squares in pixels.
@param markerLength size of the markers in pixels.
@param img output image with the marker. The size of this image will be
3*squareLength + 2*marginSize,.
@param marginSize minimum margins (in pixels) of the marker in the output image
@param borderBits width of the marker borders.

This function return the image of a ChArUco marker, ready to be printed.
```

<a id="sym-702105"></a>

## cv::aruco::testCharucoCornersCollinear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/charuco.hpp, строка 346 · prototype

```
CV_EXPORTS_W bool cv::aruco::testCharucoCornersCollinear(const Ptr<CharucoBoard> & _board,InputArray _charucoIds)
```

Комментарий исходника

```
@brief test whether the ChArUco markers are collinear

@param _board layout of ChArUco board.
@param _charucoIds list of identifiers for each corner in charucoCorners per frame.
@return bool value, 1 (true) if detected corners form a line, 0 (false) if they do not.
solvePnP, calibration functions will fail if the corners are collinear (true).

The number of ids in charucoIDs should be <= the number of chessboard corners in the board.  This functions checks whether the charuco corners are on a straight line (returns true, if so), or not (false).  Axis parallel, as well as diagonal and other straight lines detected.  Degenerate cases: for number of charucoIDs <= 2, the function returns true.
```

<a id="sym-702106"></a>

## cv::aruco::Dictionary::Dictionary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 71 · prototype

```
cv::aruco::Dictionary::Dictionary(const Mat & _bytesList=Mat (),int _markerSize=0,int _maxcorr=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-702107"></a>

## cv::aruco::Dictionary::Dictionary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 81 · prototype

```
cv::aruco::Dictionary::Dictionary(const Ptr<Dictionary> & _dictionary)
```

Реализация для этой записи пока не установлена.

<a id="sym-702108"></a>

## cv::aruco::Dictionary::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 87 · prototype

```
cv::aruco::Dictionary::CV_WRAP_AS(create)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@see generateCustomDictionary
```

<a id="sym-702109"></a>

## cv::aruco::Dictionary::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 93 · prototype

```
cv::aruco::Dictionary::CV_WRAP_AS(create_from)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@see generateCustomDictionary
```

<a id="sym-702110"></a>

## cv::aruco::Dictionary::readDictionary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 104 · prototype

```
CV_WRAP bool cv::aruco::Dictionary::readDictionary(const cv::FileNode & fn,cv::Ptr<cv::aruco::Dictionary> & dictionary)
```

Комментарий исходника

```
@brief Read a new dictionary from FileNode. Format:
nmarkers: 35
markersize: 6
marker_0: "101011111011111001001001101100000000"
...
marker_34: "011111010000111011111110110101100101"
```

<a id="sym-702111"></a>

## cv::aruco::Dictionary::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 109 · prototype

```
CV_WRAP Ptr<Dictionary> cv::aruco::Dictionary::get(int dict)
```

Комментарий исходника

```
@see getPredefinedDictionary
```

<a id="sym-702112"></a>

## cv::aruco::Dictionary::identify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 115 · prototype

```
bool cv::aruco::Dictionary::identify(const Mat & onlyBits,int & idx,int & rotation,double maxCorrectionRate) const
```

Комментарий исходника

```
@brief Given a matrix of bits. Returns whether if marker is identified or not.
It returns by reference the correct id (if any) and the correct rotation
```

<a id="sym-702113"></a>

## cv::aruco::Dictionary::getDistanceToId

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 121 · prototype

```
int cv::aruco::Dictionary::getDistanceToId(InputArray bits,int id,bool allRotations=true) const
```

Комментарий исходника

```
@brief Returns the distance of the input bits to the specific id. If allRotations is true,
the four posible bits rotation are considered
```

<a id="sym-702114"></a>

## cv::aruco::Dictionary::drawMarker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 127 · prototype

```
CV_WRAP void cv::aruco::Dictionary::drawMarker(int id,int sidePixels,OutputArray _img,int borderBits=1) const
```

Комментарий исходника

```
@brief Draw a canonical marker image
```

<a id="sym-702115"></a>

## cv::aruco::Dictionary::getByteListFromBits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 133 · prototype

```
CV_WRAP Mat cv::aruco::Dictionary::getByteListFromBits(const Mat & bits)
```

Комментарий исходника

```
@brief Transform matrix of bits to list of bytes in the 4 rotations
```

<a id="sym-702116"></a>

## cv::aruco::Dictionary::getBitsFromByteList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 139 · prototype

```
CV_WRAP Mat cv::aruco::Dictionary::getBitsFromByteList(const Mat & byteList,int markerSize)
```

Комментарий исходника

```
@brief Transform list of bytes to matrix of bits
```

<a id="sym-702117"></a>

## cv::aruco::getPredefinedDictionary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 179 · prototype

```
CV_EXPORTS Ptr<Dictionary> cv::aruco::getPredefinedDictionary(PREDEFINED_DICTIONARY_NAME name)
```

Комментарий исходника

```
@brief Returns one of the predefined dictionaries defined in PREDEFINED_DICTIONARY_NAME
```

<a id="sym-702118"></a>

## cv::aruco::getPredefinedDictionary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 185 · prototype

```
CV_EXPORTS_W Ptr<Dictionary> cv::aruco::getPredefinedDictionary(int dict)
```

Комментарий исходника

```
@brief Returns one of the predefined dictionaries referenced by DICT_*.
```

<a id="sym-702119"></a>

## cv::aruco::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 191 · prototype

```
cv::aruco::CV_EXPORTS_AS(custom_dictionary)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@see generateCustomDictionary
```

<a id="sym-702120"></a>

## cv::aruco::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/aruco/dictionary.hpp, строка 210 · prototype

```
cv::aruco::CV_EXPORTS_AS(custom_dictionary_from)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Generates a new customizable marker dictionary

@param nMarkers number of markers in the dictionary
@param markerSize number of bits per dimension of each markers
@param baseDictionary Include the markers in this dictionary at the beginning (optional)
@param randomSeed a user supplied seed for theRNG()

This function creates a new dictionary composed by nMarkers markers and each markers composed
by markerSize x markerSize bits. If baseDictionary is provided, its markers are directly
included and the rest are generated based on them. If the size of baseDictionary is higher
than nMarkers, only the first nMarkers in baseDictionary are taken and no new marker is added.
```

<a id="sym-702121"></a>

## cv::barcode::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/barcode.hpp, строка 26 · function

```
std::ostream & cv::barcode::operator <<(std::ostream & out,const BarcodeType & barcode_type)
```

Границы Ctags · строки 26–49

```
28 Выбор ветви — switch (barcode_type)
30   Ветка BarcodeType::EAN_8
31     Операция — out << "EAN_8"
32     Выходит из ближайшего цикла или switch — break;
33   Ветка BarcodeType::EAN_13
34     Операция — out << "EAN_13"
35     Выходит из ближайшего цикла или switch — break;
36   Ветка BarcodeType::UPC_E
37     Операция — out << "UPC_E"
38     Выходит из ближайшего цикла или switch — break;
39   Ветка BarcodeType::UPC_A
40     Операция — out << "UPC_A"
41     Выходит из ближайшего цикла или switch — break;
42   Ветка BarcodeType::UPC_EAN_EXTENSION
43     Операция — out << "UPC_EAN_EXTENSION"
44     Выходит из ближайшего цикла или switch — break;
45   Ветка default
46     Операция — out << "NONE"
48 Возвращает out
```

<a id="sym-702122"></a>

## cv::barcode::BarcodeDetector::BarcodeDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/barcode.hpp, строка 59 · prototype

```
CV_WRAP cv::barcode::BarcodeDetector::BarcodeDetector(const std::string & prototxt_path="",const std::string & model_path="")
```

Комментарий исходника

```
@brief Initialize the BarcodeDetector.
@param prototxt_path prototxt file path for the super resolution model
@param model_path model file path for the super resolution model
```

<a id="sym-702123"></a>

## cv::barcode::BarcodeDetector::~BarcodeDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/barcode.hpp, строка 61 · prototype

```
cv::barcode::BarcodeDetector::~BarcodeDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-702124"></a>

## cv::barcode::BarcodeDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/barcode.hpp, строка 70 · prototype

```
CV_WRAP bool cv::barcode::BarcodeDetector::detect(InputArray img,OutputArray points) const
```

Комментарий исходника

```
@brief Detects Barcode in image and returns the rectangle(s) containing the code.

@param img grayscale or color (BGR) image containing (or not) Barcode.
@param points Output vector of vector of vertices of the minimum-area rotated rectangle containing the codes.
For N detected barcodes, the dimensions of this array should be [N][4].
Order of four points in vector< Point2f> is bottomLeft, topLeft, topRight, bottomRight.
```

<a id="sym-702125"></a>

## cv::barcode::BarcodeDetector::decode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/barcode.hpp, строка 81 · prototype

```
CV_WRAP bool cv::barcode::BarcodeDetector::decode(InputArray img,InputArray points,CV_OUT std::vector<std::string> & decoded_info,CV_OUT std::vector<BarcodeType> & decoded_type) const
```

Комментарий исходника

```
@brief Decodes barcode in image once it's found by the detect() method.

@param img grayscale or color (BGR) image containing bar code.
@param points vector of rotated rectangle vertices found by detect() method (or some other algorithm).
For N detected barcodes, the dimensions of this array should be [N][4].
Order of four points in vector<Point2f> is bottomLeft, topLeft, topRight, bottomRight.
@param decoded_info UTF8-encoded output vector of string or empty vector of string if the codes cannot be decoded.
@param decoded_type vector of BarcodeType, specifies the type of these barcodes
```

<a id="sym-702126"></a>

## cv::barcode::BarcodeDetector::detectAndDecode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/barcode.hpp, строка 91 · prototype

```
CV_WRAP bool cv::barcode::BarcodeDetector::detectAndDecode(InputArray img,CV_OUT std::vector<std::string> & decoded_info,CV_OUT std::vector<BarcodeType> & decoded_type,OutputArray points=noArray ()) const
```

Комментарий исходника

```
@brief Both detects and decodes barcode

@param img grayscale or color (BGR) image containing barcode.
@param decoded_info UTF8-encoded output vector of string(s) or empty vector of string if the codes cannot be decoded.
@param decoded_type vector of BarcodeType, specifies the type of these barcodes
@param points optional output vector of vertices of the found  barcode rectangle. Will be empty if not found.
```

<a id="sym-702127"></a>

## cv::bgsegm::BackgroundSubtractorMOG::getHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 65 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorMOG::getHistory() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702128"></a>

## cv::bgsegm::BackgroundSubtractorMOG::setHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 66 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorMOG::setHistory(int nframes)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702129"></a>

## cv::bgsegm::BackgroundSubtractorMOG::getNMixtures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 68 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorMOG::getNMixtures() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702130"></a>

## cv::bgsegm::BackgroundSubtractorMOG::setNMixtures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 69 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorMOG::setNMixtures(int nmix)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702131"></a>

## cv::bgsegm::BackgroundSubtractorMOG::getBackgroundRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 71 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorMOG::getBackgroundRatio() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702132"></a>

## cv::bgsegm::BackgroundSubtractorMOG::setBackgroundRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 72 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorMOG::setBackgroundRatio(double backgroundRatio)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702133"></a>

## cv::bgsegm::BackgroundSubtractorMOG::getNoiseSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 74 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorMOG::getNoiseSigma() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702134"></a>

## cv::bgsegm::BackgroundSubtractorMOG::setNoiseSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 75 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorMOG::setNoiseSigma(double noiseSigma)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702135"></a>

## cv::bgsegm::createBackgroundSubtractorMOG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 87 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorMOG> cv::bgsegm::createBackgroundSubtractorMOG(int history=200,int nmixtures=5,double backgroundRatio=0.7,double noiseSigma=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-702136"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getMaxFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 104 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorGMG::getMaxFeatures() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702137"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setMaxFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 107 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setMaxFeatures(int maxFeatures)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702138"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getDefaultLearningRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 114 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorGMG::getDefaultLearningRate() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702139"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setDefaultLearningRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 117 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setDefaultLearningRate(double lr)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702140"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getNumFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 121 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorGMG::getNumFrames() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702141"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setNumFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 124 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setNumFrames(int nframes)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702142"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getQuantizationLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 130 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorGMG::getQuantizationLevels() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702143"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setQuantizationLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 133 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setQuantizationLevels(int nlevels)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702144"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getBackgroundPrior

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 137 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorGMG::getBackgroundPrior() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702145"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setBackgroundPrior

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 140 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setBackgroundPrior(double bgprior)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702146"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getSmoothingRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 144 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorGMG::getSmoothingRadius() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702147"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setSmoothingRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 147 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setSmoothingRadius(int radius)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702148"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getDecisionThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 153 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorGMG::getDecisionThreshold() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702149"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setDecisionThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 156 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setDecisionThreshold(double thresh)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702150"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getUpdateBackgroundModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 160 · prototype

```
CV_WRAP bool cv::bgsegm::BackgroundSubtractorGMG::getUpdateBackgroundModel() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702151"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setUpdateBackgroundModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 163 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setUpdateBackgroundModel(bool update)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702152"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getMinVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 167 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorGMG::getMinVal() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702153"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setMinVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 170 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setMinVal(double val)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702154"></a>

## cv::bgsegm::BackgroundSubtractorGMG::getMaxVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 174 · prototype

```
CV_WRAP double cv::bgsegm::BackgroundSubtractorGMG::getMaxVal() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702155"></a>

## cv::bgsegm::BackgroundSubtractorGMG::setMaxVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 177 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGMG::setMaxVal(double val)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702156"></a>

## cv::bgsegm::createBackgroundSubtractorGMG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 185 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorGMG> cv::bgsegm::createBackgroundSubtractorGMG(int initializationFrames=120,double decisionThreshold=0.8)
```

Комментарий исходника

```
@brief Creates a GMG Background Subtractor

@param initializationFrames number of frames used to initialize the background models.
@param decisionThreshold Threshold value, above which it is marked foreground, else background.
```

<a id="sym-702157"></a>

## cv::bgsegm::BackgroundSubtractorCNT::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 199 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorCNT::apply(InputArray image,OutputArray fgmask,double learningRate=-1)
```

Комментарий исходника

```
BackgroundSubtractor interface
```

<a id="sym-702158"></a>

## cv::bgsegm::BackgroundSubtractorCNT::getBackgroundImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 200 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorCNT::getBackgroundImage(OutputArray backgroundImage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-702159"></a>

## cv::bgsegm::BackgroundSubtractorCNT::getMinPixelStability

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 204 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorCNT::getMinPixelStability() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702160"></a>

## cv::bgsegm::BackgroundSubtractorCNT::setMinPixelStability

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 207 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorCNT::setMinPixelStability(int value)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702161"></a>

## cv::bgsegm::BackgroundSubtractorCNT::getMaxPixelStability

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 211 · prototype

```
CV_WRAP int cv::bgsegm::BackgroundSubtractorCNT::getMaxPixelStability() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702162"></a>

## cv::bgsegm::BackgroundSubtractorCNT::setMaxPixelStability

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 214 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorCNT::setMaxPixelStability(int value)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702163"></a>

## cv::bgsegm::BackgroundSubtractorCNT::getUseHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 218 · prototype

```
CV_WRAP bool cv::bgsegm::BackgroundSubtractorCNT::getUseHistory() const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702164"></a>

## cv::bgsegm::BackgroundSubtractorCNT::setUseHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 221 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorCNT::setUseHistory(bool value)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702165"></a>

## cv::bgsegm::BackgroundSubtractorCNT::getIsParallel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 225 · prototype

```
CV_WRAP bool cv::bgsegm::BackgroundSubtractorCNT::getIsParallel() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702166"></a>

## cv::bgsegm::BackgroundSubtractorCNT::setIsParallel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 228 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorCNT::setIsParallel(bool value)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702167"></a>

## cv::bgsegm::createBackgroundSubtractorCNT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 240 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorCNT> cv::bgsegm::createBackgroundSubtractorCNT(int minPixelStability=15,bool useHistory=true,int maxPixelStability=15* 60,bool isParallel=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-702168"></a>

## cv::bgsegm::BackgroundSubtractorGSOC::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 258 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGSOC::apply(InputArray image,OutputArray fgmask,double learningRate=-1)
```

Комментарий исходника

```
BackgroundSubtractor interface
```

<a id="sym-702169"></a>

## cv::bgsegm::BackgroundSubtractorGSOC::getBackgroundImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 260 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorGSOC::getBackgroundImage(OutputArray backgroundImage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-702170"></a>

## cv::bgsegm::BackgroundSubtractorLSBP::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 269 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorLSBP::apply(InputArray image,OutputArray fgmask,double learningRate=-1)
```

Комментарий исходника

```
BackgroundSubtractor interface
```

<a id="sym-702171"></a>

## cv::bgsegm::BackgroundSubtractorLSBP::getBackgroundImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 271 · prototype

```
CV_WRAP void cv::bgsegm::BackgroundSubtractorLSBP::getBackgroundImage(OutputArray backgroundImage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-702172"></a>

## cv::bgsegm::BackgroundSubtractorLSBPDesc::calcLocalSVDValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 279 · prototype

```
void cv::bgsegm::BackgroundSubtractorLSBPDesc::calcLocalSVDValues(OutputArray localSVDValues,const Mat & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-702173"></a>

## cv::bgsegm::BackgroundSubtractorLSBPDesc::computeFromLocalSVDValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 281 · prototype

```
void cv::bgsegm::BackgroundSubtractorLSBPDesc::computeFromLocalSVDValues(OutputArray desc,const Mat & localSVDValues,const Point2i * LSBPSamplePoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-702174"></a>

## cv::bgsegm::BackgroundSubtractorLSBPDesc::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 283 · prototype

```
void cv::bgsegm::BackgroundSubtractorLSBPDesc::compute(OutputArray desc,const Mat & frame,const Point2i * LSBPSamplePoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-702175"></a>

## cv::bgsegm::createBackgroundSubtractorGSOC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 302 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorGSOC> cv::bgsegm::createBackgroundSubtractorGSOC(int mc=LSBP_CAMERA_MOTION_COMPENSATION_NONE,int nSamples=20,float replaceRate=0.003f,float propagationRate=0.01f,int hitsThreshold=32,float alpha=0.01f,float beta=0.0022f,float blinkingSupressionDecay=0.1f,float blinkingSupressionMultiplier=0.1f,float noiseRemovalThresholdFacBG=0.0004f,float noiseRemovalThresholdFacFG=0.0008f)
```

Комментарий исходника

```
@brief Creates an instance of BackgroundSubtractorGSOC algorithm.

Implementation of the different yet better algorithm which is called GSOC, as it was implemented during GSOC and was not originated from any paper.

@param mc Whether to use camera motion compensation.
@param nSamples Number of samples to maintain at each point of the frame.
@param replaceRate Probability of replacing the old sample - how fast the model will update itself.
@param propagationRate Probability of propagating to neighbors.
@param hitsThreshold How many positives the sample must get before it will be considered as a possible replacement.
@param alpha Scale coefficient for threshold.
@param beta Bias coefficient for threshold.
@param blinkingSupressionDecay Blinking supression decay factor.
@param blinkingSupressionMultiplier Blinking supression multiplier.
@param noiseRemovalThresholdFacBG Strength of the noise removal for background points.
@param noiseRemovalThresholdFacFG Strength of the noise removal for foreground points.
```

<a id="sym-702176"></a>

## cv::bgsegm::createBackgroundSubtractorLSBP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 322 · prototype

```
CV_EXPORTS_W Ptr<BackgroundSubtractorLSBP> cv::bgsegm::createBackgroundSubtractorLSBP(int mc=LSBP_CAMERA_MOTION_COMPENSATION_NONE,int nSamples=20,int LSBPRadius=16,float Tlower=2.0f,float Tupper=32.0f,float Tinc=1.0f,float Tdec=0.05f,float Rscale=10.0f,float Rincdec=0.005f,float noiseRemovalThresholdFacBG=0.0004f,float noiseRemovalThresholdFacFG=0.0008f,int LSBPthreshold=8,int minCount=2)
```

Комментарий исходника

```
@brief Creates an instance of BackgroundSubtractorLSBP algorithm.

Background Subtraction using Local SVD Binary Pattern. More details about the algorithm can be found at @cite LGuo2016

@param mc Whether to use camera motion compensation.
@param nSamples Number of samples to maintain at each point of the frame.
@param LSBPRadius LSBP descriptor radius.
@param Tlower Lower bound for T-values. See @cite LGuo2016 for details.
@param Tupper Upper bound for T-values. See @cite LGuo2016 for details.
@param Tinc Increase step for T-values. See @cite LGuo2016 for details.
@param Tdec Decrease step for T-values. See @cite LGuo2016 for details.
@param Rscale Scale coefficient for threshold values.
@param Rincdec Increase/Decrease step for threshold values.
@param noiseRemovalThresholdFacBG Strength of the noise removal for background points.
@param noiseRemovalThresholdFacFG Strength of the noise removal for foreground points.
@param LSBPthreshold Threshold for LSBP binary string.
@param minCount Minimal number of matches for sample to be considered as foreground.
```

<a id="sym-702177"></a>

## cv::bgsegm::SyntheticSequenceGenerator::SyntheticSequenceGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 353 · prototype

```
CV_WRAP cv::bgsegm::SyntheticSequenceGenerator::SyntheticSequenceGenerator(InputArray background,InputArray object,double amplitude,double wavelength,double wavespeed,double objspeed)
```

Комментарий исходника

```
@brief Creates an instance of SyntheticSequenceGenerator.

@param background Background image for object.
@param object Object image which will move slowly over the background.
@param amplitude Amplitude of wave distortion applied to background.
@param wavelength Length of waves in distortion applied to background.
@param wavespeed How fast waves will move.
@param objspeed How fast object will fly over background.
```

<a id="sym-702178"></a>

## cv::bgsegm::SyntheticSequenceGenerator::getNextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 360 · prototype

```
CV_WRAP void cv::bgsegm::SyntheticSequenceGenerator::getNextFrame(OutputArray frame,OutputArray gtMask)
```

Комментарий исходника

```
@brief Obtain the next frame in the sequence.

@param frame Output frame.
@param gtMask Output ground-truth (reference) segmentation mask object/background.
```

<a id="sym-702179"></a>

## cv::bgsegm::createSyntheticSequenceGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bgsegm.hpp, строка 372 · prototype

```
CV_EXPORTS_W Ptr<SyntheticSequenceGenerator> cv::bgsegm::createSyntheticSequenceGenerator(InputArray background,InputArray object,double amplitude=2.0,double wavelength=20.0,double wavespeed=0.2,double objspeed=6.0)
```

Комментарий исходника

```
@brief Creates an instance of SyntheticSequenceGenerator.

@param background Background image for object.
@param object Object image which will move slowly over the background.
@param amplitude Amplitude of wave distortion applied to background.
@param wavelength Length of waves in distortion applied to background.
@param wavespeed How fast waves will move.
@param objspeed How fast object will fly over background.
```

<a id="sym-702180"></a>

## cv::bioinspired::RetinaParameters::OPLandIplParvoParameters::OPLandIplParvoParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 152 · function

```
cv::bioinspired::RetinaParameters::OPLandIplParvoParameters::OPLandIplParvoParameters()
```

AST · строки 152–160

```
152 Инициализирует — :colorMode(true), normaliseOutput(true), photoreceptorsLocalAdaptationSensitivity(0.75f), photoreceptorsTemporalConstant(0.9f), photoreceptorsSpatialConstant(0.53f), horizontalCellsGain(0.01f), hcellsTemporalConstant(0.5f), hcellsSpatialConstant(7.f), ganglionCellsSensitivity(0.75f)
160 Пустое тело функции.
```

<a id="sym-702181"></a>

## cv::bioinspired::RetinaParameters::IplMagnoParameters::IplMagnoParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 166 · function

```
cv::bioinspired::RetinaParameters::IplMagnoParameters::IplMagnoParameters()
```

AST · строки 166–174

```
166 Инициализирует — : normaliseOutput(true), parasolCells_beta(0.f), parasolCells_tau(0.f), parasolCells_k(7.f), amacrinCellsTemporalCutFrequency(2.0f), V0CompressionParameter(0.95f), localAdaptintegration_tau(0.f), localAdaptintegration_k(7.f)
174 Пустое тело функции.
```

<a id="sym-702182"></a>

## cv::bioinspired::Retina::getInputSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 215 · prototype

```
CV_WRAP Size cv::bioinspired::Retina::getInputSize()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702183"></a>

## cv::bioinspired::Retina::getOutputSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 221 · prototype

```
CV_WRAP Size cv::bioinspired::Retina::getOutputSize()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702184"></a>

## cv::bioinspired::Retina::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 233 · prototype

```
CV_WRAP void cv::bioinspired::Retina::setup(String retinaParameterFile="",const bool applyDefaultSetupOnFailure=true)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702185"></a>

## cv::bioinspired::Retina::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 239 · prototype

```
void cv::bioinspired::Retina::setup(cv::FileStorage & fs,const bool applyDefaultSetupOnFailure=true)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702186"></a>

## cv::bioinspired::Retina::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 244 · prototype

```
void cv::bioinspired::Retina::setup(RetinaParameters newParameters)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702187"></a>

## cv::bioinspired::Retina::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 249 · prototype

```
RetinaParameters cv::bioinspired::Retina::getParameters()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702188"></a>

## cv::bioinspired::Retina::printSetup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 254 · prototype

```
CV_WRAP const String cv::bioinspired::Retina::printSetup()
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702189"></a>

## cv::bioinspired::Retina::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 260 · prototype

```
CV_WRAP void cv::bioinspired::Retina::write(String fs) const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702190"></a>

## cv::bioinspired::Retina::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 263 · prototype

```
void cv::bioinspired::Retina::write(FileStorage & fs) const
```

Комментарий исходника

```
@overload
```

<a id="sym-702191"></a>

## cv::bioinspired::Retina::setupOPLandIPLParvoChannel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 299 · prototype

```
CV_WRAP void cv::bioinspired::Retina::setupOPLandIPLParvoChannel(const bool colorMode=true,const bool normaliseOutput=true,const float photoreceptorsLocalAdaptationSensitivity=0.7f,const float photoreceptorsTemporalConstant=0.5f,const float photoreceptorsSpatialConstant=0.53f,const float horizontalCellsGain=0.f,const float HcellsTemporalConstant=1.f,const float HcellsSpatialConstant=7.f,const float ganglionCellsSensitivity=0.7f)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702192"></a>

## cv::bioinspired::Retina::setupIPLMagnoChannel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 326 · prototype

```
CV_WRAP void cv::bioinspired::Retina::setupIPLMagnoChannel(const bool normaliseOutput=true,const float parasolCells_beta=0.f,const float parasolCells_tau=0.f,const float parasolCells_k=7.f,const float amacrinCellsTemporalCutFrequency=1.2f,const float V0CompressionParameter=0.95f,const float localAdaptintegration_tau=0.f,const float localAdaptintegration_k=7.f)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702193"></a>

## cv::bioinspired::Retina::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 335 · prototype

```
CV_WRAP void cv::bioinspired::Retina::run(InputArray inputImage)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702194"></a>

## cv::bioinspired::Retina::applyFastToneMapping

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 353 · prototype

```
CV_WRAP void cv::bioinspired::Retina::applyFastToneMapping(InputArray inputImage,OutputArray outputToneMappedImage)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702195"></a>

## cv::bioinspired::Retina::getParvo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 367 · prototype

```
CV_WRAP void cv::bioinspired::Retina::getParvo(OutputArray retinaOutput_parvo)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702196"></a>

## cv::bioinspired::Retina::getParvoRAW

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 372 · prototype

```
CV_WRAP void cv::bioinspired::Retina::getParvoRAW(OutputArray retinaOutput_parvo)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702197"></a>

## cv::bioinspired::Retina::getMagno

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 384 · prototype

```
CV_WRAP void cv::bioinspired::Retina::getMagno(OutputArray retinaOutput_magno)
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702198"></a>

## cv::bioinspired::Retina::getMagnoRAW

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 389 · prototype

```
CV_WRAP void cv::bioinspired::Retina::getMagnoRAW(OutputArray retinaOutput_magno)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702199"></a>

## cv::bioinspired::Retina::getMagnoRAW

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 392 · prototype

```
CV_WRAP const Mat cv::bioinspired::Retina::getMagnoRAW() const
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702200"></a>

## cv::bioinspired::Retina::getParvoRAW

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 394 · prototype

```
CV_WRAP const Mat cv::bioinspired::Retina::getParvoRAW() const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702201"></a>

## cv::bioinspired::Retina::setColorSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 402 · prototype

```
CV_WRAP void cv::bioinspired::Retina::setColorSaturation(const bool saturateColors=true,const float colorSaturationValue=4.0f)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702202"></a>

## cv::bioinspired::Retina::clearBuffers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 409 · prototype

```
CV_WRAP void cv::bioinspired::Retina::clearBuffers()
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702203"></a>

## cv::bioinspired::Retina::activateMovingContoursProcessing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 416 · prototype

```
CV_WRAP void cv::bioinspired::Retina::activateMovingContoursProcessing(const bool activate)
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702204"></a>

## cv::bioinspired::Retina::activateContoursProcessing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 424 · prototype

```
CV_WRAP void cv::bioinspired::Retina::activateContoursProcessing(const bool activate)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702205"></a>

## cv::bioinspired::Retina::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 427 · prototype

```
CV_WRAP Ptr<Retina> cv::bioinspired::Retina::create(Size inputSize)
```

Комментарий исходника

```
@overload
```

<a id="sym-702206"></a>

## cv::bioinspired::Retina::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retina.hpp, строка 444 · prototype

```
CV_WRAP Ptr<Retina> cv::bioinspired::Retina::create(Size inputSize,const bool colorMode,int colorSamplingMethod=RETINA_COLOR_BAYER,const bool useRetinaLogSampling=false,const float reductionFactor=1.0f,const float samplingStrength=10.0f)
```

Комментарий исходника

```
@brief Constructors from standardized interfaces : retreive a smart pointer to a Retina instance

@param inputSize the input frame size
@param colorMode the chosen processing mode : with or without color processing
@param colorSamplingMethod specifies which kind of color sampling will be used :
-   cv::bioinspired::RETINA_COLOR_RANDOM: each pixel position is either R, G or B in a random choice
-   cv::bioinspired::RETINA_COLOR_DIAGONAL: color sampling is RGBRGBRGB..., line 2 BRGBRGBRG..., line 3, GBRGBRGBR...
-   cv::bioinspired::RETINA_COLOR_BAYER: standard bayer sampling
@param useRetinaLogSampling activate retina log sampling, if true, the 2 following parameters can
be used
@param reductionFactor only usefull if param useRetinaLogSampling=true, specifies the reduction
factor of the output frame (as the center (fovea) is high resolution and corners can be
underscaled, then a reduction of the output is allowed without precision leak
@param samplingStrength only usefull if param useRetinaLogSampling=true, specifies the strength of
the log scale that is applied
```

<a id="sym-702207"></a>

## cv::bioinspired::RetinaFastToneMapping::applyFastToneMapping

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retinafasttonemapping.hpp, строка 119 · prototype

```
CV_WRAP void cv::bioinspired::RetinaFastToneMapping::applyFastToneMapping(InputArray inputImage,OutputArray outputToneMappedImage)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702208"></a>

## cv::bioinspired::RetinaFastToneMapping::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retinafasttonemapping.hpp, строка 128 · prototype

```
CV_WRAP void cv::bioinspired::RetinaFastToneMapping::setup(const float photoreceptorsNeighborhoodRadius=3.f,const float ganglioncellsNeighborhoodRadius=1.f,const float meanLuminanceModulatorK=1.f)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702209"></a>

## cv::bioinspired::RetinaFastToneMapping::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/retinafasttonemapping.hpp, строка 130 · prototype

```
CV_WRAP Ptr<RetinaFastToneMapping> cv::bioinspired::RetinaFastToneMapping::create(Size inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-702210"></a>

## cv::bioinspired::SegmentationParameters::SegmentationParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 84 · function

```
cv::bioinspired::SegmentationParameters::SegmentationParameters()
```

AST · строки 84–92

```
84 Инициализирует — : thresholdON(100), thresholdOFF(100), localEnergy_temporalConstant(0.5), localEnergy_spatialConstant(5), neighborhoodEnergy_temporalConstant(1), neighborhoodEnergy_spatialConstant(15), contextEnergy_temporalConstant(1), contextEnergy_spatialConstant(75)
92 Пустое тело функции.
```

<a id="sym-702211"></a>

## cv::bioinspired::TransientAreasSegmentationModule::getSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 129 · prototype

```
CV_WRAP Size cv::bioinspired::TransientAreasSegmentationModule::getSize()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702212"></a>

## cv::bioinspired::TransientAreasSegmentationModule::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 138 · prototype

```
CV_WRAP void cv::bioinspired::TransientAreasSegmentationModule::setup(String segmentationParameterFile="",const bool applyDefaultSetupOnFailure=true)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702213"></a>

## cv::bioinspired::TransientAreasSegmentationModule::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 147 · prototype

```
void cv::bioinspired::TransientAreasSegmentationModule::setup(cv::FileStorage & fs,const bool applyDefaultSetupOnFailure=true)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702214"></a>

## cv::bioinspired::TransientAreasSegmentationModule::setup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 155 · prototype

```
void cv::bioinspired::TransientAreasSegmentationModule::setup(SegmentationParameters newParameters)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702215"></a>

## cv::bioinspired::TransientAreasSegmentationModule::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 159 · prototype

```
SegmentationParameters cv::bioinspired::TransientAreasSegmentationModule::getParameters()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702216"></a>

## cv::bioinspired::TransientAreasSegmentationModule::printSetup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 164 · prototype

```
CV_WRAP const String cv::bioinspired::TransientAreasSegmentationModule::printSetup()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702217"></a>

## cv::bioinspired::TransientAreasSegmentationModule::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 169 · prototype

```
CV_WRAP void cv::bioinspired::TransientAreasSegmentationModule::write(String fs) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702218"></a>

## cv::bioinspired::TransientAreasSegmentationModule::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 174 · prototype

```
void cv::bioinspired::TransientAreasSegmentationModule::write(cv::FileStorage & fs) const
```

Комментарий исходника

```
@brief write xml/yml formated parameters information
@param fs : a cv::Filestorage object ready to be filled
```

<a id="sym-702219"></a>

## cv::bioinspired::TransientAreasSegmentationModule::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 180 · prototype

```
CV_WRAP void cv::bioinspired::TransientAreasSegmentationModule::run(InputArray inputToSegment,const int channelIndex=0)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702220"></a>

## cv::bioinspired::TransientAreasSegmentationModule::getSegmentationPicture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 185 · prototype

```
CV_WRAP void cv::bioinspired::TransientAreasSegmentationModule::getSegmentationPicture(OutputArray transientAreas)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702221"></a>

## cv::bioinspired::TransientAreasSegmentationModule::clearAllBuffers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 189 · prototype

```
CV_WRAP void cv::bioinspired::TransientAreasSegmentationModule::clearAllBuffers()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702222"></a>

## cv::bioinspired::TransientAreasSegmentationModule::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/bioinspired/transientareassegmentationmodule.hpp, строка 194 · prototype

```
CV_WRAP Ptr<TransientAreasSegmentationModule> cv::bioinspired::TransientAreasSegmentationModule::create(Size inputSize)
```

Комментарий исходника

```
@brief allocator
@param inputSize : size of the images input to segment (output will be the same size)
```

<a id="sym-702223"></a>

## cv::UsacParams::UsacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 556 · prototype

```
CV_WRAP cv::UsacParams::UsacParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-702224"></a>

## cv::Rodrigues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 596 · prototype

```
CV_EXPORTS_W void cv::Rodrigues(InputArray src,OutputArray dst,OutputArray jacobian=noArray ())
```

Комментарий исходника

```
@brief Converts a rotation matrix to a rotation vector or vice versa.

@param src Input rotation vector (3x1 or 1x3) or rotation matrix (3x3).
@param dst Output rotation matrix (3x3) or rotation vector (3x1 or 1x3), respectively.
@param jacobian Optional output Jacobian matrix, 3x9 or 9x3, which is a matrix of partial
derivatives of the output array components with respect to the input array components.

\f[\begin{array}{l} \theta \leftarrow norm(r) \\ r  \leftarrow r/ \theta \\ R =  \cos(\theta) I + (1- \cos{\theta} ) r r^T +  \sin(\theta) \vecthreethree{0}{-r_z}{r_y}{r_z}{0}{-r_x}{-r_y}{r_x}{0} \end{array}\f]

Inverse transformation can be also done easily, since

\f[\sin ( \theta ) \vecthreethree{0}{-r_z}{r_y}{r_z}{0}{-r_x}{-r_y}{r_x}{0} = \frac{R - R^T}{2}\f]

A rotation vector is a convenient and most compact representation of a rotation matrix (since any
rotation matrix has just 3 degrees of freedom). The representation is used in the global 3D geometry
optimization procedures like @ref calibrateCamera, @ref stereoCalibrate, or @ref solvePnP .

@note More information about the computation of the derivative of a 3D rotation matrix with respect to its exponential coordinate
can be found in:
- A Compact Formula for the Derivative of a 3-D Rotation in Exponential Coordinates, Guillermo Gallego, Anthony J. Yezzi @cite Gallego2014ACF

@note Useful information on SE(3) and Lie Groups can be found in:
- A tutorial on SE(3) transformation parameterizations and on-manifold optimization, Jose-Luis Blanco @cite blanco2010tutorial
- Lie Groups for 2D and 3D Transformation, Ethan Eade @cite Eade17
- A micro Lie theory for state estimation in robotics, Joan Solà, Jérémie Deray, Dinesh Atchuthan @cite Sol2018AML
```

<a id="sym-702225"></a>

## cv::LMSolver::Callback::~Callback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 612 · function

```
cv::LMSolver::Callback::~Callback()
```

AST · строки 612–612

```
612 Пустое тело функции.
```

<a id="sym-702226"></a>

## cv::LMSolver::Callback::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 625 · prototype

```
bool cv::LMSolver::Callback::compute(InputArray param,OutputArray err,OutputArray J) const
```

Явное объявление · строки 625–625

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702227"></a>

## cv::LMSolver::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 640 · prototype

```
int cv::LMSolver::run(InputOutputArray param) const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702228"></a>

## cv::LMSolver::setMaxIters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 646 · prototype

```
void cv::LMSolver::setMaxIters(int maxIters)
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702229"></a>

## cv::LMSolver::getMaxIters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 650 · prototype

```
int cv::LMSolver::getMaxIters() const
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702230"></a>

## cv::LMSolver::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 659 · prototype

```
Ptr<LMSolver> cv::LMSolver::create(const Ptr<LMSolver::Callback> & cb,int maxIters)
```

Комментарий исходника

```
Creates Levenberg-Marquard solver

@param cb callback
@param maxIters maximum number of iterations that can be further
modified using setMaxIters() method.
```

<a id="sym-702231"></a>

## cv::LMSolver::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 660 · prototype

```
Ptr<LMSolver> cv::LMSolver::create(const Ptr<LMSolver::Callback> & cb,int maxIters,double eps)
```

Реализация для этой записи пока не установлена.

<a id="sym-702232"></a>

## cv::findHomography

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 730 · prototype

```
CV_EXPORTS_W Mat cv::findHomography(InputArray srcPoints,InputArray dstPoints,int method=0,double ransacReprojThreshold=3,OutputArray mask=noArray (),const int maxIters=2000,const double confidence=0.995)
```

Комментарий исходника

```
@brief Finds a perspective transformation between two planes.

@param srcPoints Coordinates of the points in the original plane, a matrix of the type CV_32FC2
or vector\<Point2f\> .
@param dstPoints Coordinates of the points in the target plane, a matrix of the type CV_32FC2 or
a vector\<Point2f\> .
@param method Method used to compute a homography matrix. The following methods are possible:
-   **0** - a regular method using all the points, i.e., the least squares method
-   @ref RANSAC - RANSAC-based robust method
-   @ref LMEDS - Least-Median robust method
-   @ref RHO - PROSAC-based robust method
@param ransacReprojThreshold Maximum allowed reprojection error to treat a point pair as an inlier
(used in the RANSAC and RHO methods only). That is, if
\f[\| \texttt{dstPoints} _i -  \texttt{convertPointsHomogeneous} ( \texttt{H} * \texttt{srcPoints} _i) \|_2  >  \texttt{ransacReprojThreshold}\f]
then the point \f$i\f$ is considered as an outlier. If srcPoints and dstPoints are measured in pixels,
it usually makes sense to set this parameter somewhere in the range of 1 to 10.
@param mask Optional output mask set by a robust method ( RANSAC or LMeDS ). Note that the input
mask values are ignored.
@param maxIters The maximum number of RANSAC iterations.
@param confidence Confidence level, between 0 and 1.

The function finds and returns the perspective transformation \f$H\f$ between the source and the
destination planes:

\f[s_i  \vecthree{x'_i}{y'_i}{1} \sim H  \vecthree{x_i}{y_i}{1}\f]

so that the back-projection error

\f[\sum _i \left ( x'_i- \frac{h_{11} x_i + h_{12} y_i + h_{13}}{h_{31} x_i + h_{32} y_i + h_{33}} \right )^2+ \left ( y'_i- \frac{h_{21} x_i + h_{22} y_i + h_{23}}{h_{31} x_i + h_{32} y_i + h_{33}} \right )^2\f]

is minimized. If the parameter method is set to the default value 0, the function uses all the point
pairs to compute an initial homography estimate with a simple least-squares scheme.

However, if not all of the point pairs ( \f$srcPoints_i\f$, \f$dstPoints_i\f$ ) fit the rigid perspective
transformation (that is, there are some outliers), this initial estimate will be poor. In this case,
you can use one of the three robust methods. The methods RANSAC, LMeDS and RHO try many different
random subsets of the corresponding point pairs (of four pairs each, collinear pairs are discarded), estimate the homography matrix
using this subset and a simple least-squares algorithm, and then compute the quality/goodness of the
computed homography (which is the number of inliers for RANSAC or the least median re-projection error for
LMeDS). The best subset is then used to produce the initial estimate of the homography matrix and
the mask of inliers/outliers.

Regardless of the method, robust or not, the computed homography matrix is refined further (using
inliers only in case of a robust method) with the Levenberg-Marquardt method to reduce the
re-projection error even more.

The methods RANSAC and RHO can handle practically any ratio of outliers but need a threshold to
distinguish inliers from outliers. The method LMeDS does not need any threshold but it works
correctly only when there are more than 50% of inliers. Finally, if there are no outliers and the
noise is rather small, use the default method (method=0).

The function is used to find initial intrinsic and extrinsic matrices. Homography matrix is
determined up to a scale. Thus, it is normalized so that \f$h_{33}=1\f$. Note that whenever an \f$H\f$ matrix
cannot be estimated, an empty one will be returned.

@sa
getAffineTransform, estimateAffine2D, estimateAffinePartial2D, getPerspectiveTransform, warpPerspective,
perspectiveTransform
```

<a id="sym-702233"></a>

## cv::findHomography

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 736 · prototype

```
CV_EXPORTS Mat cv::findHomography(InputArray srcPoints,InputArray dstPoints,OutputArray mask,int method=0,double ransacReprojThreshold=3)
```

Комментарий исходника

```
@overload
```

<a id="sym-702234"></a>

## cv::findHomography

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 740 · prototype

```
CV_EXPORTS_W Mat cv::findHomography(InputArray srcPoints,InputArray dstPoints,OutputArray mask,const UsacParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-702235"></a>

## cv::RQDecomp3x3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 762 · prototype

```
CV_EXPORTS_W Vec3d cv::RQDecomp3x3(InputArray src,OutputArray mtxR,OutputArray mtxQ,OutputArray Qx=noArray (),OutputArray Qy=noArray (),OutputArray Qz=noArray ())
```

Комментарий исходника

```
@brief Computes an RQ decomposition of 3x3 matrices.

@param src 3x3 input matrix.
@param mtxR Output 3x3 upper-triangular matrix.
@param mtxQ Output 3x3 orthogonal matrix.
@param Qx Optional output 3x3 rotation matrix around x-axis.
@param Qy Optional output 3x3 rotation matrix around y-axis.
@param Qz Optional output 3x3 rotation matrix around z-axis.

The function computes a RQ decomposition using the given rotations. This function is used in
#decomposeProjectionMatrix to decompose the left 3x3 submatrix of a projection matrix into a camera
and a rotation matrix.

It optionally returns three rotation matrices, one for each axis, and the three Euler angles in
degrees (as the return value) that could be used in OpenGL. Note, there is always more than one
sequence of rotations about the three principal axes that results in the same orientation of an
object, e.g. see @cite Slabaugh . Returned tree rotation matrices and corresponding three Euler angles
are only one of the possible solutions.
```

<a id="sym-702236"></a>

## cv::decomposeProjectionMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 789 · prototype

```
CV_EXPORTS_W void cv::decomposeProjectionMatrix(InputArray projMatrix,OutputArray cameraMatrix,OutputArray rotMatrix,OutputArray transVect,OutputArray rotMatrixX=noArray (),OutputArray rotMatrixY=noArray (),OutputArray rotMatrixZ=noArray (),OutputArray eulerAngles=noArray ())
```

Комментарий исходника

```
@brief Decomposes a projection matrix into a rotation matrix and a camera intrinsic matrix.

@param projMatrix 3x4 input projection matrix P.
@param cameraMatrix Output 3x3 camera intrinsic matrix \f$\cameramatrix{A}\f$.
@param rotMatrix Output 3x3 external rotation matrix R.
@param transVect Output 4x1 translation vector T.
@param rotMatrixX Optional 3x3 rotation matrix around x-axis.
@param rotMatrixY Optional 3x3 rotation matrix around y-axis.
@param rotMatrixZ Optional 3x3 rotation matrix around z-axis.
@param eulerAngles Optional three-element vector containing three Euler angles of rotation in
degrees.

The function computes a decomposition of a projection matrix into a calibration and a rotation
matrix and the position of a camera.

It optionally returns three rotation matrices, one for each axis, and three Euler angles that could
be used in OpenGL. Note, there is always more than one sequence of rotations about the three
principal axes that results in the same orientation of an object, e.g. see @cite Slabaugh . Returned
tree rotation matrices and corresponding three Euler angles are only one of the possible solutions.

The function is based on RQDecomp3x3 .
```

<a id="sym-702237"></a>

## cv::matMulDeriv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 809 · prototype

```
CV_EXPORTS_W void cv::matMulDeriv(InputArray A,InputArray B,OutputArray dABdA,OutputArray dABdB)
```

Комментарий исходника

```
@brief Computes partial derivatives of the matrix product for each multiplied matrix.

@param A First multiplied matrix.
@param B Second multiplied matrix.
@param dABdA First output derivative matrix d(A\*B)/dA of size
\f$\texttt{A.rows*B.cols} \times {A.rows*A.cols}\f$ .
@param dABdB Second output derivative matrix d(A\*B)/dB of size
\f$\texttt{A.rows*B.cols} \times {B.rows*B.cols}\f$ .

The function computes partial derivatives of the elements of the matrix product \f$A*B\f$ with regard to
the elements of each of the two input matrices. The function is used to compute the Jacobian
matrices in #stereoCalibrate but can also be used in any other similar optimization function.
```

<a id="sym-702238"></a>

## cv::composeRT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 840 · prototype

```
CV_EXPORTS_W void cv::composeRT(InputArray rvec1,InputArray tvec1,InputArray rvec2,InputArray tvec2,OutputArray rvec3,OutputArray tvec3,OutputArray dr3dr1=noArray (),OutputArray dr3dt1=noArray (),OutputArray dr3dr2=noArray (),OutputArray dr3dt2=noArray (),OutputArray dt3dr1=noArray (),OutputArray dt3dt1=noArray (),OutputArray dt3dr2=noArray (),OutputArray dt3dt2=noArray ())
```

Комментарий исходника

```
@brief Combines two rotation-and-shift transformations.

@param rvec1 First rotation vector.
@param tvec1 First translation vector.
@param rvec2 Second rotation vector.
@param tvec2 Second translation vector.
@param rvec3 Output rotation vector of the superposition.
@param tvec3 Output translation vector of the superposition.
@param dr3dr1 Optional output derivative of rvec3 with regard to rvec1
@param dr3dt1 Optional output derivative of rvec3 with regard to tvec1
@param dr3dr2 Optional output derivative of rvec3 with regard to rvec2
@param dr3dt2 Optional output derivative of rvec3 with regard to tvec2
@param dt3dr1 Optional output derivative of tvec3 with regard to rvec1
@param dt3dt1 Optional output derivative of tvec3 with regard to tvec1
@param dt3dr2 Optional output derivative of tvec3 with regard to rvec2
@param dt3dt2 Optional output derivative of tvec3 with regard to tvec2

The functions compute:

\f[\begin{array}{l} \texttt{rvec3} =  \mathrm{rodrigues} ^{-1} \left ( \mathrm{rodrigues} ( \texttt{rvec2} )  \cdot \mathrm{rodrigues} ( \texttt{rvec1} ) \right )  \\ \texttt{tvec3} =  \mathrm{rodrigues} ( \texttt{rvec2} )  \cdot \texttt{tvec1} +  \texttt{tvec2} \end{array} ,\f]

where \f$\mathrm{rodrigues}\f$ denotes a rotation vector to a rotation matrix transformation, and
\f$\mathrm{rodrigues}^{-1}\f$ denotes the inverse transformation. See Rodrigues for details.

Also, the functions can compute the derivatives of the output vectors with regards to the input
vectors (see matMulDeriv ). The functions are used inside #stereoCalibrate but can also be used in
your own code where Levenberg-Marquardt or another gradient-based solver is used to optimize a
function that contains a matrix multiplication.
```

<a id="sym-702239"></a>

## cv::projectPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 881 · prototype

```
CV_EXPORTS_W void cv::projectPoints(InputArray objectPoints,InputArray rvec,InputArray tvec,InputArray cameraMatrix,InputArray distCoeffs,OutputArray imagePoints,OutputArray jacobian=noArray (),double aspectRatio=0)
```

Комментарий исходника

```
@brief Projects 3D points to an image plane.

@param objectPoints Array of object points expressed wrt. the world coordinate frame. A 3xN/Nx3
1-channel or 1xN/Nx1 3-channel (or vector\<Point3f\> ), where N is the number of points in the view.
@param rvec The rotation vector (@ref Rodrigues) that, together with tvec, performs a change of
basis from world to camera coordinate system, see @ref calibrateCamera for details.
@param tvec The translation vector, see parameter description above.
@param cameraMatrix Camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$ . If the vector is empty, the zero distortion coefficients are assumed.
@param imagePoints Output array of image points, 1xN/Nx1 2-channel, or
vector\<Point2f\> .
@param jacobian Optional output 2Nx(10+\<numDistCoeffs\>) jacobian matrix of derivatives of image
points with respect to components of the rotation vector, translation vector, focal lengths,
coordinates of the principal point and the distortion coefficients. In the old interface different
components of the jacobian are returned via different output parameters.
@param aspectRatio Optional "fixed aspect ratio" parameter. If the parameter is not 0, the
function assumes that the aspect ratio (\f$f_x / f_y\f$) is fixed and correspondingly adjusts the
jacobian matrix.

The function computes the 2D projections of 3D points to the image plane, given intrinsic and
extrinsic camera parameters. Optionally, the function computes Jacobians -matrices of partial
derivatives of image points coordinates (as functions of all the input parameters) with respect to
the particular parameters, intrinsic and/or extrinsic. The Jacobians are used during the global
optimization in @ref calibrateCamera, @ref solvePnP, and @ref stereoCalibrate. The function itself
can also be used to compute a re-projection error, given the current intrinsic and extrinsic
parameters.

@note By setting rvec = tvec = \f$[0, 0, 0]\f$, or by setting cameraMatrix to a 3x3 identity matrix,
or by passing zero distortion coefficients, one can get various useful partial cases of the
function. This means, one can compute the distorted coordinates for a sparse set of points or apply
a perspective transformation (and also compute the derivatives) in the ideal zero-distortion setup.
```

<a id="sym-702240"></a>

## cv::solvePnP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 959 · prototype

```
CV_EXPORTS_W bool cv::solvePnP(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,OutputArray rvec,OutputArray tvec,bool useExtrinsicGuess=false,int flags=SOLVEPNP_ITERATIVE)
```

Комментарий исходника

```
@brief Finds an object pose from 3D-2D point correspondences.

@see @ref calib3d_solvePnP

This function returns the rotation and the translation vectors that transform a 3D point expressed in the object
coordinate frame to the camera coordinate frame, using different methods:
- P3P methods (@ref SOLVEPNP_P3P, @ref SOLVEPNP_AP3P): need 4 input points to return a unique solution.
- @ref SOLVEPNP_IPPE Input points must be >= 4 and object points must be coplanar.
- @ref SOLVEPNP_IPPE_SQUARE Special case suitable for marker pose estimation.
Number of input points must be 4. Object points must be defined in the following order:
- point 0: [-squareLength / 2,  squareLength / 2, 0]
- point 1: [ squareLength / 2,  squareLength / 2, 0]
- point 2: [ squareLength / 2, -squareLength / 2, 0]
- point 3: [-squareLength / 2, -squareLength / 2, 0]
- for all the other flags, number of input points must be >= 4 and object points can be in any configuration.

@param objectPoints Array of object points in the object coordinate space, Nx3 1-channel or
1xN/Nx1 3-channel, where N is the number of points. vector\<Point3d\> can be also passed here.
@param imagePoints Array of corresponding image points, Nx2 1-channel or 1xN/Nx1 2-channel,
where N is the number of points. vector\<Point2d\> can be also passed here.
@param cameraMatrix Input camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param rvec Output rotation vector (see @ref Rodrigues ) that, together with tvec, brings points from
the model coordinate system to the camera coordinate system.
@param tvec Output translation vector.
@param useExtrinsicGuess Parameter used for #SOLVEPNP_ITERATIVE. If true (1), the function uses
the provided rvec and tvec values as initial approximations of the rotation and translation
vectors, respectively, and further optimizes them.
@param flags Method for solving a PnP problem: see @ref calib3d_solvePnP_flags

More information about Perspective-n-Points is described in @ref calib3d_solvePnP

@note
-   An example of how to use solvePnP for planar augmented reality can be found at
opencv_source_code/samples/python/plane_ar.py
-   If you are using Python:
- Numpy array slices won't work as input because solvePnP requires contiguous
arrays (enforced by the assertion using cv::Mat::checkVector() around line 55 of
modules/calib3d/src/solvepnp.cpp version 2.4.9)
- The P3P algorithm requires image points to be in an array of shape (N,1,2) due
to its calling of #undistortPoints (around line 75 of modules/calib3d/src/solvepnp.cpp version 2.4.9)
which requires 2-channel information.
- Thus, given some data D = np.array(...) where D.shape = (N,M), in order to use a subset of
it as, e.g., imagePoints, one must effectively copy it into a new array: imagePoints =
np.ascontiguousarray(D[:,:2]).reshape((N,1,2))
-   The methods @ref SOLVEPNP_DLS and @ref SOLVEPNP_UPNP cannot be used as the current implementations are
unstable and sometimes give completely wrong results. If you pass one of these two
flags, @ref SOLVEPNP_EPNP method will be used instead.
-   The minimum number of points is 4 in the general case. In the case of @ref SOLVEPNP_P3P and @ref SOLVEPNP_AP3P
methods, it is required to use exactly 4 points (the first 3 points are used to estimate all the solutions
of the P3P problem, the last one is used to retain the best solution that minimizes the reprojection error).
-   With @ref SOLVEPNP_ITERATIVE method and `useExtrinsicGuess=true`, the minimum number of points is 3 (3 points
are sufficient to compute a pose but there are up to 4 solutions). The initial solution should be close to the
global solution to converge.
-   With @ref SOLVEPNP_IPPE input points must be >= 4 and object points must be coplanar.
-   With @ref SOLVEPNP_IPPE_SQUARE this is a special case suitable for marker pose estimation.
Number of input points must be 4. Object points must be defined in the following order:
- point 0: [-squareLength / 2,  squareLength / 2, 0]
- point 1: [ squareLength / 2,  squareLength / 2, 0]
- point 2: [ squareLength / 2, -squareLength / 2, 0]
- point 3: [-squareLength / 2, -squareLength / 2, 0]
-  With @ref SOLVEPNP_SQPNP input points must be >= 3
```

<a id="sym-702241"></a>

## cv::solvePnPRansac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1007 · prototype

```
CV_EXPORTS_W bool cv::solvePnPRansac(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,OutputArray rvec,OutputArray tvec,bool useExtrinsicGuess=false,int iterationsCount=100,float reprojectionError=8.0,double confidence=0.99,OutputArray inliers=noArray (),int flags=SOLVEPNP_ITERATIVE)
```

Комментарий исходника

```
@brief Finds an object pose from 3D-2D point correspondences using the RANSAC scheme.

@see @ref calib3d_solvePnP

@param objectPoints Array of object points in the object coordinate space, Nx3 1-channel or
1xN/Nx1 3-channel, where N is the number of points. vector\<Point3d\> can be also passed here.
@param imagePoints Array of corresponding image points, Nx2 1-channel or 1xN/Nx1 2-channel,
where N is the number of points. vector\<Point2d\> can be also passed here.
@param cameraMatrix Input camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param rvec Output rotation vector (see @ref Rodrigues ) that, together with tvec, brings points from
the model coordinate system to the camera coordinate system.
@param tvec Output translation vector.
@param useExtrinsicGuess Parameter used for @ref SOLVEPNP_ITERATIVE. If true (1), the function uses
the provided rvec and tvec values as initial approximations of the rotation and translation
vectors, respectively, and further optimizes them.
@param iterationsCount Number of iterations.
@param reprojectionError Inlier threshold value used by the RANSAC procedure. The parameter value
is the maximum allowed distance between the observed and computed point projections to consider it
an inlier.
@param confidence The probability that the algorithm produces a useful result.
@param inliers Output vector that contains indices of inliers in objectPoints and imagePoints .
@param flags Method for solving a PnP problem (see @ref solvePnP ).

The function estimates an object pose given a set of object points, their corresponding image
projections, as well as the camera intrinsic matrix and the distortion coefficients. This function finds such
a pose that minimizes reprojection error, that is, the sum of squared distances between the observed
projections imagePoints and the projected (using @ref projectPoints ) objectPoints. The use of RANSAC
makes the function resistant to outliers.

@note
-   An example of how to use solvePNPRansac for object detection can be found at
opencv_source_code/samples/cpp/tutorial_code/calib3d/real_time_pose_estimation/
-   The default method used to estimate the camera pose for the Minimal Sample Sets step
is #SOLVEPNP_EPNP. Exceptions are:
- if you choose #SOLVEPNP_P3P or #SOLVEPNP_AP3P, these methods will be used.
- if the number of input points is equal to 4, #SOLVEPNP_P3P is used.
-   The method used to estimate the camera pose using all the inliers is defined by the
flags parameters unless it is equal to #SOLVEPNP_P3P or #SOLVEPNP_AP3P. In this case,
the method #SOLVEPNP_EPNP will be used instead.
```

<a id="sym-702242"></a>

## cv::solvePnPRansac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1019 · prototype

```
CV_EXPORTS_W bool cv::solvePnPRansac(InputArray objectPoints,InputArray imagePoints,InputOutputArray cameraMatrix,InputArray distCoeffs,OutputArray rvec,OutputArray tvec,OutputArray inliers,const UsacParams & params=UsacParams ())
```

Комментарий исходника

```
Finds rotation and translation vector.
If cameraMatrix is given then run P3P. Otherwise run linear P6P and output cameraMatrix too.
```

<a id="sym-702243"></a>

## cv::solveP3P

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1051 · prototype

```
CV_EXPORTS_W int cv::solveP3P(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,int flags)
```

Комментарий исходника

```
@brief Finds an object pose from 3 3D-2D point correspondences.

@see @ref calib3d_solvePnP

@param objectPoints Array of object points in the object coordinate space, 3x3 1-channel or
1x3/3x1 3-channel. vector\<Point3f\> can be also passed here.
@param imagePoints Array of corresponding image points, 3x2 1-channel or 1x3/3x1 2-channel.
vector\<Point2f\> can be also passed here.
@param cameraMatrix Input camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param rvecs Output rotation vectors (see @ref Rodrigues ) that, together with tvecs, brings points from
the model coordinate system to the camera coordinate system. A P3P problem has up to 4 solutions.
@param tvecs Output translation vectors.
@param flags Method for solving a P3P problem:
-   @ref SOLVEPNP_P3P Method is based on the paper of X.S. Gao, X.-R. Hou, J. Tang, H.-F. Chang
"Complete Solution Classification for the Perspective-Three-Point Problem" (@cite gao2003complete).
-   @ref SOLVEPNP_AP3P Method is based on the paper of T. Ke and S. Roumeliotis.
"An Efficient Algebraic Solution to the Perspective-Three-Point Problem" (@cite Ke17).

The function estimates the object pose given 3 object points, their corresponding image
projections, as well as the camera intrinsic matrix and the distortion coefficients.

@note
The solutions are sorted by reprojection errors (lowest to highest).
```

<a id="sym-702244"></a>

## cv::solvePnPRefineLM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1080 · prototype

```
CV_EXPORTS_W void cv::solvePnPRefineLM(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,TermCriteria criteria=TermCriteria (TermCriteria::EPS+TermCriteria::COUNT,20,FLT_EPSILON))
```

Комментарий исходника

```
@brief Refine a pose (the translation and the rotation that transform a 3D point expressed in the object coordinate frame
to the camera coordinate frame) from a 3D-2D point correspondences and starting from an initial solution.

@see @ref calib3d_solvePnP

@param objectPoints Array of object points in the object coordinate space, Nx3 1-channel or 1xN/Nx1 3-channel,
where N is the number of points. vector\<Point3d\> can also be passed here.
@param imagePoints Array of corresponding image points, Nx2 1-channel or 1xN/Nx1 2-channel,
where N is the number of points. vector\<Point2d\> can also be passed here.
@param cameraMatrix Input camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param rvec Input/Output rotation vector (see @ref Rodrigues ) that, together with tvec, brings points from
the model coordinate system to the camera coordinate system. Input values are used as an initial solution.
@param tvec Input/Output translation vector. Input values are used as an initial solution.
@param criteria Criteria when to stop the Levenberg-Marquard iterative algorithm.

The function refines the object pose given at least 3 object points, their corresponding image
projections, an initial solution for the rotation and translation vector,
as well as the camera intrinsic matrix and the distortion coefficients.
The function minimizes the projection error with respect to the rotation and the translation vectors, according
to a Levenberg-Marquardt iterative minimization @cite Madsen04 @cite Eade13 process.
```

<a id="sym-702245"></a>

## cv::solvePnPRefineVVS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1111 · prototype

```
CV_EXPORTS_W void cv::solvePnPRefineVVS(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,TermCriteria criteria=TermCriteria (TermCriteria::EPS+TermCriteria::COUNT,20,FLT_EPSILON),double VVSlambda=1)
```

Комментарий исходника

```
@brief Refine a pose (the translation and the rotation that transform a 3D point expressed in the object coordinate frame
to the camera coordinate frame) from a 3D-2D point correspondences and starting from an initial solution.

@see @ref calib3d_solvePnP

@param objectPoints Array of object points in the object coordinate space, Nx3 1-channel or 1xN/Nx1 3-channel,
where N is the number of points. vector\<Point3d\> can also be passed here.
@param imagePoints Array of corresponding image points, Nx2 1-channel or 1xN/Nx1 2-channel,
where N is the number of points. vector\<Point2d\> can also be passed here.
@param cameraMatrix Input camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param rvec Input/Output rotation vector (see @ref Rodrigues ) that, together with tvec, brings points from
the model coordinate system to the camera coordinate system. Input values are used as an initial solution.
@param tvec Input/Output translation vector. Input values are used as an initial solution.
@param criteria Criteria when to stop the Levenberg-Marquard iterative algorithm.
@param VVSlambda Gain for the virtual visual servoing control law, equivalent to the \f$\alpha\f$
gain in the Damped Gauss-Newton formulation.

The function refines the object pose given at least 3 object points, their corresponding image
projections, an initial solution for the rotation and translation vector,
as well as the camera intrinsic matrix and the distortion coefficients.
The function minimizes the projection error with respect to the rotation and the translation vectors, using a
virtual visual servoing (VVS) @cite Chaumette06 @cite Marchand16 scheme.
```

<a id="sym-702246"></a>

## cv::solvePnPGeneric

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1189 · prototype

```
CV_EXPORTS_W int cv::solvePnPGeneric(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,bool useExtrinsicGuess=false,SolvePnPMethod flags=SOLVEPNP_ITERATIVE,InputArray rvec=noArray (),InputArray tvec=noArray (),OutputArray reprojectionError=noArray ())
```

Комментарий исходника

```
@brief Finds an object pose from 3D-2D point correspondences.

@see @ref calib3d_solvePnP

This function returns a list of all the possible solutions (a solution is a <rotation vector, translation vector>
couple), depending on the number of input points and the chosen method:
- P3P methods (@ref SOLVEPNP_P3P, @ref SOLVEPNP_AP3P): 3 or 4 input points. Number of returned solutions can be between 0 and 4 with 3 input points.
- @ref SOLVEPNP_IPPE Input points must be >= 4 and object points must be coplanar. Returns 2 solutions.
- @ref SOLVEPNP_IPPE_SQUARE Special case suitable for marker pose estimation.
Number of input points must be 4 and 2 solutions are returned. Object points must be defined in the following order:
- point 0: [-squareLength / 2,  squareLength / 2, 0]
- point 1: [ squareLength / 2,  squareLength / 2, 0]
- point 2: [ squareLength / 2, -squareLength / 2, 0]
- point 3: [-squareLength / 2, -squareLength / 2, 0]
- for all the other flags, number of input points must be >= 4 and object points can be in any configuration.
Only 1 solution is returned.

@param objectPoints Array of object points in the object coordinate space, Nx3 1-channel or
1xN/Nx1 3-channel, where N is the number of points. vector\<Point3d\> can be also passed here.
@param imagePoints Array of corresponding image points, Nx2 1-channel or 1xN/Nx1 2-channel,
where N is the number of points. vector\<Point2d\> can be also passed here.
@param cameraMatrix Input camera intrinsic matrix \f$\cameramatrix{A}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param rvecs Vector of output rotation vectors (see @ref Rodrigues ) that, together with tvecs, brings points from
the model coordinate system to the camera coordinate system.
@param tvecs Vector of output translation vectors.
@param useExtrinsicGuess Parameter used for #SOLVEPNP_ITERATIVE. If true (1), the function uses
the provided rvec and tvec values as initial approximations of the rotation and translation
vectors, respectively, and further optimizes them.
@param flags Method for solving a PnP problem: see @ref calib3d_solvePnP_flags
@param rvec Rotation vector used to initialize an iterative PnP refinement algorithm, when flag is @ref SOLVEPNP_ITERATIVE
and useExtrinsicGuess is set to true.
@param tvec Translation vector used to initialize an iterative PnP refinement algorithm, when flag is @ref SOLVEPNP_ITERATIVE
and useExtrinsicGuess is set to true.
@param reprojectionError Optional vector of reprojection error, that is the RMS error
(\f$ \text{RMSE} = \sqrt{\frac{\sum_{i}^{N} \left ( \hat{y_i} - y_i \right )^2}{N}} \f$) between the input image points
and the 3D object points projected with the estimated pose.

More information is described in @ref calib3d_solvePnP

@note
-   An example of how to use solvePnP for planar augmented reality can be found at
opencv_source_code/samples/python/plane_ar.py
-   If you are using Python:
- Numpy array slices won't work as input because solvePnP requires contiguous
arrays (enforced by the assertion using cv::Mat::checkVector() around line 55 of
modules/calib3d/src/solvepnp.cpp version 2.4.9)
- The P3P algorithm requires image points to be in an array of shape (N,1,2) due
to its calling of #undistortPoints (around line 75 of modules/calib3d/src/solvepnp.cpp version 2.4.9)
which requires 2-channel information.
- Thus, given some data D = np.array(...) where D.shape = (N,M), in order to use a subset of
it as, e.g., imagePoints, one must effectively copy it into a new array: imagePoints =
np.ascontiguousarray(D[:,:2]).reshape((N,1,2))
-   The methods @ref SOLVEPNP_DLS and @ref SOLVEPNP_UPNP cannot be used as the current implementations are
unstable and sometimes give completely wrong results. If you pass one of these two
flags, @ref SOLVEPNP_EPNP method will be used instead.
-   The minimum number of points is 4 in the general case. In the case of @ref SOLVEPNP_P3P and @ref SOLVEPNP_AP3P
methods, it is required to use exactly 4 points (the first 3 points are used to estimate all the solutions
of the P3P problem, the last one is used to retain the best solution that minimizes the reprojection error).
-   With @ref SOLVEPNP_ITERATIVE method and `useExtrinsicGuess=true`, the minimum number of points is 3 (3 points
are sufficient to compute a pose but there are up to 4 solutions). The initial solution should be close to the
global solution to converge.
-   With @ref SOLVEPNP_IPPE input points must be >= 4 and object points must be coplanar.
-   With @ref SOLVEPNP_IPPE_SQUARE this is a special case suitable for marker pose estimation.
Number of input points must be 4. Object points must be defined in the following order:
- point 0: [-squareLength / 2,  squareLength / 2, 0]
- point 1: [ squareLength / 2,  squareLength / 2, 0]
- point 2: [ squareLength / 2, -squareLength / 2, 0]
- point 3: [-squareLength / 2, -squareLength / 2, 0]
```

<a id="sym-702247"></a>

## cv::initCameraMatrix2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1211 · prototype

```
CV_EXPORTS_W Mat cv::initCameraMatrix2D(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,Size imageSize,double aspectRatio=1.0)
```

Комментарий исходника

```
@brief Finds an initial camera intrinsic matrix from 3D-2D point correspondences.

@param objectPoints Vector of vectors of the calibration pattern points in the calibration pattern
coordinate space. In the old interface all the per-view vectors are concatenated. See
#calibrateCamera for details.
@param imagePoints Vector of vectors of the projections of the calibration pattern points. In the
old interface all the per-view vectors are concatenated.
@param imageSize Image size in pixels used to initialize the principal point.
@param aspectRatio If it is zero or negative, both \f$f_x\f$ and \f$f_y\f$ are estimated independently.
Otherwise, \f$f_x = f_y * \texttt{aspectRatio}\f$ .

The function estimates and returns an initial camera intrinsic matrix for the camera calibration process.
Currently, the function only supports planar calibration patterns, which are patterns where each
object point has z-coordinate =0.
```

<a id="sym-702248"></a>

## cv::findChessboardCorners

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1266 · prototype

```
CV_EXPORTS_W bool cv::findChessboardCorners(InputArray image,Size patternSize,OutputArray corners,int flags=CALIB_CB_ADAPTIVE_THRESH+CALIB_CB_NORMALIZE_IMAGE)
```

Комментарий исходника

```
@brief Finds the positions of internal corners of the chessboard.

@param image Source chessboard view. It must be an 8-bit grayscale or color image.
@param patternSize Number of inner corners per a chessboard row and column
( patternSize = cv::Size(points_per_row,points_per_colum) = cv::Size(columns,rows) ).
@param corners Output array of detected corners.
@param flags Various operation flags that can be zero or a combination of the following values:
-   @ref CALIB_CB_ADAPTIVE_THRESH Use adaptive thresholding to convert the image to black
and white, rather than a fixed threshold level (computed from the average image brightness).
-   @ref CALIB_CB_NORMALIZE_IMAGE Normalize the image gamma with equalizeHist before
applying fixed or adaptive thresholding.
-   @ref CALIB_CB_FILTER_QUADS Use additional criteria (like contour area, perimeter,
square-like shape) to filter out false quads extracted at the contour retrieval stage.
-   @ref CALIB_CB_FAST_CHECK Run a fast check on the image that looks for chessboard corners,
and shortcut the call if none is found. This can drastically speed up the call in the
degenerate condition when no chessboard is observed.

The function attempts to determine whether the input image is a view of the chessboard pattern and
locate the internal chessboard corners. The function returns a non-zero value if all of the corners
are found and they are placed in a certain order (row by row, left to right in every row).
Otherwise, if the function fails to find all the corners or reorder them, it returns 0. For example,
a regular chessboard has 8 x 8 squares and 7 x 7 internal corners, that is, points where the black
squares touch each other. The detected coordinates are approximate, and to determine their positions
more accurately, the function calls cornerSubPix. You also may use the function cornerSubPix with
different parameters if returned coordinates are not accurate enough.

Sample usage of detecting and drawing chessboard corners: :
@code
Size patternsize(8,6); //interior number of corners
Mat gray = ....; //source image
vector<Point2f> corners; //this will be filled by the detected corners

//CALIB_CB_FAST_CHECK saves a lot of time on images
//that do not contain any chessboard corners
bool patternfound = findChessboardCorners(gray, patternsize, corners,
CALIB_CB_ADAPTIVE_THRESH + CALIB_CB_NORMALIZE_IMAGE
+ CALIB_CB_FAST_CHECK);

if(patternfound)
cornerSubPix(gray, corners, Size(11, 11), Size(-1, -1),
TermCriteria(CV_TERMCRIT_EPS + CV_TERMCRIT_ITER, 30, 0.1));

drawChessboardCorners(img, patternsize, Mat(corners), patternfound);
@endcode
@note The function requires white space (like a square-thick border, the wider the better) around
the board to make the detection more robust in various environments. Otherwise, if there is no
border and the background is dark, the outer black squares cannot be segmented properly and so the
square grouping and ordering algorithm fails.

Use gen_pattern.py (@ref tutorial_camera_calibration_pattern) to create checkerboard.
```

<a id="sym-702249"></a>

## cv::checkChessboard

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1273 · prototype

```
CV_EXPORTS_W bool cv::checkChessboard(InputArray img,Size size)
```

Комментарий исходника

```
Checks whether the image contains chessboard of the specific size or not.
If yes, nonzero value is returned.
```

<a id="sym-702250"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1325 · prototype

```
cv::CV_EXPORTS_AS(findChessboardCornersSBWithMeta)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Finds the positions of internal corners of the chessboard using a sector based approach.

@param image Source chessboard view. It must be an 8-bit grayscale or color image.
@param patternSize Number of inner corners per a chessboard row and column
( patternSize = cv::Size(points_per_row,points_per_colum) = cv::Size(columns,rows) ).
@param corners Output array of detected corners.
@param flags Various operation flags that can be zero or a combination of the following values:
-   @ref CALIB_CB_NORMALIZE_IMAGE Normalize the image gamma with equalizeHist before detection.
-   @ref CALIB_CB_EXHAUSTIVE Run an exhaustive search to improve detection rate.
-   @ref CALIB_CB_ACCURACY Up sample input image to improve sub-pixel accuracy due to aliasing effects.
-   @ref CALIB_CB_LARGER The detected pattern is allowed to be larger than patternSize (see description).
-   @ref CALIB_CB_MARKER The detected pattern must have a marker (see description).
This should be used if an accurate camera calibration is required.
@param meta Optional output arrray of detected corners (CV_8UC1 and size = cv::Size(columns,rows)).
Each entry stands for one corner of the pattern and can have one of the following values:
-   0 = no meta data attached
-   1 = left-top corner of a black cell
-   2 = left-top corner of a white cell
-   3 = left-top corner of a black cell with a white marker dot
-   4 = left-top corner of a white cell with a black marker dot (pattern origin in case of markers otherwise first corner)

The function is analog to #findChessboardCorners but uses a localized radon
transformation approximated by box filters being more robust to all sort of
noise, faster on larger images and is able to directly return the sub-pixel
position of the internal chessboard corners. The Method is based on the paper
@cite duda2018 "Accurate Detection and Localization of Checkerboard Corners for
Calibration" demonstrating that the returned sub-pixel positions are more
accurate than the one returned by cornerSubPix allowing a precise camera
calibration for demanding applications.

In the case, the flags @ref CALIB_CB_LARGER or @ref CALIB_CB_MARKER are given,
the result can be recovered from the optional meta array. Both flags are
helpful to use calibration patterns exceeding the field of view of the camera.
These oversized patterns allow more accurate calibrations as corners can be
utilized, which are as close as possible to the image borders.  For a
consistent coordinate system across all images, the optional marker (see image
below) can be used to move the origin of the board to the location where the
black circle is located.

@note The function requires a white boarder with roughly the same width as one
of the checkerboard fields around the whole board to improve the detection in
various environments. In addition, because of the localized radon
transformation it is beneficial to use round corners for the field corners
which are located on the outside of the board. The following figure illustrates
a sample checkerboard optimized for the detection. However, any other checkerboard
can be used as well.

Use gen_pattern.py (@ref tutorial_camera_calibration_pattern) to create checkerboard.
![Checkerboard](pics/checkerboard_radon.png)
```

<a id="sym-702251"></a>

## cv::findChessboardCornersSB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1330 · function

```
CV_EXPORTS_W bool cv::findChessboardCornersSB(InputArray image,Size patternSize,OutputArray corners,int flags=0)
```

AST · строки 1330–1334

```
1333 Возвращает findChessboardCornersSB(image, patternSize, corners, flags, noArray())
```

<a id="sym-702252"></a>

## cv::estimateChessboardSharpness

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1363 · prototype

```
CV_EXPORTS_W Scalar cv::estimateChessboardSharpness(InputArray image,Size patternSize,InputArray corners,float rise_distance=0.8F,bool vertical=false,OutputArray sharpness=noArray ())
```

Комментарий исходника

```
@brief Estimates the sharpness of a detected chessboard.

Image sharpness, as well as brightness, are a critical parameter for accuracte
camera calibration. For accessing these parameters for filtering out
problematic calibraiton images, this method calculates edge profiles by traveling from
black to white chessboard cell centers. Based on this, the number of pixels is
calculated required to transit from black to white. This width of the
transition area is a good indication of how sharp the chessboard is imaged
and should be below ~3.0 pixels.

@param image Gray image used to find chessboard corners
@param patternSize Size of a found chessboard pattern
@param corners Corners found by #findChessboardCornersSB
@param rise_distance Rise distance 0.8 means 10% ... 90% of the final signal strength
@param vertical By default edge responses for horizontal lines are calculated
@param sharpness Optional output array with a sharpness value for calculated edge responses (see description)

The optional sharpness array is of type CV_32FC1 and has for each calculated
profile one row with the following five entries:
0 = x coordinate of the underlying edge in the image
1 = y coordinate of the underlying edge in the image
2 = width of the transition area (sharpness)
3 = signal strength in the black cell (min brightness)
4 = signal strength in the white cell (max brightness)

@return Scalar(average sharpness, average min brightness, average max brightness,0)
```

<a id="sym-702253"></a>

## cv::find4QuadCornerSubpix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1369 · prototype

```
CV_EXPORTS_W bool cv::find4QuadCornerSubpix(InputArray img,InputOutputArray corners,Size region_size)
```

Комментарий исходника

```
! finds subpixel-accurate positions of the chessboard corners
```

<a id="sym-702254"></a>

## cv::drawChessboardCorners

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1383 · prototype

```
CV_EXPORTS_W void cv::drawChessboardCorners(InputOutputArray image,Size patternSize,InputArray corners,bool patternWasFound)
```

Комментарий исходника

```
@brief Renders the detected chessboard corners.

@param image Destination image. It must be an 8-bit color image.
@param patternSize Number of inner corners per a chessboard row and column
(patternSize = cv::Size(points_per_row,points_per_column)).
@param corners Array of detected corners, the output of #findChessboardCorners.
@param patternWasFound Parameter indicating whether the complete board was found or not. The
return value of #findChessboardCorners should be passed here.

The function draws individual chessboard corners detected either as red circles if the board was not
found, or as colored corners connected with lines if the board was found.
```

<a id="sym-702255"></a>

## cv::drawFrameAxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1402 · prototype

```
CV_EXPORTS_W void cv::drawFrameAxes(InputOutputArray image,InputArray cameraMatrix,InputArray distCoeffs,InputArray rvec,InputArray tvec,float length,int thickness=3)
```

Комментарий исходника

```
@brief Draw axes of the world/object coordinate system from pose estimation. @sa solvePnP

@param image Input/output image. It must have 1 or 3 channels. The number of channels is not altered.
@param cameraMatrix Input 3x3 floating-point matrix of camera intrinsic parameters.
\f$\cameramatrix{A}\f$
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is empty, the zero distortion coefficients are assumed.
@param rvec Rotation vector (see @ref Rodrigues ) that, together with tvec, brings points from
the model coordinate system to the camera coordinate system.
@param tvec Translation vector.
@param length Length of the painted axes in the same unit than tvec (usually in meters).
@param thickness Line thickness of the painted axes.

This function draws the axes of the world/object coordinate system w.r.t. to the camera frame.
OX is drawn in red, OY in green and OZ in blue.
```

<a id="sym-702256"></a>

## cv::CirclesGridFinderParameters::CirclesGridFinderParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1407 · prototype

```
CV_WRAP cv::CirclesGridFinderParameters::CirclesGridFinderParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-702257"></a>

## cv::findCirclesGrid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1469 · prototype

```
CV_EXPORTS_W bool cv::findCirclesGrid(InputArray image,Size patternSize,OutputArray centers,int flags,const Ptr<FeatureDetector> & blobDetector,const CirclesGridFinderParameters & parameters)
```

Комментарий исходника

```
@brief Finds centers in the grid of circles.

@param image grid view of input circles; it must be an 8-bit grayscale or color image.
@param patternSize number of circles per row and column
( patternSize = Size(points_per_row, points_per_colum) ).
@param centers output array of detected centers.
@param flags various operation flags that can be one of the following values:
-   @ref CALIB_CB_SYMMETRIC_GRID uses symmetric pattern of circles.
-   @ref CALIB_CB_ASYMMETRIC_GRID uses asymmetric pattern of circles.
-   @ref CALIB_CB_CLUSTERING uses a special algorithm for grid detection. It is more robust to
perspective distortions but much more sensitive to background clutter.
@param blobDetector feature detector that finds blobs like dark circles on light background.
If `blobDetector` is NULL then `image` represents Point2f array of candidates.
@param parameters struct for finding circles in a grid pattern.

The function attempts to determine whether the input image contains a grid of circles. If it is, the
function locates centers of the circles. The function returns a non-zero value if all of the centers
have been found and they have been placed in a certain order (row by row, left to right in every
row). Otherwise, if the function fails to find all the corners or reorder them, it returns 0.

Sample usage of detecting and drawing the centers of circles: :
@code
Size patternsize(7,7); //number of centers
Mat gray = ...; //source image
vector<Point2f> centers; //this will be filled by the detected centers

bool patternfound = findCirclesGrid(gray, patternsize, centers);

drawChessboardCorners(img, patternsize, Mat(centers), patternfound);
@endcode
@note The function requires white space (like a square-thick border, the wider the better) around
the board to make the detection more robust in various environments.
```

<a id="sym-702258"></a>

## cv::findCirclesGrid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1475 · prototype

```
CV_EXPORTS_W bool cv::findCirclesGrid(InputArray image,Size patternSize,OutputArray centers,int flags=CALIB_CB_SYMMETRIC_GRID,const Ptr<FeatureDetector> & blobDetector=SimpleBlobDetector::create ())
```

Комментарий исходника

```
@overload
```

<a id="sym-702259"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1595 · prototype

```
cv::CV_EXPORTS_AS(calibrateCameraExtended)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Finds the camera intrinsic and extrinsic parameters from several views of a calibration
pattern.

@param objectPoints In the new interface it is a vector of vectors of calibration pattern points in
the calibration pattern coordinate space (e.g. std::vector<std::vector<cv::Vec3f>>). The outer
vector contains as many elements as the number of pattern views. If the same calibration pattern
is shown in each view and it is fully visible, all the vectors will be the same. Although, it is
possible to use partially occluded patterns or even different patterns in different views. Then,
the vectors will be different. Although the points are 3D, they all lie in the calibration pattern's
XY coordinate plane (thus 0 in the Z-coordinate), if the used calibration pattern is a planar rig.
In the old interface all the vectors of object points from different views are concatenated
together.
@param imagePoints In the new interface it is a vector of vectors of the projections of calibration
pattern points (e.g. std::vector<std::vector<cv::Vec2f>>). imagePoints.size() and
objectPoints.size(), and imagePoints[i].size() and objectPoints[i].size() for each i, must be equal,
respectively. In the old interface all the vectors of object points from different views are
concatenated together.
@param imageSize Size of the image used only to initialize the camera intrinsic matrix.
@param cameraMatrix Input/output 3x3 floating-point camera intrinsic matrix
\f$\cameramatrix{A}\f$ . If @ref CALIB_USE_INTRINSIC_GUESS
and/or @ref CALIB_FIX_ASPECT_RATIO, @ref CALIB_FIX_PRINCIPAL_POINT or @ref CALIB_FIX_FOCAL_LENGTH
are specified, some or all of fx, fy, cx, cy must be initialized before calling the function.
@param distCoeffs Input/output vector of distortion coefficients
\f$\distcoeffs\f$.
@param rvecs Output vector of rotation vectors (@ref Rodrigues ) estimated for each pattern view
(e.g. std::vector<cv::Mat>>). That is, each i-th rotation vector together with the corresponding
i-th translation vector (see the next output parameter description) brings the calibration pattern
from the object coordinate space (in which object points are specified) to the camera coordinate
space. In more technical terms, the tuple of the i-th rotation and translation vector performs
a change of basis from object coordinate space to camera coordinate space. Due to its duality, this
tuple is equivalent to the position of the calibration pattern with respect to the camera coordinate
space.
@param tvecs Output vector of translation vectors estimated for each pattern view, see parameter
describtion above.
@param stdDeviationsIntrinsics Output vector of standard deviations estimated for intrinsic
parameters. Order of deviations values:
\f$(f_x, f_y, c_x, c_y, k_1, k_2, p_1, p_2, k_3, k_4, k_5, k_6 , s_1, s_2, s_3,
s_4, \tau_x, \tau_y)\f$ If one of parameters is not estimated, it's deviation is equals to zero.
@param stdDeviationsExtrinsics Output vector of standard deviations estimated for extrinsic
parameters. Order of deviations values: \f$(R_0, T_0, \dotsc , R_{M - 1}, T_{M - 1})\f$ where M is
the number of pattern views. \f$R_i, T_i\f$ are concatenated 1x3 vectors.
@param perViewErrors Output vector of the RMS re-projection error estimated for each pattern view.
@param flags Different flags that may be zero or a combination of the following values:
-   @ref CALIB_USE_INTRINSIC_GUESS cameraMatrix contains valid initial values of
fx, fy, cx, cy that are optimized further. Otherwise, (cx, cy) is initially set to the image
center ( imageSize is used), and focal distances are computed in a least-squares fashion.
Note, that if intrinsic parameters are known, there is no need to use this function just to
estimate extrinsic parameters. Use @ref solvePnP instead.
-   @ref CALIB_FIX_PRINCIPAL_POINT The principal point is not changed during the global
optimization. It stays at the center or at a different location specified when
@ref CALIB_USE_INTRINSIC_GUESS is set too.
-   @ref CALIB_FIX_ASPECT_RATIO The functions consider only fy as a free parameter. The
ratio fx/fy stays the same as in the input cameraMatrix . When
@ref CALIB_USE_INTRINSIC_GUESS is not set, the actual input values of fx and fy are
ignored, only their ratio is computed and used further.
-   @ref CALIB_ZERO_TANGENT_DIST Tangential distortion coefficients \f$(p_1, p_2)\f$ are set
to zeros and stay zero.
-   @ref CALIB_FIX_FOCAL_LENGTH The focal length is not changed during the global optimization if
@ref CALIB_USE_INTRINSIC_GUESS is set.
-   @ref CALIB_FIX_K1,..., @ref CALIB_FIX_K6 The corresponding radial distortion
coefficient is not changed during the optimization. If @ref CALIB_USE_INTRINSIC_GUESS is
set, the coefficient from the supplied distCoeffs matrix is used. Otherwise, it is set to 0.
-   @ref CALIB_RATIONAL_MODEL Coefficients k4, k5, and k6 are enabled. To provide the
backward compatibility, this extra flag should be explicitly specified to make the
calibration function use the rational model and return 8 coefficients or more.
-   @ref CALIB_THIN_PRISM_MODEL Coefficients s1, s2, s3 and s4 are enabled. To provide the
backward compatibility, this extra flag should be explicitly specified to make the
calibration function use the thin prism model and return 12 coefficients or more.
-   @ref CALIB_FIX_S1_S2_S3_S4 The thin prism distortion coefficients are not changed during
the optimization. If @ref CALIB_USE_INTRINSIC_GUESS is set, the coefficient from the
supplied distCoeffs matrix is used. Otherwise, it is set to 0.
-   @ref CALIB_TILTED_MODEL Coefficients tauX and tauY are enabled. To provide the
backward compatibility, this extra flag should be explicitly specified to make the
calibration function use the tilted sensor model and return 14 coefficients.
-   @ref CALIB_FIX_TAUX_TAUY The coefficients of the tilted sensor model are not changed during
the optimization. If @ref CALIB_USE_INTRINSIC_GUESS is set, the coefficient from the
supplied distCoeffs matrix is used. Otherwise, it is set to 0.
@param criteria Termination criteria for the iterative optimization algorithm.

@return the overall RMS re-projection error.

The function estimates the intrinsic camera parameters and extrinsic parameters for each of the
views. The algorithm is based on @cite Zhang2000 and @cite BouguetMCT . The coordinates of 3D object
points and their corresponding 2D projections in each view must be specified. That may be achieved
by using an object with known geometry and easily detectable feature points. Such an object is
called a calibration rig or calibration pattern, and OpenCV has built-in support for a chessboard as
a calibration rig (see @ref findChessboardCorners). Currently, initialization of intrinsic
parameters (when @ref CALIB_USE_INTRINSIC_GUESS is not set) is only implemented for planar calibration
patterns (where Z-coordinates of the object points must be all zeros). 3D calibration rigs can also
be used as long as initial cameraMatrix is provided.

The algorithm performs the following steps:

-   Compute the initial intrinsic parameters (the option only available for planar calibration
patterns) or read them from the input parameters. The distortion coefficients are all set to
zeros initially unless some of CALIB_FIX_K? are specified.

-   Estimate the initial camera pose as if the intrinsic parameters have been already known. This is
done using @ref solvePnP .

-   Run the global Levenberg-Marquardt optimization algorithm to minimize the reprojection error,
that is, the total sum of squared distances between the observed feature points imagePoints and
the projected (using the current estimates for camera parameters and the poses) object points
objectPoints. See @ref projectPoints for details.

@note
If you use a non-square (i.e. non-N-by-N) grid and @ref findChessboardCorners for calibration,
and @ref calibrateCamera returns bad values (zero distortion coefficients, \f$c_x\f$ and
\f$c_y\f$ very far from the image center, and/or large differences between \f$f_x\f$ and
\f$f_y\f$ (ratios of 10:1 or more)), then you are probably using patternSize=cvSize(rows,cols)
instead of using patternSize=cvSize(cols,rows) in @ref findChessboardCorners.

@sa
calibrateCameraRO, findChessboardCorners, solvePnP, initCameraMatrix2D, stereoCalibrate,
undistort
```

<a id="sym-702260"></a>

## cv::calibrateCamera

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1606 · prototype

```
CV_EXPORTS_W double cv::calibrateCamera(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,Size imageSize,InputOutputArray cameraMatrix,InputOutputArray distCoeffs,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,DBL_EPSILON))
```

Комментарий исходника

```
@overload
```

<a id="sym-702261"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1670 · prototype

```
cv::CV_EXPORTS_AS(calibrateCameraROExtended)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Finds the camera intrinsic and extrinsic parameters from several views of a calibration pattern.

This function is an extension of #calibrateCamera with the method of releasing object which was
proposed in @cite strobl2011iccv. In many common cases with inaccurate, unmeasured, roughly planar
targets (calibration plates), this method can dramatically improve the precision of the estimated
camera parameters. Both the object-releasing method and standard method are supported by this
function. Use the parameter **iFixedPoint** for method selection. In the internal implementation,
#calibrateCamera is a wrapper for this function.

@param objectPoints Vector of vectors of calibration pattern points in the calibration pattern
coordinate space. See #calibrateCamera for details. If the method of releasing object to be used,
the identical calibration board must be used in each view and it must be fully visible, and all
objectPoints[i] must be the same and all points should be roughly close to a plane. **The calibration
target has to be rigid, or at least static if the camera (rather than the calibration target) is
shifted for grabbing images.**
@param imagePoints Vector of vectors of the projections of calibration pattern points. See
#calibrateCamera for details.
@param imageSize Size of the image used only to initialize the intrinsic camera matrix.
@param iFixedPoint The index of the 3D object point in objectPoints[0] to be fixed. It also acts as
a switch for calibration method selection. If object-releasing method to be used, pass in the
parameter in the range of [1, objectPoints[0].size()-2], otherwise a value out of this range will
make standard calibration method selected. Usually the top-right corner point of the calibration
board grid is recommended to be fixed when object-releasing method being utilized. According to
\cite strobl2011iccv, two other points are also fixed. In this implementation, objectPoints[0].front
and objectPoints[0].back.z are used. With object-releasing method, accurate rvecs, tvecs and
newObjPoints are only possible if coordinates of these three fixed points are accurate enough.
@param cameraMatrix Output 3x3 floating-point camera matrix. See #calibrateCamera for details.
@param distCoeffs Output vector of distortion coefficients. See #calibrateCamera for details.
@param rvecs Output vector of rotation vectors estimated for each pattern view. See #calibrateCamera
for details.
@param tvecs Output vector of translation vectors estimated for each pattern view.
@param newObjPoints The updated output vector of calibration pattern points. The coordinates might
be scaled based on three fixed points. The returned coordinates are accurate only if the above
mentioned three fixed points are accurate. If not needed, noArray() can be passed in. This parameter
is ignored with standard calibration method.
@param stdDeviationsIntrinsics Output vector of standard deviations estimated for intrinsic parameters.
See #calibrateCamera for details.
@param stdDeviationsExtrinsics Output vector of standard deviations estimated for extrinsic parameters.
See #calibrateCamera for details.
@param stdDeviationsObjPoints Output vector of standard deviations estimated for refined coordinates
of calibration pattern points. It has the same size and order as objectPoints[0] vector. This
parameter is ignored with standard calibration method.
@param perViewErrors Output vector of the RMS re-projection error estimated for each pattern view.
@param flags Different flags that may be zero or a combination of some predefined values. See
#calibrateCamera for details. If the method of releasing object is used, the calibration time may
be much longer. CALIB_USE_QR or CALIB_USE_LU could be used for faster calibration with potentially
less precise and less stable in some rare cases.
@param criteria Termination criteria for the iterative optimization algorithm.

@return the overall RMS re-projection error.

The function estimates the intrinsic camera parameters and extrinsic parameters for each of the
views. The algorithm is based on @cite Zhang2000, @cite BouguetMCT and @cite strobl2011iccv. See
#calibrateCamera for other detailed explanations.
@sa
calibrateCamera, findChessboardCorners, solvePnP, initCameraMatrix2D, stereoCalibrate, undistort
```

<a id="sym-702262"></a>

## cv::calibrateCameraRO

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1683 · prototype

```
CV_EXPORTS_W double cv::calibrateCameraRO(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,Size imageSize,int iFixedPoint,InputOutputArray cameraMatrix,InputOutputArray distCoeffs,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,OutputArray newObjPoints,int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,DBL_EPSILON))
```

Комментарий исходника

```
@overload
```

<a id="sym-702263"></a>

## cv::calibrationMatrixValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1711 · prototype

```
CV_EXPORTS_W void cv::calibrationMatrixValues(InputArray cameraMatrix,Size imageSize,double apertureWidth,double apertureHeight,CV_OUT double & fovx,CV_OUT double & fovy,CV_OUT double & focalLength,CV_OUT Point2d & principalPoint,CV_OUT double & aspectRatio)
```

Комментарий исходника

```
@brief Computes useful camera characteristics from the camera intrinsic matrix.

@param cameraMatrix Input camera intrinsic matrix that can be estimated by #calibrateCamera or
#stereoCalibrate .
@param imageSize Input image size in pixels.
@param apertureWidth Physical width in mm of the sensor.
@param apertureHeight Physical height in mm of the sensor.
@param fovx Output field of view in degrees along the horizontal sensor axis.
@param fovy Output field of view in degrees along the vertical sensor axis.
@param focalLength Focal length of the lens in mm.
@param principalPoint Principal point in mm.
@param aspectRatio \f$f_y/f_x\f$

The function computes various useful camera characteristics from the previously estimated camera
matrix.

@note
Do keep in mind that the unity measure 'mm' stands for whatever unit of measure one chooses for
the chessboard pitch (it can thus be any value).
```

<a id="sym-702264"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1839 · prototype

```
cv::CV_EXPORTS_AS(stereoCalibrateExtended)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Calibrates a stereo camera set up. This function finds the intrinsic parameters
for each of the two cameras and the extrinsic parameters between the two cameras.

@param objectPoints Vector of vectors of the calibration pattern points. The same structure as
in @ref calibrateCamera. For each pattern view, both cameras need to see the same object
points. Therefore, objectPoints.size(), imagePoints1.size(), and imagePoints2.size() need to be
equal as well as objectPoints[i].size(), imagePoints1[i].size(), and imagePoints2[i].size() need to
be equal for each i.
@param imagePoints1 Vector of vectors of the projections of the calibration pattern points,
observed by the first camera. The same structure as in @ref calibrateCamera.
@param imagePoints2 Vector of vectors of the projections of the calibration pattern points,
observed by the second camera. The same structure as in @ref calibrateCamera.
@param cameraMatrix1 Input/output camera intrinsic matrix for the first camera, the same as in
@ref calibrateCamera. Furthermore, for the stereo case, additional flags may be used, see below.
@param distCoeffs1 Input/output vector of distortion coefficients, the same as in
@ref calibrateCamera.
@param cameraMatrix2 Input/output second camera intrinsic matrix for the second camera. See description for
cameraMatrix1.
@param distCoeffs2 Input/output lens distortion coefficients for the second camera. See
description for distCoeffs1.
@param imageSize Size of the image used only to initialize the camera intrinsic matrices.
@param R Output rotation matrix. Together with the translation vector T, this matrix brings
points given in the first camera's coordinate system to points in the second camera's
coordinate system. In more technical terms, the tuple of R and T performs a change of basis
from the first camera's coordinate system to the second camera's coordinate system. Due to its
duality, this tuple is equivalent to the position of the first camera with respect to the
second camera coordinate system.
@param T Output translation vector, see description above.
@param E Output essential matrix.
@param F Output fundamental matrix.
@param perViewErrors Output vector of the RMS re-projection error estimated for each pattern view.
@param flags Different flags that may be zero or a combination of the following values:
-   @ref CALIB_FIX_INTRINSIC Fix cameraMatrix? and distCoeffs? so that only R, T, E, and F
matrices are estimated.
-   @ref CALIB_USE_INTRINSIC_GUESS Optimize some or all of the intrinsic parameters
according to the specified flags. Initial values are provided by the user.
-   @ref CALIB_USE_EXTRINSIC_GUESS R and T contain valid initial values that are optimized further.
Otherwise R and T are initialized to the median value of the pattern views (each dimension separately).
-   @ref CALIB_FIX_PRINCIPAL_POINT Fix the principal points during the optimization.
-   @ref CALIB_FIX_FOCAL_LENGTH Fix \f$f^{(j)}_x\f$ and \f$f^{(j)}_y\f$ .
-   @ref CALIB_FIX_ASPECT_RATIO Optimize \f$f^{(j)}_y\f$ . Fix the ratio \f$f^{(j)}_x/f^{(j)}_y\f$
.
-   @ref CALIB_SAME_FOCAL_LENGTH Enforce \f$f^{(0)}_x=f^{(1)}_x\f$ and \f$f^{(0)}_y=f^{(1)}_y\f$ .
-   @ref CALIB_ZERO_TANGENT_DIST Set tangential distortion coefficients for each camera to
zeros and fix there.
-   @ref CALIB_FIX_K1,..., @ref CALIB_FIX_K6 Do not change the corresponding radial
distortion coefficient during the optimization. If @ref CALIB_USE_INTRINSIC_GUESS is set,
the coefficient from the supplied distCoeffs matrix is used. Otherwise, it is set to 0.
-   @ref CALIB_RATIONAL_MODEL Enable coefficients k4, k5, and k6. To provide the backward
compatibility, this extra flag should be explicitly specified to make the calibration
function use the rational model and return 8 coefficients. If the flag is not set, the
function computes and returns only 5 distortion coefficients.
-   @ref CALIB_THIN_PRISM_MODEL Coefficients s1, s2, s3 and s4 are enabled. To provide the
backward compatibility, this extra flag should be explicitly specified to make the
calibration function use the thin prism model and return 12 coefficients. If the flag is not
set, the function computes and returns only 5 distortion coefficients.
-   @ref CALIB_FIX_S1_S2_S3_S4 The thin prism distortion coefficients are not changed during
the optimization. If @ref CALIB_USE_INTRINSIC_GUESS is set, the coefficient from the
supplied distCoeffs matrix is used. Otherwise, it is set to 0.
-   @ref CALIB_TILTED_MODEL Coefficients tauX and tauY are enabled. To provide the
backward compatibility, this extra flag should be explicitly specified to make the
calibration function use the tilted sensor model and return 14 coefficients. If the flag is not
set, the function computes and returns only 5 distortion coefficients.
-   @ref CALIB_FIX_TAUX_TAUY The coefficients of the tilted sensor model are not changed during
the optimization. If @ref CALIB_USE_INTRINSIC_GUESS is set, the coefficient from the
supplied distCoeffs matrix is used. Otherwise, it is set to 0.
@param criteria Termination criteria for the iterative optimization algorithm.

The function estimates the transformation between two cameras making a stereo pair. If one computes
the poses of an object relative to the first camera and to the second camera,
( \f$R_1\f$,\f$T_1\f$ ) and (\f$R_2\f$,\f$T_2\f$), respectively, for a stereo camera where the
relative position and orientation between the two cameras are fixed, then those poses definitely
relate to each other. This means, if the relative position and orientation (\f$R\f$,\f$T\f$) of the
two cameras is known, it is possible to compute (\f$R_2\f$,\f$T_2\f$) when (\f$R_1\f$,\f$T_1\f$) is
given. This is what the described function does. It computes (\f$R\f$,\f$T\f$) such that:

\f[R_2=R R_1\f]
\f[T_2=R T_1 + T.\f]

Therefore, one can compute the coordinate representation of a 3D point for the second camera's
coordinate system when given the point's coordinate representation in the first camera's coordinate
system:

\f[\begin{bmatrix}
X_2 \\
Y_2 \\
Z_2 \\
1
\end{bmatrix} = \begin{bmatrix}
R & T \\
0 & 1
\end{bmatrix} \begin{bmatrix}
X_1 \\
Y_1 \\
Z_1 \\
1
\end{bmatrix}.\f]


Optionally, it computes the essential matrix E:

\f[E= \vecthreethree{0}{-T_2}{T_1}{T_2}{0}{-T_0}{-T_1}{T_0}{0} R\f]

where \f$T_i\f$ are components of the translation vector \f$T\f$ : \f$T=[T_0, T_1, T_2]^T\f$ .
And the function can also compute the fundamental matrix F:

\f[F = cameraMatrix2^{-T}\cdot E \cdot cameraMatrix1^{-1}\f]

Besides the stereo-related information, the function can also perform a full calibration of each of
the two cameras. However, due to the high dimensionality of the parameter space and noise in the
input data, the function can diverge from the correct solution. If the intrinsic parameters can be
estimated with high accuracy for each of the cameras individually (for example, using
#calibrateCamera ), you are recommended to do so and then pass @ref CALIB_FIX_INTRINSIC flag to the
function along with the computed intrinsic parameters. Otherwise, if all the parameters are
estimated at once, it makes sense to restrict some parameters, for example, pass
@ref CALIB_SAME_FOCAL_LENGTH and @ref CALIB_ZERO_TANGENT_DIST flags, which is usually a
reasonable assumption.

Similarly to #calibrateCamera, the function minimizes the total re-projection error for all the
points in all the available views from both cameras. The function returns the final value of the
re-projection error.
```

<a id="sym-702265"></a>

## cv::stereoCalibrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1848 · prototype

```
CV_EXPORTS_W double cv::stereoCalibrate(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints1,InputArrayOfArrays imagePoints2,InputOutputArray cameraMatrix1,InputOutputArray distCoeffs1,InputOutputArray cameraMatrix2,InputOutputArray distCoeffs2,Size imageSize,OutputArray R,OutputArray T,OutputArray E,OutputArray F,int flags=CALIB_FIX_INTRINSIC,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,1e-6))
```

Комментарий исходника

```
@overload
```

<a id="sym-702266"></a>

## cv::stereoRectify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1961 · prototype

```
CV_EXPORTS_W void cv::stereoRectify(InputArray cameraMatrix1,InputArray distCoeffs1,InputArray cameraMatrix2,InputArray distCoeffs2,Size imageSize,InputArray R,InputArray T,OutputArray R1,OutputArray R2,OutputArray P1,OutputArray P2,OutputArray Q,int flags=CALIB_ZERO_DISPARITY,double alpha=-1,Size newImageSize=Size (),CV_OUT Rect * validPixROI1=0,CV_OUT Rect * validPixROI2=0)
```

Комментарий исходника

```
@brief Computes rectification transforms for each head of a calibrated stereo camera.

@param cameraMatrix1 First camera intrinsic matrix.
@param distCoeffs1 First camera distortion parameters.
@param cameraMatrix2 Second camera intrinsic matrix.
@param distCoeffs2 Second camera distortion parameters.
@param imageSize Size of the image used for stereo calibration.
@param R Rotation matrix from the coordinate system of the first camera to the second camera,
see @ref stereoCalibrate.
@param T Translation vector from the coordinate system of the first camera to the second camera,
see @ref stereoCalibrate.
@param R1 Output 3x3 rectification transform (rotation matrix) for the first camera. This matrix
brings points given in the unrectified first camera's coordinate system to points in the rectified
first camera's coordinate system. In more technical terms, it performs a change of basis from the
unrectified first camera's coordinate system to the rectified first camera's coordinate system.
@param R2 Output 3x3 rectification transform (rotation matrix) for the second camera. This matrix
brings points given in the unrectified second camera's coordinate system to points in the rectified
second camera's coordinate system. In more technical terms, it performs a change of basis from the
unrectified second camera's coordinate system to the rectified second camera's coordinate system.
@param P1 Output 3x4 projection matrix in the new (rectified) coordinate systems for the first
camera, i.e. it projects points given in the rectified first camera coordinate system into the
rectified first camera's image.
@param P2 Output 3x4 projection matrix in the new (rectified) coordinate systems for the second
camera, i.e. it projects points given in the rectified first camera coordinate system into the
rectified second camera's image.
@param Q Output \f$4 \times 4\f$ disparity-to-depth mapping matrix (see @ref reprojectImageTo3D).
@param flags Operation flags that may be zero or @ref CALIB_ZERO_DISPARITY . If the flag is set,
the function makes the principal points of each camera have the same pixel coordinates in the
rectified views. And if the flag is not set, the function may still shift the images in the
horizontal or vertical direction (depending on the orientation of epipolar lines) to maximize the
useful image area.
@param alpha Free scaling parameter. If it is -1 or absent, the function performs the default
scaling. Otherwise, the parameter should be between 0 and 1. alpha=0 means that the rectified
images are zoomed and shifted so that only valid pixels are visible (no black areas after
rectification). alpha=1 means that the rectified image is decimated and shifted so that all the
pixels from the original images from the cameras are retained in the rectified images (no source
image pixels are lost). Any intermediate value yields an intermediate result between
those two extreme cases.
@param newImageSize New image resolution after rectification. The same size should be passed to
#initUndistortRectifyMap (see the stereo_calib.cpp sample in OpenCV samples directory). When (0,0)
is passed (default), it is set to the original imageSize . Setting it to a larger value can help you
preserve details in the original image, especially when there is a big radial distortion.
@param validPixROI1 Optional output rectangles inside the rectified images where all the pixels
are valid. If alpha=0 , the ROIs cover the whole images. Otherwise, they are likely to be smaller
(see the picture below).
@param validPixROI2 Optional output rectangles inside the rectified images where all the pixels
are valid. If alpha=0 , the ROIs cover the whole images. Otherwise, they are likely to be smaller
(see the picture below).

The function computes the rotation matrices for each camera that (virtually) make both camera image
planes the same plane. Consequently, this makes all the epipolar lines parallel and thus simplifies
the dense stereo correspondence problem. The function takes the matrices computed by #stereoCalibrate
as input. As output, it provides two rotation matrices and also two projection matrices in the new
coordinates. The function distinguishes the following two cases:

-   **Horizontal stereo**: the first and the second camera views are shifted relative to each other
mainly along the x-axis (with possible small vertical shift). In the rectified images, the
corresponding epipolar lines in the left and right cameras are horizontal and have the same
y-coordinate. P1 and P2 look like:

\f[\texttt{P1} = \begin{bmatrix}
f & 0 & cx_1 & 0 \\
0 & f & cy & 0 \\
0 & 0 & 1 & 0
\end{bmatrix}\f]

\f[\texttt{P2} = \begin{bmatrix}
f & 0 & cx_2 & T_x*f \\
0 & f & cy & 0 \\
0 & 0 & 1 & 0
\end{bmatrix} ,\f]

where \f$T_x\f$ is a horizontal shift between the cameras and \f$cx_1=cx_2\f$ if
@ref CALIB_ZERO_DISPARITY is set.

-   **Vertical stereo**: the first and the second camera views are shifted relative to each other
mainly in the vertical direction (and probably a bit in the horizontal direction too). The epipolar
lines in the rectified images are vertical and have the same x-coordinate. P1 and P2 look like:

\f[\texttt{P1} = \begin{bmatrix}
f & 0 & cx & 0 \\
0 & f & cy_1 & 0 \\
0 & 0 & 1 & 0
\end{bmatrix}\f]

\f[\texttt{P2} = \begin{bmatrix}
f & 0 & cx & 0 \\
0 & f & cy_2 & T_y*f \\
0 & 0 & 1 & 0
\end{bmatrix},\f]

where \f$T_y\f$ is a vertical shift between the cameras and \f$cy_1=cy_2\f$ if
@ref CALIB_ZERO_DISPARITY is set.

As you can see, the first three columns of P1 and P2 will effectively be the new "rectified" camera
matrices. The matrices, together with R1 and R2 , can then be passed to #initUndistortRectifyMap to
initialize the rectification map for each camera.

See below the screenshot from the stereo_calib.cpp sample. Some red horizontal lines pass through
the corresponding image regions. This means that the images are well rectified, which is what most
stereo correspondence algorithms rely on. The green rectangles are roi1 and roi2 . You see that
their interiors are all valid pixels.

![image](pics/stereo_undistort.jpg)
```

<a id="sym-702267"></a>

## cv::stereoRectifyUncalibrated

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 1999 · prototype

```
CV_EXPORTS_W bool cv::stereoRectifyUncalibrated(InputArray points1,InputArray points2,InputArray F,Size imgSize,OutputArray H1,OutputArray H2,double threshold=5)
```

Комментарий исходника

```
@brief Computes a rectification transform for an uncalibrated stereo camera.

@param points1 Array of feature points in the first image.
@param points2 The corresponding points in the second image. The same formats as in
#findFundamentalMat are supported.
@param F Input fundamental matrix. It can be computed from the same set of point pairs using
#findFundamentalMat .
@param imgSize Size of the image.
@param H1 Output rectification homography matrix for the first image.
@param H2 Output rectification homography matrix for the second image.
@param threshold Optional threshold used to filter out the outliers. If the parameter is greater
than zero, all the point pairs that do not comply with the epipolar geometry (that is, the points
for which \f$|\texttt{points2[i]}^T*\texttt{F}*\texttt{points1[i]}|>\texttt{threshold}\f$ ) are
rejected prior to computing the homographies. Otherwise, all the points are considered inliers.

The function computes the rectification transformations without knowing intrinsic parameters of the
cameras and their relative position in the space, which explains the suffix "uncalibrated". Another
related difference from #stereoRectify is that the function outputs not the rectification
transformations in the object (3D) space, but the planar perspective transformations encoded by the
homography matrices H1 and H2 . The function implements the algorithm @cite Hartley99 .

@note
While the algorithm does not need to know the intrinsic parameters of the cameras, it heavily
depends on the epipolar geometry. Therefore, if the camera lenses have a significant distortion,
it would be better to correct it before computing the fundamental matrix and calling this
function. For example, distortion coefficients can be estimated for each head of stereo camera
separately by using #calibrateCamera . Then, the images can be corrected using #undistort , or
just the point coordinates can be corrected with #undistortPoints .
```

<a id="sym-702268"></a>

## cv::rectify3Collinear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2005 · prototype

```
CV_EXPORTS_W float cv::rectify3Collinear(InputArray cameraMatrix1,InputArray distCoeffs1,InputArray cameraMatrix2,InputArray distCoeffs2,InputArray cameraMatrix3,InputArray distCoeffs3,InputArrayOfArrays imgpt1,InputArrayOfArrays imgpt3,Size imageSize,InputArray R12,InputArray T12,InputArray R13,InputArray T13,OutputArray R1,OutputArray R2,OutputArray R3,OutputArray P1,OutputArray P2,OutputArray P3,OutputArray Q,double alpha,Size newImgSize,CV_OUT Rect * roi1,CV_OUT Rect * roi2,int flags)
```

Комментарий исходника

```
! computes the rectification transformations for 3-head camera, where all the heads are on the same line.
```

<a id="sym-702269"></a>

## cv::getOptimalNewCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2042 · prototype

```
CV_EXPORTS_W Mat cv::getOptimalNewCameraMatrix(InputArray cameraMatrix,InputArray distCoeffs,Size imageSize,double alpha,Size newImgSize=Size (),CV_OUT Rect * validPixROI=0,bool centerPrincipalPoint=false)
```

Комментарий исходника

```
@brief Returns the new camera intrinsic matrix based on the free scaling parameter.

@param cameraMatrix Input camera intrinsic matrix.
@param distCoeffs Input vector of distortion coefficients
\f$\distcoeffs\f$. If the vector is NULL/empty, the zero distortion coefficients are
assumed.
@param imageSize Original image size.
@param alpha Free scaling parameter between 0 (when all the pixels in the undistorted image are
valid) and 1 (when all the source image pixels are retained in the undistorted image). See
#stereoRectify for details.
@param newImgSize Image size after rectification. By default, it is set to imageSize .
@param validPixROI Optional output rectangle that outlines all-good-pixels region in the
undistorted image. See roi1, roi2 description in #stereoRectify .
@param centerPrincipalPoint Optional flag that indicates whether in the new camera intrinsic matrix the
principal point should be at the image center or not. By default, the principal point is chosen to
best fit a subset of the source image (determined by alpha) to the corrected image.
@return new_camera_matrix Output new camera intrinsic matrix.

The function computes and returns the optimal new camera intrinsic matrix based on the free scaling parameter.
By varying this parameter, you may retrieve only sensible pixels alpha=0 , keep all the original
image pixels if there is valuable information in the corners alpha=1 , or get something in between.
When alpha\>0 , the undistorted result is likely to have some black pixels corresponding to
"virtual" pixels outside of the captured distorted image. The original camera intrinsic matrix, distortion
coefficients, the computed new camera intrinsic matrix, and newImageSize should be passed to
#initUndistortRectifyMap to produce the maps for #remap .
```

<a id="sym-702270"></a>

## cv::calibrateHandEye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2193 · prototype

```
CV_EXPORTS_W void cv::calibrateHandEye(InputArrayOfArrays R_gripper2base,InputArrayOfArrays t_gripper2base,InputArrayOfArrays R_target2cam,InputArrayOfArrays t_target2cam,OutputArray R_cam2gripper,OutputArray t_cam2gripper,HandEyeCalibrationMethod method=CALIB_HAND_EYE_TSAI)
```

Комментарий исходника

```
@brief Computes Hand-Eye calibration: \f$_{}^{g}\textrm{T}_c\f$

@param[in] R_gripper2base Rotation part extracted from the homogeneous matrix that transforms a point
expressed in the gripper frame to the robot base frame (\f$_{}^{b}\textrm{T}_g\f$).
This is a vector (`vector<Mat>`) that contains the rotation, `(3x3)` rotation matrices or `(3x1)` rotation vectors,
for all the transformations from gripper frame to robot base frame.
@param[in] t_gripper2base Translation part extracted from the homogeneous matrix that transforms a point
expressed in the gripper frame to the robot base frame (\f$_{}^{b}\textrm{T}_g\f$).
This is a vector (`vector<Mat>`) that contains the `(3x1)` translation vectors for all the transformations
from gripper frame to robot base frame.
@param[in] R_target2cam Rotation part extracted from the homogeneous matrix that transforms a point
expressed in the target frame to the camera frame (\f$_{}^{c}\textrm{T}_t\f$).
This is a vector (`vector<Mat>`) that contains the rotation, `(3x3)` rotation matrices or `(3x1)` rotation vectors,
for all the transformations from calibration target frame to camera frame.
@param[in] t_target2cam Rotation part extracted from the homogeneous matrix that transforms a point
expressed in the target frame to the camera frame (\f$_{}^{c}\textrm{T}_t\f$).
This is a vector (`vector<Mat>`) that contains the `(3x1)` translation vectors for all the transformations
from calibration target frame to camera frame.
@param[out] R_cam2gripper Estimated `(3x3)` rotation part extracted from the homogeneous matrix that transforms a point
expressed in the camera frame to the gripper frame (\f$_{}^{g}\textrm{T}_c\f$).
@param[out] t_cam2gripper Estimated `(3x1)` translation part extracted from the homogeneous matrix that transforms a point
expressed in the camera frame to the gripper frame (\f$_{}^{g}\textrm{T}_c\f$).
@param[in] method One of the implemented Hand-Eye calibration method, see cv::HandEyeCalibrationMethod

The function performs the Hand-Eye calibration using various methods. One approach consists in estimating the
rotation then the translation (separable solutions) and the following methods are implemented:
- R. Tsai, R. Lenz A New Technique for Fully Autonomous and Efficient 3D Robotics Hand/EyeCalibration \cite Tsai89
- F. Park, B. Martin Robot Sensor Calibration: Solving AX = XB on the Euclidean Group \cite Park94
- R. Horaud, F. Dornaika Hand-Eye Calibration \cite Horaud95

Another approach consists in estimating simultaneously the rotation and the translation (simultaneous solutions),
with the following implemented methods:
- N. Andreff, R. Horaud, B. Espiau On-line Hand-Eye Calibration \cite Andreff99
- K. Daniilidis Hand-Eye Calibration Using Dual Quaternions \cite Daniilidis98

The following picture describes the Hand-Eye calibration problem where the transformation between a camera ("eye")
mounted on a robot gripper ("hand") has to be estimated. This configuration is called eye-in-hand.

The eye-to-hand configuration consists in a static camera observing a calibration pattern mounted on the robot
end-effector. The transformation from the camera to the robot base frame can then be estimated by inputting
the suitable transformations to the function, see below.

![](pics/hand-eye_figure.png)

The calibration procedure is the following:
- a static calibration pattern is used to estimate the transformation between the target frame
and the camera frame
- the robot gripper is moved in order to acquire several poses
- for each pose, the homogeneous transformation between the gripper frame and the robot base frame is recorded using for
instance the robot kinematics
\f[
\begin{bmatrix}
X_b\\
Y_b\\
Z_b\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{b}\textrm{R}_g & _{}^{b}\textrm{t}_g \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_g\\
Y_g\\
Z_g\\
1
\end{bmatrix}
\f]
- for each pose, the homogeneous transformation between the calibration target frame and the camera frame is recorded using
for instance a pose estimation method (PnP) from 2D-3D point correspondences
\f[
\begin{bmatrix}
X_c\\
Y_c\\
Z_c\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{c}\textrm{R}_t & _{}^{c}\textrm{t}_t \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_t\\
Y_t\\
Z_t\\
1
\end{bmatrix}
\f]

The Hand-Eye calibration procedure returns the following homogeneous transformation
\f[
\begin{bmatrix}
X_g\\
Y_g\\
Z_g\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{g}\textrm{R}_c & _{}^{g}\textrm{t}_c \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_c\\
Y_c\\
Z_c\\
1
\end{bmatrix}
\f]

This problem is also known as solving the \f$\mathbf{A}\mathbf{X}=\mathbf{X}\mathbf{B}\f$ equation:
- for an eye-in-hand configuration
\f[
\begin{align*}
^{b}{\textrm{T}_g}^{(1)} \hspace{0.2em} ^{g}\textrm{T}_c \hspace{0.2em} ^{c}{\textrm{T}_t}^{(1)} &=
\hspace{0.1em} ^{b}{\textrm{T}_g}^{(2)} \hspace{0.2em} ^{g}\textrm{T}_c \hspace{0.2em} ^{c}{\textrm{T}_t}^{(2)} \\

(^{b}{\textrm{T}_g}^{(2)})^{-1} \hspace{0.2em} ^{b}{\textrm{T}_g}^{(1)} \hspace{0.2em} ^{g}\textrm{T}_c &=
\hspace{0.1em} ^{g}\textrm{T}_c \hspace{0.2em} ^{c}{\textrm{T}_t}^{(2)} (^{c}{\textrm{T}_t}^{(1)})^{-1} \\

\textrm{A}_i \textrm{X} &= \textrm{X} \textrm{B}_i \\
\end{align*}
\f]

- for an eye-to-hand configuration
\f[
\begin{align*}
^{g}{\textrm{T}_b}^{(1)} \hspace{0.2em} ^{b}\textrm{T}_c \hspace{0.2em} ^{c}{\textrm{T}_t}^{(1)} &=
\hspace{0.1em} ^{g}{\textrm{T}_b}^{(2)} \hspace{0.2em} ^{b}\textrm{T}_c \hspace{0.2em} ^{c}{\textrm{T}_t}^{(2)} \\

(^{g}{\textrm{T}_b}^{(2)})^{-1} \hspace{0.2em} ^{g}{\textrm{T}_b}^{(1)} \hspace{0.2em} ^{b}\textrm{T}_c &=
\hspace{0.1em} ^{b}\textrm{T}_c \hspace{0.2em} ^{c}{\textrm{T}_t}^{(2)} (^{c}{\textrm{T}_t}^{(1)})^{-1} \\

\textrm{A}_i \textrm{X} &= \textrm{X} \textrm{B}_i \\
\end{align*}
\f]

\note
Additional information can be found on this [website](http://campar.in.tum.de/Chair/HandEyeCalibration).
\note
A minimum of 2 motions with non parallel rotation axes are necessary to determine the hand-eye transformation.
So at least 3 different poses are required, but it is strongly recommended to use many more poses.
```

<a id="sym-702271"></a>

## cv::calibrateRobotWorldHandEye

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2336 · prototype

```
CV_EXPORTS_W void cv::calibrateRobotWorldHandEye(InputArrayOfArrays R_world2cam,InputArrayOfArrays t_world2cam,InputArrayOfArrays R_base2gripper,InputArrayOfArrays t_base2gripper,OutputArray R_base2world,OutputArray t_base2world,OutputArray R_gripper2cam,OutputArray t_gripper2cam,RobotWorldHandEyeCalibrationMethod method=CALIB_ROBOT_WORLD_HAND_EYE_SHAH)
```

Комментарий исходника

```
@brief Computes Robot-World/Hand-Eye calibration: \f$_{}^{w}\textrm{T}_b\f$ and \f$_{}^{c}\textrm{T}_g\f$

@param[in] R_world2cam Rotation part extracted from the homogeneous matrix that transforms a point
expressed in the world frame to the camera frame (\f$_{}^{c}\textrm{T}_w\f$).
This is a vector (`vector<Mat>`) that contains the rotation, `(3x3)` rotation matrices or `(3x1)` rotation vectors,
for all the transformations from world frame to the camera frame.
@param[in] t_world2cam Translation part extracted from the homogeneous matrix that transforms a point
expressed in the world frame to the camera frame (\f$_{}^{c}\textrm{T}_w\f$).
This is a vector (`vector<Mat>`) that contains the `(3x1)` translation vectors for all the transformations
from world frame to the camera frame.
@param[in] R_base2gripper Rotation part extracted from the homogeneous matrix that transforms a point
expressed in the robot base frame to the gripper frame (\f$_{}^{g}\textrm{T}_b\f$).
This is a vector (`vector<Mat>`) that contains the rotation, `(3x3)` rotation matrices or `(3x1)` rotation vectors,
for all the transformations from robot base frame to the gripper frame.
@param[in] t_base2gripper Rotation part extracted from the homogeneous matrix that transforms a point
expressed in the robot base frame to the gripper frame (\f$_{}^{g}\textrm{T}_b\f$).
This is a vector (`vector<Mat>`) that contains the `(3x1)` translation vectors for all the transformations
from robot base frame to the gripper frame.
@param[out] R_base2world Estimated `(3x3)` rotation part extracted from the homogeneous matrix that transforms a point
expressed in the robot base frame to the world frame (\f$_{}^{w}\textrm{T}_b\f$).
@param[out] t_base2world Estimated `(3x1)` translation part extracted from the homogeneous matrix that transforms a point
expressed in the robot base frame to the world frame (\f$_{}^{w}\textrm{T}_b\f$).
@param[out] R_gripper2cam Estimated `(3x3)` rotation part extracted from the homogeneous matrix that transforms a point
expressed in the gripper frame to the camera frame (\f$_{}^{c}\textrm{T}_g\f$).
@param[out] t_gripper2cam Estimated `(3x1)` translation part extracted from the homogeneous matrix that transforms a point
expressed in the gripper frame to the camera frame (\f$_{}^{c}\textrm{T}_g\f$).
@param[in] method One of the implemented Robot-World/Hand-Eye calibration method, see cv::RobotWorldHandEyeCalibrationMethod

The function performs the Robot-World/Hand-Eye calibration using various methods. One approach consists in estimating the
rotation then the translation (separable solutions):
- M. Shah, Solving the robot-world/hand-eye calibration problem using the kronecker product \cite Shah2013SolvingTR

Another approach consists in estimating simultaneously the rotation and the translation (simultaneous solutions),
with the following implemented method:
- A. Li, L. Wang, and D. Wu, Simultaneous robot-world and hand-eye calibration using dual-quaternions and kronecker product \cite Li2010SimultaneousRA

The following picture describes the Robot-World/Hand-Eye calibration problem where the transformations between a robot and a world frame
and between a robot gripper ("hand") and a camera ("eye") mounted at the robot end-effector have to be estimated.

![](pics/robot-world_hand-eye_figure.png)

The calibration procedure is the following:
- a static calibration pattern is used to estimate the transformation between the target frame
and the camera frame
- the robot gripper is moved in order to acquire several poses
- for each pose, the homogeneous transformation between the gripper frame and the robot base frame is recorded using for
instance the robot kinematics
\f[
\begin{bmatrix}
X_g\\
Y_g\\
Z_g\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{g}\textrm{R}_b & _{}^{g}\textrm{t}_b \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_b\\
Y_b\\
Z_b\\
1
\end{bmatrix}
\f]
- for each pose, the homogeneous transformation between the calibration target frame (the world frame) and the camera frame is recorded using
for instance a pose estimation method (PnP) from 2D-3D point correspondences
\f[
\begin{bmatrix}
X_c\\
Y_c\\
Z_c\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{c}\textrm{R}_w & _{}^{c}\textrm{t}_w \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_w\\
Y_w\\
Z_w\\
1
\end{bmatrix}
\f]

The Robot-World/Hand-Eye calibration procedure returns the following homogeneous transformations
\f[
\begin{bmatrix}
X_w\\
Y_w\\
Z_w\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{w}\textrm{R}_b & _{}^{w}\textrm{t}_b \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_b\\
Y_b\\
Z_b\\
1
\end{bmatrix}
\f]
\f[
\begin{bmatrix}
X_c\\
Y_c\\
Z_c\\
1
\end{bmatrix}
=
\begin{bmatrix}
_{}^{c}\textrm{R}_g & _{}^{c}\textrm{t}_g \\
0_{1 \times 3} & 1
\end{bmatrix}
\begin{bmatrix}
X_g\\
Y_g\\
Z_g\\
1
\end{bmatrix}
\f]

This problem is also known as solving the \f$\mathbf{A}\mathbf{X}=\mathbf{Z}\mathbf{B}\f$ equation, with:
- \f$\mathbf{A} \Leftrightarrow \hspace{0.1em} _{}^{c}\textrm{T}_w\f$
- \f$\mathbf{X} \Leftrightarrow \hspace{0.1em} _{}^{w}\textrm{T}_b\f$
- \f$\mathbf{Z} \Leftrightarrow \hspace{0.1em} _{}^{c}\textrm{T}_g\f$
- \f$\mathbf{B} \Leftrightarrow \hspace{0.1em} _{}^{g}\textrm{T}_b\f$

\note
At least 3 measurements are required (input vectors size must be greater or equal to 3).
```

<a id="sym-702272"></a>

## cv::convertPointsToHomogeneous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2350 · prototype

```
CV_EXPORTS_W void cv::convertPointsToHomogeneous(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Converts points from Euclidean to homogeneous space.

@param src Input vector of N-dimensional points.
@param dst Output vector of N+1-dimensional points.

The function converts points from Euclidean to homogeneous space by appending 1's to the tuple of
point coordinates. That is, each point (x1, x2, ..., xn) is converted to (x1, x2, ..., xn, 1).
```

<a id="sym-702273"></a>

## cv::convertPointsFromHomogeneous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2361 · prototype

```
CV_EXPORTS_W void cv::convertPointsFromHomogeneous(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Converts points from homogeneous to Euclidean space.

@param src Input vector of N-dimensional points.
@param dst Output vector of N-1-dimensional points.

The function converts points homogeneous to Euclidean space using perspective projection. That is,
each point (x1, x2, ... x(n-1), xn) is converted to (x1/xn, x2/xn, ..., x(n-1)/xn). When xn=0, the
output point coordinates will be (0,0,0,...).
```

<a id="sym-702274"></a>

## cv::convertPointsHomogeneous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2373 · prototype

```
CV_EXPORTS void cv::convertPointsHomogeneous(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Converts points to/from homogeneous coordinates.

@param src Input array or vector of 2D, 3D, or 4D points.
@param dst Output vector of 2D, 3D, or 4D points.

The function converts 2D or 3D points from/to homogeneous coordinates by calling either
#convertPointsToHomogeneous or #convertPointsFromHomogeneous.

@note The function is obsolete. Use one of the previous two functions instead.
```

<a id="sym-702275"></a>

## cv::findFundamentalMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2426 · prototype

```
CV_EXPORTS_W Mat cv::findFundamentalMat(InputArray points1,InputArray points2,int method,double ransacReprojThreshold,double confidence,int maxIters,OutputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates a fundamental matrix from the corresponding points in two images.

@param points1 Array of N points from the first image. The point coordinates should be
floating-point (single or double precision).
@param points2 Array of the second image points of the same size and format as points1 .
@param method Method for computing a fundamental matrix.
-   @ref FM_7POINT for a 7-point algorithm. \f$N = 7\f$
-   @ref FM_8POINT for an 8-point algorithm. \f$N \ge 8\f$
-   @ref FM_RANSAC for the RANSAC algorithm. \f$N \ge 8\f$
-   @ref FM_LMEDS for the LMedS algorithm. \f$N \ge 8\f$
@param ransacReprojThreshold Parameter used only for RANSAC. It is the maximum distance from a point to an epipolar
line in pixels, beyond which the point is considered an outlier and is not used for computing the
final fundamental matrix. It can be set to something like 1-3, depending on the accuracy of the
point localization, image resolution, and the image noise.
@param confidence Parameter used for the RANSAC and LMedS methods only. It specifies a desirable level
of confidence (probability) that the estimated matrix is correct.
@param[out] mask optional output mask
@param maxIters The maximum number of robust method iterations.

The epipolar geometry is described by the following equation:

\f[[p_2; 1]^T F [p_1; 1] = 0\f]

where \f$F\f$ is a fundamental matrix, \f$p_1\f$ and \f$p_2\f$ are corresponding points in the first and the
second images, respectively.

The function calculates the fundamental matrix using one of four methods listed above and returns
the found fundamental matrix. Normally just one matrix is found. But in case of the 7-point
algorithm, the function may return up to 3 solutions ( \f$9 \times 3\f$ matrix that stores all 3
matrices sequentially).

The calculated fundamental matrix may be passed further to computeCorrespondEpilines that finds the
epipolar lines corresponding to the specified points. It can also be passed to
#stereoRectifyUncalibrated to compute the rectification transformation. :
@code
// Example. Estimation of fundamental matrix using the RANSAC algorithm
int point_count = 100;
vector<Point2f> points1(point_count);
vector<Point2f> points2(point_count);

// initialize the points here ...
for( int i = 0; i < point_count; i++ )
{
points1[i] = ...;
points2[i] = ...;
}

Mat fundamental_matrix =
findFundamentalMat(points1, points2, FM_RANSAC, 3, 0.99);
@endcode
```

<a id="sym-702276"></a>

## cv::findFundamentalMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2431 · prototype

```
CV_EXPORTS_W Mat cv::findFundamentalMat(InputArray points1,InputArray points2,int method=FM_RANSAC,double ransacReprojThreshold=3.,double confidence=0.99,OutputArray mask=noArray ())
```

Комментарий исходника

```
@overload
```

<a id="sym-702277"></a>

## cv::findFundamentalMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2437 · prototype

```
CV_EXPORTS Mat cv::findFundamentalMat(InputArray points1,InputArray points2,OutputArray mask,int method=FM_RANSAC,double ransacReprojThreshold=3.,double confidence=0.99)
```

Комментарий исходника

```
@overload
```

<a id="sym-702278"></a>

## cv::findFundamentalMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2442 · prototype

```
CV_EXPORTS_W Mat cv::findFundamentalMat(InputArray points1,InputArray points2,OutputArray mask,const UsacParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-702279"></a>

## cv::findEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2479 · prototype

```
CV_EXPORTS_W Mat cv::findEssentialMat(InputArray points1,InputArray points2,InputArray cameraMatrix,int method=RANSAC,double prob=0.999,double threshold=1.0,int maxIters=1000,OutputArray mask=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702280"></a>

## cv::findEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2488 · prototype

```
CV_EXPORTS Mat cv::findEssentialMat(InputArray points1,InputArray points2,InputArray cameraMatrix,int method,double prob,double threshold,OutputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-702281"></a>

## cv::findEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2526 · prototype

```
CV_EXPORTS_W Mat cv::findEssentialMat(InputArray points1,InputArray points2,double focal=1.0,Point2d pp=Point2d (0,0),int method=RANSAC,double prob=0.999,double threshold=1.0,int maxIters=1000,OutputArray mask=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702282"></a>

## cv::findEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2536 · prototype

```
CV_EXPORTS Mat cv::findEssentialMat(InputArray points1,InputArray points2,double focal,Point2d pp,int method,double prob,double threshold,OutputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-702283"></a>

## cv::findEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2587 · prototype

```
CV_EXPORTS_W Mat cv::findEssentialMat(InputArray points1,InputArray points2,InputArray cameraMatrix1,InputArray distCoeffs1,InputArray cameraMatrix2,InputArray distCoeffs2,int method=RANSAC,double prob=0.999,double threshold=1.0,OutputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates an essential matrix from the corresponding points in two images from potentially two different cameras.

@param points1 Array of N (N \>= 5) 2D points from the first image. The point coordinates should
be floating-point (single or double precision).
@param points2 Array of the second image points of the same size and format as points1 .
@param cameraMatrix1 Camera matrix \f$K = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$ .
Note that this function assumes that points1 and points2 are feature points from cameras with the
same camera matrix. If this assumption does not hold for your use case, use
#undistortPoints with `P = cv::NoArray()` for both cameras to transform image points
to normalized image coordinates, which are valid for the identity camera matrix. When
passing these coordinates, pass the identity matrix for this parameter.
@param cameraMatrix2 Camera matrix \f$K = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$ .
Note that this function assumes that points1 and points2 are feature points from cameras with the
same camera matrix. If this assumption does not hold for your use case, use
#undistortPoints with `P = cv::NoArray()` for both cameras to transform image points
to normalized image coordinates, which are valid for the identity camera matrix. When
passing these coordinates, pass the identity matrix for this parameter.
@param distCoeffs1 Input vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6[, s_1, s_2, s_3, s_4[, \tau_x, \tau_y]]]])\f$
of 4, 5, 8, 12 or 14 elements. If the vector is NULL/empty, the zero distortion coefficients are assumed.
@param distCoeffs2 Input vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6[, s_1, s_2, s_3, s_4[, \tau_x, \tau_y]]]])\f$
of 4, 5, 8, 12 or 14 elements. If the vector is NULL/empty, the zero distortion coefficients are assumed.
@param method Method for computing an essential matrix.
-   @ref RANSAC for the RANSAC algorithm.
-   @ref LMEDS for the LMedS algorithm.
@param prob Parameter used for the RANSAC or LMedS methods only. It specifies a desirable level of
confidence (probability) that the estimated matrix is correct.
@param threshold Parameter used for RANSAC. It is the maximum distance from a point to an epipolar
line in pixels, beyond which the point is considered an outlier and is not used for computing the
final fundamental matrix. It can be set to something like 1-3, depending on the accuracy of the
point localization, image resolution, and the image noise.
@param mask Output array of N elements, every element of which is set to 0 for outliers and to 1
for the other points. The array is computed only in the RANSAC and LMedS methods.

This function estimates essential matrix based on the five-point algorithm solver in @cite Nister03 .
@cite SteweniusCFS is also a related. The epipolar geometry is described by the following equation:

\f[[p_2; 1]^T K^{-T} E K^{-1} [p_1; 1] = 0\f]

where \f$E\f$ is an essential matrix, \f$p_1\f$ and \f$p_2\f$ are corresponding points in the first and the
second images, respectively. The result of this function may be passed further to
#decomposeEssentialMat or  #recoverPose to recover the relative pose between cameras.
```

<a id="sym-702284"></a>

## cv::findEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2595 · prototype

```
CV_EXPORTS_W Mat cv::findEssentialMat(InputArray points1,InputArray points2,InputArray cameraMatrix1,InputArray cameraMatrix2,InputArray dist_coeff1,InputArray dist_coeff2,OutputArray mask,const UsacParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-702285"></a>

## cv::decomposeEssentialMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2618 · prototype

```
CV_EXPORTS_W void cv::decomposeEssentialMat(InputArray E,OutputArray R1,OutputArray R2,OutputArray t)
```

Комментарий исходника

```
@brief Decompose an essential matrix to possible rotations and translation.

@param E The input essential matrix.
@param R1 One possible rotation matrix.
@param R2 Another possible rotation matrix.
@param t One possible translation.

This function decomposes the essential matrix E using svd decomposition @cite HartleyZ00. In
general, four possible poses exist for the decomposition of E. They are \f$[R_1, t]\f$,
\f$[R_1, -t]\f$, \f$[R_2, t]\f$, \f$[R_2, -t]\f$.

If E gives the epipolar constraint \f$[p_2; 1]^T A^{-T} E A^{-1} [p_1; 1] = 0\f$ between the image
points \f$p_1\f$ in the first image and \f$p_2\f$ in second image, then any of the tuples
\f$[R_1, t]\f$, \f$[R_1, -t]\f$, \f$[R_2, t]\f$, \f$[R_2, -t]\f$ is a change of basis from the first
camera's coordinate system to the second camera's coordinate system. However, by decomposing E, one
can only get the direction of the translation. For this reason, the translation t is returned with
unit length.
```

<a id="sym-702286"></a>

## cv::recoverPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2683 · prototype

```
CV_EXPORTS_W int cv::recoverPose(InputArray points1,InputArray points2,InputArray cameraMatrix1,InputArray distCoeffs1,InputArray cameraMatrix2,InputArray distCoeffs2,OutputArray E,OutputArray R,OutputArray t,int method=cv::RANSAC,double prob=0.999,double threshold=1.0,InputOutputArray mask=noArray ())
```

Комментарий исходника

```
@brief Recovers the relative camera rotation and the translation from corresponding points in two images from two different cameras, using cheirality check. Returns the number of
inliers that pass the check.

@param points1 Array of N 2D points from the first image. The point coordinates should be
floating-point (single or double precision).
@param points2 Array of the second image points of the same size and format as points1 .
@param cameraMatrix1 Input/output camera matrix for the first camera, the same as in
@ref calibrateCamera. Furthermore, for the stereo case, additional flags may be used, see below.
@param distCoeffs1 Input/output vector of distortion coefficients, the same as in
@ref calibrateCamera.
@param cameraMatrix2 Input/output camera matrix for the first camera, the same as in
@ref calibrateCamera. Furthermore, for the stereo case, additional flags may be used, see below.
@param distCoeffs2 Input/output vector of distortion coefficients, the same as in
@ref calibrateCamera.
@param E The output essential matrix.
@param R Output rotation matrix. Together with the translation vector, this matrix makes up a tuple
that performs a change of basis from the first camera's coordinate system to the second camera's
coordinate system. Note that, in general, t can not be used for this tuple, see the parameter
described below.
@param t Output translation vector. This vector is obtained by @ref decomposeEssentialMat and
therefore is only known up to scale, i.e. t is the direction of the translation vector and has unit
length.
@param method Method for computing an essential matrix.
-   @ref RANSAC for the RANSAC algorithm.
-   @ref LMEDS for the LMedS algorithm.
@param prob Parameter used for the RANSAC or LMedS methods only. It specifies a desirable level of
confidence (probability) that the estimated matrix is correct.
@param threshold Parameter used for RANSAC. It is the maximum distance from a point to an epipolar
line in pixels, beyond which the point is considered an outlier and is not used for computing the
final fundamental matrix. It can be set to something like 1-3, depending on the accuracy of the
point localization, image resolution, and the image noise.
@param mask Input/output mask for inliers in points1 and points2. If it is not empty, then it marks
inliers in points1 and points2 for then given essential matrix E. Only these inliers will be used to
recover pose. In the output mask only inliers which pass the cheirality check.

This function decomposes an essential matrix using @ref decomposeEssentialMat and then verifies
possible pose hypotheses by doing cheirality check. The cheirality check means that the
triangulated 3D points should have positive depth. Some details can be found in @cite Nister03.

This function can be used to process the output E and mask from @ref findEssentialMat. In this
scenario, points1 and points2 are the same input for findEssentialMat.:
@code
// Example. Estimation of fundamental matrix using the RANSAC algorithm
int point_count = 100;
vector<Point2f> points1(point_count);
vector<Point2f> points2(point_count);

// initialize the points here ...
for( int i = 0; i < point_count; i++ )
{
points1[i] = ...;
points2[i] = ...;
}

// Input: camera calibration of both cameras, for example using intrinsic chessboard calibration.
Mat cameraMatrix1, distCoeffs1, cameraMatrix2, distCoeffs2;

// Output: Essential matrix, relative rotation and relative translation.
Mat E, R, t, mask;

recoverPose(points1, points2, cameraMatrix1, distCoeffs1, cameraMatrix2, distCoeffs2, E, R, t, mask);
@endcode
```

<a id="sym-702287"></a>

## cv::recoverPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2740 · prototype

```
CV_EXPORTS_W int cv::recoverPose(InputArray E,InputArray points1,InputArray points2,InputArray cameraMatrix,OutputArray R,OutputArray t,InputOutputArray mask=noArray ())
```

Комментарий исходника

```
@brief Recovers the relative camera rotation and the translation from an estimated essential
matrix and the corresponding points in two images, using cheirality check. Returns the number of
inliers that pass the check.

@param E The input essential matrix.
@param points1 Array of N 2D points from the first image. The point coordinates should be
floating-point (single or double precision).
@param points2 Array of the second image points of the same size and format as points1 .
@param cameraMatrix Camera intrinsic matrix \f$\cameramatrix{A}\f$ .
Note that this function assumes that points1 and points2 are feature points from cameras with the
same camera intrinsic matrix.
@param R Output rotation matrix. Together with the translation vector, this matrix makes up a tuple
that performs a change of basis from the first camera's coordinate system to the second camera's
coordinate system. Note that, in general, t can not be used for this tuple, see the parameter
described below.
@param t Output translation vector. This vector is obtained by @ref decomposeEssentialMat and
therefore is only known up to scale, i.e. t is the direction of the translation vector and has unit
length.
@param mask Input/output mask for inliers in points1 and points2. If it is not empty, then it marks
inliers in points1 and points2 for then given essential matrix E. Only these inliers will be used to
recover pose. In the output mask only inliers which pass the cheirality check.

This function decomposes an essential matrix using @ref decomposeEssentialMat and then verifies
possible pose hypotheses by doing cheirality check. The cheirality check means that the
triangulated 3D points should have positive depth. Some details can be found in @cite Nister03.

This function can be used to process the output E and mask from @ref findEssentialMat. In this
scenario, points1 and points2 are the same input for #findEssentialMat :
@code
// Example. Estimation of fundamental matrix using the RANSAC algorithm
int point_count = 100;
vector<Point2f> points1(point_count);
vector<Point2f> points2(point_count);

// initialize the points here ...
for( int i = 0; i < point_count; i++ )
{
points1[i] = ...;
points2[i] = ...;
}

// cametra matrix with both focal lengths = 1, and principal point = (0, 0)
Mat cameraMatrix = Mat::eye(3, 3, CV_64F);

Mat E, R, t, mask;

E = findEssentialMat(points1, points2, cameraMatrix, RANSAC, 0.999, 1.0, mask);
recoverPose(E, points1, points2, cameraMatrix, R, t, mask);
@endcode
```

<a id="sym-702288"></a>

## cv::recoverPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2773 · prototype

```
CV_EXPORTS_W int cv::recoverPose(InputArray E,InputArray points1,InputArray points2,OutputArray R,OutputArray t,double focal=1.0,Point2d pp=Point2d (0,0),InputOutputArray mask=noArray ())
```

Комментарий исходника

```
@overload
@param E The input essential matrix.
@param points1 Array of N 2D points from the first image. The point coordinates should be
floating-point (single or double precision).
@param points2 Array of the second image points of the same size and format as points1 .
@param R Output rotation matrix. Together with the translation vector, this matrix makes up a tuple
that performs a change of basis from the first camera's coordinate system to the second camera's
coordinate system. Note that, in general, t can not be used for this tuple, see the parameter
description below.
@param t Output translation vector. This vector is obtained by @ref decomposeEssentialMat and
therefore is only known up to scale, i.e. t is the direction of the translation vector and has unit
length.
@param focal Focal length of the camera. Note that this function assumes that points1 and points2
are feature points from cameras with same focal length and principal point.
@param pp principal point of the camera.
@param mask Input/output mask for inliers in points1 and points2. If it is not empty, then it marks
inliers in points1 and points2 for then given essential matrix E. Only these inliers will be used to
recover pose. In the output mask only inliers which pass the cheirality check.

This function differs from the one above that it computes camera intrinsic matrix from focal length and
principal point:

\f[A =
\begin{bmatrix}
f & 0 & x_{pp}  \\
0 & f & y_{pp}  \\
0 & 0 & 1
\end{bmatrix}\f]
```

<a id="sym-702289"></a>

## cv::recoverPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2803 · prototype

```
CV_EXPORTS_W int cv::recoverPose(InputArray E,InputArray points1,InputArray points2,InputArray cameraMatrix,OutputArray R,OutputArray t,double distanceThresh,InputOutputArray mask=noArray (),OutputArray triangulatedPoints=noArray ())
```

Комментарий исходника

```
@overload
@param E The input essential matrix.
@param points1 Array of N 2D points from the first image. The point coordinates should be
floating-point (single or double precision).
@param points2 Array of the second image points of the same size and format as points1.
@param cameraMatrix Camera intrinsic matrix \f$\cameramatrix{A}\f$ .
Note that this function assumes that points1 and points2 are feature points from cameras with the
same camera intrinsic matrix.
@param R Output rotation matrix. Together with the translation vector, this matrix makes up a tuple
that performs a change of basis from the first camera's coordinate system to the second camera's
coordinate system. Note that, in general, t can not be used for this tuple, see the parameter
description below.
@param t Output translation vector. This vector is obtained by @ref decomposeEssentialMat and
therefore is only known up to scale, i.e. t is the direction of the translation vector and has unit
length.
@param distanceThresh threshold distance which is used to filter out far away points (i.e. infinite
points).
@param mask Input/output mask for inliers in points1 and points2. If it is not empty, then it marks
inliers in points1 and points2 for then given essential matrix E. Only these inliers will be used to
recover pose. In the output mask only inliers which pass the cheirality check.
@param triangulatedPoints 3D points which were reconstructed by triangulation.

This function differs from the one above that it outputs the triangulated 3D point that are used for
the cheirality check.
```

<a id="sym-702290"></a>

## cv::computeCorrespondEpilines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2830 · prototype

```
CV_EXPORTS_W void cv::computeCorrespondEpilines(InputArray points,int whichImage,InputArray F,OutputArray lines)
```

Комментарий исходника

```
@brief For points in an image of a stereo pair, computes the corresponding epilines in the other image.

@param points Input points. \f$N \times 1\f$ or \f$1 \times N\f$ matrix of type CV_32FC2 or
vector\<Point2f\> .
@param whichImage Index of the image (1 or 2) that contains the points .
@param F Fundamental matrix that can be estimated using #findFundamentalMat or #stereoRectify .
@param lines Output vector of the epipolar lines corresponding to the points in the other image.
Each line \f$ax + by + c=0\f$ is encoded by 3 numbers \f$(a, b, c)\f$ .

For every point in one of the two images of a stereo pair, the function finds the equation of the
corresponding epipolar line in the other image.

From the fundamental matrix definition (see #findFundamentalMat ), line \f$l^{(2)}_i\f$ in the second
image for the point \f$p^{(1)}_i\f$ in the first image (when whichImage=1 ) is computed as:

\f[l^{(2)}_i = F p^{(1)}_i\f]

And vice versa, when whichImage=2, \f$l^{(1)}_i\f$ is computed from \f$p^{(2)}_i\f$ as:

\f[l^{(1)}_i = F^T p^{(2)}_i\f]

Line coefficients are defined up to a scale. They are normalized so that \f$a_i^2+b_i^2=1\f$ .
```

<a id="sym-702291"></a>

## cv::triangulatePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2857 · prototype

```
CV_EXPORTS_W void cv::triangulatePoints(InputArray projMatr1,InputArray projMatr2,InputArray projPoints1,InputArray projPoints2,OutputArray points4D)
```

Комментарий исходника

```
@brief This function reconstructs 3-dimensional points (in homogeneous coordinates) by using
their observations with a stereo camera.

@param projMatr1 3x4 projection matrix of the first camera, i.e. this matrix projects 3D points
given in the world's coordinate system into the first image.
@param projMatr2 3x4 projection matrix of the second camera, i.e. this matrix projects 3D points
given in the world's coordinate system into the second image.
@param projPoints1 2xN array of feature points in the first image. In the case of the c++ version,
it can be also a vector of feature points or two-channel matrix of size 1xN or Nx1.
@param projPoints2 2xN array of corresponding points in the second image. In the case of the c++
version, it can be also a vector of feature points or two-channel matrix of size 1xN or Nx1.
@param points4D 4xN array of reconstructed points in homogeneous coordinates. These points are
returned in the world's coordinate system.

@note
Keep in mind that all input data should be of float type in order for this function to work.

@note
If the projection matrices from @ref stereoRectify are used, then the returned points are
represented in the first camera's rectified coordinate system.

@sa
reprojectImageTo3D
```

<a id="sym-702292"></a>

## cv::correctMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2876 · prototype

```
CV_EXPORTS_W void cv::correctMatches(InputArray F,InputArray points1,InputArray points2,OutputArray newPoints1,OutputArray newPoints2)
```

Комментарий исходника

```
@brief Refines coordinates of corresponding points.

@param F 3x3 fundamental matrix.
@param points1 1xN array containing the first set of points.
@param points2 1xN array containing the second set of points.
@param newPoints1 The optimized points1.
@param newPoints2 The optimized points2.

The function implements the Optimal Triangulation Method (see Multiple View Geometry for details).
For each given point correspondence points1[i] \<-\> points2[i], and a fundamental matrix F, it
computes the corrected correspondences newPoints1[i] \<-\> newPoints2[i] that minimize the geometric
error \f$d(points1[i], newPoints1[i])^2 + d(points2[i],newPoints2[i])^2\f$ (where \f$d(a,b)\f$ is the
geometric distance between points \f$a\f$ and \f$b\f$ ) subject to the epipolar constraint
\f$newPoints2^T * F * newPoints1 = 0\f$ .
```

<a id="sym-702293"></a>

## cv::filterSpeckles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2891 · prototype

```
CV_EXPORTS_W void cv::filterSpeckles(InputOutputArray img,double newVal,int maxSpeckleSize,double maxDiff,InputOutputArray buf=noArray ())
```

Комментарий исходника

```
@brief Filters off small noise blobs (speckles) in the disparity map

@param img The input 16-bit signed disparity image
@param newVal The disparity value used to paint-off the speckles
@param maxSpeckleSize The maximum speckle size to consider it a speckle. Larger blobs are not
affected by the algorithm
@param maxDiff Maximum difference between neighbor disparity pixels to put them into the same
blob. Note that since StereoBM, StereoSGBM and may be other algorithms return a fixed-point
disparity map, where disparity values are multiplied by 16, this scale factor should be taken into
account when specifying this parameter value.
@param buf The optional temporary buffer to avoid memory allocation within the function.
```

<a id="sym-702294"></a>

## cv::getValidDisparityROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2896 · prototype

```
CV_EXPORTS_W Rect cv::getValidDisparityROI(Rect roi1,Rect roi2,int minDisparity,int numberOfDisparities,int blockSize)
```

Комментарий исходника

```
! computes valid disparity ROI from the valid ROIs of the rectified images (that are returned by #stereoRectify)
```

<a id="sym-702295"></a>

## cv::validateDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2901 · prototype

```
CV_EXPORTS_W void cv::validateDisparity(InputOutputArray disparity,InputArray cost,int minDisparity,int numberOfDisparities,int disp12MaxDisp=1)
```

Комментарий исходника

```
! validates disparity using the left-right check. The matrix "cost" should be computed by the stereo correspondence algorithm
```

<a id="sym-702296"></a>

## cv::reprojectImageTo3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2944 · prototype

```
CV_EXPORTS_W void cv::reprojectImageTo3D(InputArray disparity,OutputArray _3dImage,InputArray Q,bool handleMissingValues=false,int ddepth=-1)
```

Комментарий исходника

```
@brief Reprojects a disparity image to 3D space.

@param disparity Input single-channel 8-bit unsigned, 16-bit signed, 32-bit signed or 32-bit
floating-point disparity image. The values of 8-bit / 16-bit signed formats are assumed to have no
fractional bits. If the disparity is 16-bit signed format, as computed by @ref StereoBM or
@ref StereoSGBM and maybe other algorithms, it should be divided by 16 (and scaled to float) before
being used here.
@param _3dImage Output 3-channel floating-point image of the same size as disparity. Each element of
_3dImage(x,y) contains 3D coordinates of the point (x,y) computed from the disparity map. If one
uses Q obtained by @ref stereoRectify, then the returned points are represented in the first
camera's rectified coordinate system.
@param Q \f$4 \times 4\f$ perspective transformation matrix that can be obtained with
@ref stereoRectify.
@param handleMissingValues Indicates, whether the function should handle missing values (i.e.
points where the disparity was not computed). If handleMissingValues=true, then pixels with the
minimal disparity that corresponds to the outliers (see StereoMatcher::compute ) are transformed
to 3D points with a very large Z value (currently set to 10000).
@param ddepth The optional output array depth. If it is -1, the output image will have CV_32F
depth. ddepth can also be set to CV_16S, CV_32S or CV_32F.

The function transforms a single-channel disparity map to a 3-channel image representing a 3D
surface. That is, for each pixel (x,y) and the corresponding disparity d=disparity(x,y) , it
computes:

\f[\begin{bmatrix}
X \\
Y \\
Z \\
W
\end{bmatrix} = Q \begin{bmatrix}
x \\
y \\
\texttt{disparity} (x,y) \\
z
\end{bmatrix}.\f]

@sa
To reproject a sparse set of points {(x,y,d),...} to 3D space, use perspectiveTransform.
```

<a id="sym-702297"></a>

## cv::sampsonDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 2966 · prototype

```
CV_EXPORTS_W double cv::sampsonDistance(InputArray pt1,InputArray pt2,InputArray F)
```

Комментарий исходника

```
@brief Calculates the Sampson Distance between two points.

The function cv::sampsonDistance calculates and returns the first order approximation of the geometric error as:
\f[
sd( \texttt{pt1} , \texttt{pt2} )=
\frac{(\texttt{pt2}^t \cdot \texttt{F} \cdot \texttt{pt1})^2}
{((\texttt{F} \cdot \texttt{pt1})(0))^2 +
((\texttt{F} \cdot \texttt{pt1})(1))^2 +
((\texttt{F}^t \cdot \texttt{pt2})(0))^2 +
((\texttt{F}^t \cdot \texttt{pt2})(1))^2}
\f]
The fundamental matrix may be calculated using the #findFundamentalMat function. See @cite HartleyZ00 11.4.3 for details.
@param pt1 first homogeneous 2d point
@param pt2 second homogeneous 2d point
@param F fundamental matrix
@return The computed Sampson distance.
```

<a id="sym-702298"></a>

## cv::estimateAffine3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3016 · prototype

```
CV_EXPORTS_W int cv::estimateAffine3D(InputArray src,InputArray dst,OutputArray out,OutputArray inliers,double ransacThreshold=3,double confidence=0.99)
```

Комментарий исходника

```
@brief Computes an optimal affine transformation between two 3D point sets.

It computes
\f[
\begin{bmatrix}
x\\
y\\
z\\
\end{bmatrix}
=
\begin{bmatrix}
a_{11} & a_{12} & a_{13}\\
a_{21} & a_{22} & a_{23}\\
a_{31} & a_{32} & a_{33}\\
\end{bmatrix}
\begin{bmatrix}
X\\
Y\\
Z\\
\end{bmatrix}
+
\begin{bmatrix}
b_1\\
b_2\\
b_3\\
\end{bmatrix}
\f]

@param src First input 3D point set containing \f$(X,Y,Z)\f$.
@param dst Second input 3D point set containing \f$(x,y,z)\f$.
@param out Output 3D affine transformation matrix \f$3 \times 4\f$ of the form
\f[
\begin{bmatrix}
a_{11} & a_{12} & a_{13} & b_1\\
a_{21} & a_{22} & a_{23} & b_2\\
a_{31} & a_{32} & a_{33} & b_3\\
\end{bmatrix}
\f]
@param inliers Output vector indicating which points are inliers (1-inlier, 0-outlier).
@param ransacThreshold Maximum reprojection error in the RANSAC algorithm to consider a point as
an inlier.
@param confidence Confidence level, between 0 and 1, for the estimated transformation. Anything
between 0.95 and 0.99 is usually good enough. Values too close to 1 can slow down the estimation
significantly. Values lower than 0.8-0.9 can result in an incorrectly estimated transformation.

The function estimates an optimal 3D affine transformation between two 3D point sets using the
RANSAC algorithm.
```

<a id="sym-702299"></a>

## cv::estimateAffine3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3044 · prototype

```
CV_EXPORTS_W cv::Mat cv::estimateAffine3D(InputArray src,InputArray dst,CV_OUT double * scale=nullptr,bool force_rotation=true)
```

Комментарий исходника

```
@brief Computes an optimal affine transformation between two 3D point sets.

It computes \f$R,s,t\f$ minimizing \f$\sum{i} dst_i - c \cdot R \cdot src_i \f$
where \f$R\f$ is a 3x3 rotation matrix, \f$t\f$ is a 3x1 translation vector and \f$s\f$ is a
scalar size value. This is an implementation of the algorithm by Umeyama \cite umeyama1991least .
The estimated affine transform has a homogeneous scale which is a subclass of affine
transformations with 7 degrees of freedom. The paired point sets need to comprise at least 3
points each.

@param src First input 3D point set.
@param dst Second input 3D point set.
@param scale If null is passed, the scale parameter c will be assumed to be 1.0.
Else the pointed-to variable will be set to the optimal scale.
@param force_rotation If true, the returned rotation will never be a reflection.
This might be unwanted, e.g. when optimizing a transform between a right- and a
left-handed coordinate system.
@return 3D affine transformation matrix \f$3 \times 4\f$ of the form
\f[T =
\begin{bmatrix}
R & t\\
\end{bmatrix}
\f]
```

<a id="sym-702300"></a>

## cv::estimateTranslation3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3090 · prototype

```
CV_EXPORTS_W int cv::estimateTranslation3D(InputArray src,InputArray dst,OutputArray out,OutputArray inliers,double ransacThreshold=3,double confidence=0.99)
```

Комментарий исходника

```
@brief Computes an optimal translation between two 3D point sets.

It computes
\f[
\begin{bmatrix}
x\\
y\\
z\\
\end{bmatrix}
=
\begin{bmatrix}
X\\
Y\\
Z\\
\end{bmatrix}
+
\begin{bmatrix}
b_1\\
b_2\\
b_3\\
\end{bmatrix}
\f]

@param src First input 3D point set containing \f$(X,Y,Z)\f$.
@param dst Second input 3D point set containing \f$(x,y,z)\f$.
@param out Output 3D translation vector \f$3 \times 1\f$ of the form
\f[
\begin{bmatrix}
b_1 \\
b_2 \\
b_3 \\
\end{bmatrix}
\f]
@param inliers Output vector indicating which points are inliers (1-inlier, 0-outlier).
@param ransacThreshold Maximum reprojection error in the RANSAC algorithm to consider a point as
an inlier.
@param confidence Confidence level, between 0 and 1, for the estimated transformation. Anything
between 0.95 and 0.99 is usually good enough. Values too close to 1 can slow down the estimation
significantly. Values lower than 0.8-0.9 can result in an incorrectly estimated transformation.

The function estimates an optimal 3D translation between two 3D point sets using the
RANSAC algorithm.
```

<a id="sym-702301"></a>

## cv::estimateAffine2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3156 · prototype

```
CV_EXPORTS_W cv::Mat cv::estimateAffine2D(InputArray from,InputArray to,OutputArray inliers=noArray (),int method=RANSAC,double ransacReprojThreshold=3,size_t maxIters=2000,double confidence=0.99,size_t refineIters=10)
```

Комментарий исходника

```
@brief Computes an optimal affine transformation between two 2D point sets.

It computes
\f[
\begin{bmatrix}
x\\
y\\
\end{bmatrix}
=
\begin{bmatrix}
a_{11} & a_{12}\\
a_{21} & a_{22}\\
\end{bmatrix}
\begin{bmatrix}
X\\
Y\\
\end{bmatrix}
+
\begin{bmatrix}
b_1\\
b_2\\
\end{bmatrix}
\f]

@param from First input 2D point set containing \f$(X,Y)\f$.
@param to Second input 2D point set containing \f$(x,y)\f$.
@param inliers Output vector indicating which points are inliers (1-inlier, 0-outlier).
@param method Robust method used to compute transformation. The following methods are possible:
-   @ref RANSAC - RANSAC-based robust method
-   @ref LMEDS - Least-Median robust method
RANSAC is the default method.
@param ransacReprojThreshold Maximum reprojection error in the RANSAC algorithm to consider
a point as an inlier. Applies only to RANSAC.
@param maxIters The maximum number of robust method iterations.
@param confidence Confidence level, between 0 and 1, for the estimated transformation. Anything
between 0.95 and 0.99 is usually good enough. Values too close to 1 can slow down the estimation
significantly. Values lower than 0.8-0.9 can result in an incorrectly estimated transformation.
@param refineIters Maximum number of iterations of refining algorithm (Levenberg-Marquardt).
Passing 0 will disable refining, so the output matrix will be output of robust method.

@return Output 2D affine transformation matrix \f$2 \times 3\f$ or empty matrix if transformation
could not be estimated. The returned matrix has the following form:
\f[
\begin{bmatrix}
a_{11} & a_{12} & b_1\\
a_{21} & a_{22} & b_2\\
\end{bmatrix}
\f]

The function estimates an optimal 2D affine transformation between two 2D point sets using the
selected robust algorithm.

The computed transformation is then refined further (using only inliers) with the
Levenberg-Marquardt method to reduce the re-projection error even more.

@note
The RANSAC method can handle practically any ratio of outliers but needs a threshold to
distinguish inliers from outliers. The method LMeDS does not need any threshold but it works
correctly only when there are more than 50% of inliers.

@sa estimateAffinePartial2D, getAffineTransform
```

<a id="sym-702302"></a>

## cv::estimateAffine2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3162 · prototype

```
CV_EXPORTS_W cv::Mat cv::estimateAffine2D(InputArray pts1,InputArray pts2,OutputArray inliers,const UsacParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-702303"></a>

## cv::estimateAffinePartial2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3208 · prototype

```
CV_EXPORTS_W cv::Mat cv::estimateAffinePartial2D(InputArray from,InputArray to,OutputArray inliers=noArray (),int method=RANSAC,double ransacReprojThreshold=3,size_t maxIters=2000,double confidence=0.99,size_t refineIters=10)
```

Комментарий исходника

```
@brief Computes an optimal limited affine transformation with 4 degrees of freedom between
two 2D point sets.

@param from First input 2D point set.
@param to Second input 2D point set.
@param inliers Output vector indicating which points are inliers.
@param method Robust method used to compute transformation. The following methods are possible:
-   @ref RANSAC - RANSAC-based robust method
-   @ref LMEDS - Least-Median robust method
RANSAC is the default method.
@param ransacReprojThreshold Maximum reprojection error in the RANSAC algorithm to consider
a point as an inlier. Applies only to RANSAC.
@param maxIters The maximum number of robust method iterations.
@param confidence Confidence level, between 0 and 1, for the estimated transformation. Anything
between 0.95 and 0.99 is usually good enough. Values too close to 1 can slow down the estimation
significantly. Values lower than 0.8-0.9 can result in an incorrectly estimated transformation.
@param refineIters Maximum number of iterations of refining algorithm (Levenberg-Marquardt).
Passing 0 will disable refining, so the output matrix will be output of robust method.

@return Output 2D affine transformation (4 degrees of freedom) matrix \f$2 \times 3\f$ or
empty matrix if transformation could not be estimated.

The function estimates an optimal 2D affine transformation with 4 degrees of freedom limited to
combinations of translation, rotation, and uniform scaling. Uses the selected algorithm for robust
estimation.

The computed transformation is then refined further (using only inliers) with the
Levenberg-Marquardt method to reduce the re-projection error even more.

Estimated transformation matrix is:
\f[ \begin{bmatrix} \cos(\theta) \cdot s & -\sin(\theta) \cdot s & t_x \\
\sin(\theta) \cdot s & \cos(\theta) \cdot s & t_y
\end{bmatrix} \f]
Where \f$ \theta \f$ is the rotation angle, \f$ s \f$ the scaling factor and \f$ t_x, t_y \f$ are
translations in \f$ x, y \f$ axes respectively.

@note
The RANSAC method can handle practically any ratio of outliers but need a threshold to
distinguish inliers from outliers. The method LMeDS does not need any threshold but it works
correctly only when there are more than 50% of inliers.

@sa estimateAffine2D, getAffineTransform
```

<a id="sym-702304"></a>

## cv::decomposeHomographyMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3241 · prototype

```
CV_EXPORTS_W int cv::decomposeHomographyMat(InputArray H,InputArray K,OutputArrayOfArrays rotations,OutputArrayOfArrays translations,OutputArrayOfArrays normals)
```

Комментарий исходника

```
@brief Decompose a homography matrix to rotation(s), translation(s) and plane normal(s).

@param H The input homography matrix between two images.
@param K The input camera intrinsic matrix.
@param rotations Array of rotation matrices.
@param translations Array of translation matrices.
@param normals Array of plane normal matrices.

This function extracts relative camera motion between two views of a planar object and returns up to
four mathematical solution tuples of rotation, translation, and plane normal. The decomposition of
the homography matrix H is described in detail in @cite Malis.

If the homography H, induced by the plane, gives the constraint
\f[s_i \vecthree{x'_i}{y'_i}{1} \sim H \vecthree{x_i}{y_i}{1}\f] on the source image points
\f$p_i\f$ and the destination image points \f$p'_i\f$, then the tuple of rotations[k] and
translations[k] is a change of basis from the source camera's coordinate system to the destination
camera's coordinate system. However, by decomposing H, one can only get the translation normalized
by the (typically unknown) depth of the scene, i.e. its direction but with normalized length.

If point correspondences are available, at least two solutions may further be invalidated, by
applying positive depth constraint, i.e. all points must be in front of the camera.
```

<a id="sym-702305"></a>

## cv::filterHomographyDecompByVisibleRefpoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3265 · prototype

```
CV_EXPORTS_W void cv::filterHomographyDecompByVisibleRefpoints(InputArrayOfArrays rotations,InputArrayOfArrays normals,InputArray beforePoints,InputArray afterPoints,OutputArray possibleSolutions,InputArray pointsMask=noArray ())
```

Комментарий исходника

```
@brief Filters homography decompositions based on additional information.

@param rotations Vector of rotation matrices.
@param normals Vector of plane normal matrices.
@param beforePoints Vector of (rectified) visible reference points before the homography is applied
@param afterPoints Vector of (rectified) visible reference points after the homography is applied
@param possibleSolutions Vector of int indices representing the viable solution set after filtering
@param pointsMask optional Mat/Vector of 8u type representing the mask for the inliers as given by the #findHomography function

This function is intended to filter the output of the #decomposeHomographyMat based on additional
information as described in @cite Malis . The summary of the method: the #decomposeHomographyMat function
returns 2 unique solutions and their "opposites" for a total of 4 solutions. If we have access to the
sets of points visible in the camera frame before and after the homography transformation is applied,
we can determine which are the true potential solutions and which are the opposites by verifying which
homographies are consistent with all visible reference points being in front of the camera. The inputs
are left unchanged; the filtered solution set is returned as indices into the existing one.
```

<a id="sym-702306"></a>

## cv::StereoMatcher::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3289 · prototype

```
CV_WRAP void cv::StereoMatcher::compute(InputArray left,InputArray right,OutputArray disparity)
```

Явное объявление · строки 3289–3289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702307"></a>

## cv::StereoMatcher::getMinDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3292 · prototype

```
CV_WRAP int cv::StereoMatcher::getMinDisparity() const
```

Явное объявление · строки 3292–3292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702308"></a>

## cv::StereoMatcher::setMinDisparity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3293 · prototype

```
CV_WRAP void cv::StereoMatcher::setMinDisparity(int minDisparity)
```

Явное объявление · строки 3293–3293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702309"></a>

## cv::StereoMatcher::getNumDisparities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3295 · prototype

```
CV_WRAP int cv::StereoMatcher::getNumDisparities() const
```

Явное объявление · строки 3295–3295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702310"></a>

## cv::StereoMatcher::setNumDisparities

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3296 · prototype

```
CV_WRAP void cv::StereoMatcher::setNumDisparities(int numDisparities)
```

Явное объявление · строки 3296–3296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702311"></a>

## cv::StereoMatcher::getBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3298 · prototype

```
CV_WRAP int cv::StereoMatcher::getBlockSize() const
```

Явное объявление · строки 3298–3298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702312"></a>

## cv::StereoMatcher::setBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3299 · prototype

```
CV_WRAP void cv::StereoMatcher::setBlockSize(int blockSize)
```

Явное объявление · строки 3299–3299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702313"></a>

## cv::StereoMatcher::getSpeckleWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3301 · prototype

```
CV_WRAP int cv::StereoMatcher::getSpeckleWindowSize() const
```

Явное объявление · строки 3301–3301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702314"></a>

## cv::StereoMatcher::setSpeckleWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3302 · prototype

```
CV_WRAP void cv::StereoMatcher::setSpeckleWindowSize(int speckleWindowSize)
```

Явное объявление · строки 3302–3302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702315"></a>

## cv::StereoMatcher::getSpeckleRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3304 · prototype

```
CV_WRAP int cv::StereoMatcher::getSpeckleRange() const
```

Явное объявление · строки 3304–3304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702316"></a>

## cv::StereoMatcher::setSpeckleRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3305 · prototype

```
CV_WRAP void cv::StereoMatcher::setSpeckleRange(int speckleRange)
```

Явное объявление · строки 3305–3305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702317"></a>

## cv::StereoMatcher::getDisp12MaxDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3307 · prototype

```
CV_WRAP int cv::StereoMatcher::getDisp12MaxDiff() const
```

Явное объявление · строки 3307–3307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702318"></a>

## cv::StereoMatcher::setDisp12MaxDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3308 · prototype

```
CV_WRAP void cv::StereoMatcher::setDisp12MaxDiff(int disp12MaxDiff)
```

Явное объявление · строки 3308–3308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702319"></a>

## cv::StereoBM::getPreFilterType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3322 · prototype

```
CV_WRAP int cv::StereoBM::getPreFilterType() const
```

Явное объявление · строки 3322–3322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702320"></a>

## cv::StereoBM::setPreFilterType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3323 · prototype

```
CV_WRAP void cv::StereoBM::setPreFilterType(int preFilterType)
```

Явное объявление · строки 3323–3323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702321"></a>

## cv::StereoBM::getPreFilterSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3325 · prototype

```
CV_WRAP int cv::StereoBM::getPreFilterSize() const
```

Явное объявление · строки 3325–3325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702322"></a>

## cv::StereoBM::setPreFilterSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3326 · prototype

```
CV_WRAP void cv::StereoBM::setPreFilterSize(int preFilterSize)
```

Явное объявление · строки 3326–3326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702323"></a>

## cv::StereoBM::getPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3328 · prototype

```
CV_WRAP int cv::StereoBM::getPreFilterCap() const
```

Явное объявление · строки 3328–3328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702324"></a>

## cv::StereoBM::setPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3329 · prototype

```
CV_WRAP void cv::StereoBM::setPreFilterCap(int preFilterCap)
```

Явное объявление · строки 3329–3329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702325"></a>

## cv::StereoBM::getTextureThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3331 · prototype

```
CV_WRAP int cv::StereoBM::getTextureThreshold() const
```

Явное объявление · строки 3331–3331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702326"></a>

## cv::StereoBM::setTextureThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3332 · prototype

```
CV_WRAP void cv::StereoBM::setTextureThreshold(int textureThreshold)
```

Явное объявление · строки 3332–3332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702327"></a>

## cv::StereoBM::getUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3334 · prototype

```
CV_WRAP int cv::StereoBM::getUniquenessRatio() const
```

Явное объявление · строки 3334–3334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702328"></a>

## cv::StereoBM::setUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3335 · prototype

```
CV_WRAP void cv::StereoBM::setUniquenessRatio(int uniquenessRatio)
```

Явное объявление · строки 3335–3335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702329"></a>

## cv::StereoBM::getSmallerBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3337 · prototype

```
CV_WRAP int cv::StereoBM::getSmallerBlockSize() const
```

Явное объявление · строки 3337–3337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702330"></a>

## cv::StereoBM::setSmallerBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3338 · prototype

```
CV_WRAP void cv::StereoBM::setSmallerBlockSize(int blockSize)
```

Явное объявление · строки 3338–3338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702331"></a>

## cv::StereoBM::getROI1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3340 · prototype

```
CV_WRAP Rect cv::StereoBM::getROI1() const
```

Явное объявление · строки 3340–3340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702332"></a>

## cv::StereoBM::setROI1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3341 · prototype

```
CV_WRAP void cv::StereoBM::setROI1(Rect roi1)
```

Явное объявление · строки 3341–3341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702333"></a>

## cv::StereoBM::getROI2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3343 · prototype

```
CV_WRAP Rect cv::StereoBM::getROI2() const
```

Явное объявление · строки 3343–3343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702334"></a>

## cv::StereoBM::setROI2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3344 · prototype

```
CV_WRAP void cv::StereoBM::setROI2(Rect roi2)
```

Явное объявление · строки 3344–3344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702335"></a>

## cv::StereoBM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3359 · prototype

```
CV_WRAP Ptr<StereoBM> cv::StereoBM::create(int numDisparities=0,int blockSize=21)
```

Комментарий исходника

```
@brief Creates StereoBM object

@param numDisparities the disparity search range. For each pixel algorithm will find the best
disparity from 0 (default minimum disparity) to numDisparities. The search range can then be
shifted by changing the minimum disparity.
@param blockSize the linear size of the blocks compared by the algorithm. The size should be odd
(as the block is centered at the current pixel). Larger block size implies smoother, though less
accurate disparity map. Smaller block size gives more detailed disparity map, but there is higher
chance for algorithm to find a wrong correspondence.

The function create StereoBM object. You can then call StereoBM::compute() to compute disparity for
a specific stereo pair.
```

<a id="sym-702336"></a>

## cv::StereoSGBM::getPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3391 · prototype

```
CV_WRAP int cv::StereoSGBM::getPreFilterCap() const
```

Явное объявление · строки 3391–3391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702337"></a>

## cv::StereoSGBM::setPreFilterCap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3392 · prototype

```
CV_WRAP void cv::StereoSGBM::setPreFilterCap(int preFilterCap)
```

Явное объявление · строки 3392–3392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702338"></a>

## cv::StereoSGBM::getUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3394 · prototype

```
CV_WRAP int cv::StereoSGBM::getUniquenessRatio() const
```

Явное объявление · строки 3394–3394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702339"></a>

## cv::StereoSGBM::setUniquenessRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3395 · prototype

```
CV_WRAP void cv::StereoSGBM::setUniquenessRatio(int uniquenessRatio)
```

Явное объявление · строки 3395–3395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702340"></a>

## cv::StereoSGBM::getP1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3397 · prototype

```
CV_WRAP int cv::StereoSGBM::getP1() const
```

Явное объявление · строки 3397–3397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702341"></a>

## cv::StereoSGBM::setP1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3398 · prototype

```
CV_WRAP void cv::StereoSGBM::setP1(int P1)
```

Явное объявление · строки 3398–3398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702342"></a>

## cv::StereoSGBM::getP2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3400 · prototype

```
CV_WRAP int cv::StereoSGBM::getP2() const
```

Явное объявление · строки 3400–3400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702343"></a>

## cv::StereoSGBM::setP2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3401 · prototype

```
CV_WRAP void cv::StereoSGBM::setP2(int P2)
```

Явное объявление · строки 3401–3401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702344"></a>

## cv::StereoSGBM::getMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3403 · prototype

```
CV_WRAP int cv::StereoSGBM::getMode() const
```

Явное объявление · строки 3403–3403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702345"></a>

## cv::StereoSGBM::setMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3404 · prototype

```
CV_WRAP void cv::StereoSGBM::setMode(int mode)
```

Явное объявление · строки 3404–3404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702346"></a>

## cv::StereoSGBM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3443 · prototype

```
CV_WRAP Ptr<StereoSGBM> cv::StereoSGBM::create(int minDisparity=0,int numDisparities=16,int blockSize=3,int P1=0,int P2=0,int disp12MaxDiff=0,int preFilterCap=0,int uniquenessRatio=0,int speckleWindowSize=0,int speckleRange=0,int mode=StereoSGBM::MODE_SGBM)
```

Комментарий исходника

```
@brief Creates StereoSGBM object

@param minDisparity Minimum possible disparity value. Normally, it is zero but sometimes
rectification algorithms can shift images, so this parameter needs to be adjusted accordingly.
@param numDisparities Maximum disparity minus minimum disparity. The value is always greater than
zero. In the current implementation, this parameter must be divisible by 16.
@param blockSize Matched block size. It must be an odd number \>=1 . Normally, it should be
somewhere in the 3..11 range.
@param P1 The first parameter controlling the disparity smoothness. See below.
@param P2 The second parameter controlling the disparity smoothness. The larger the values are,
the smoother the disparity is. P1 is the penalty on the disparity change by plus or minus 1
between neighbor pixels. P2 is the penalty on the disparity change by more than 1 between neighbor
pixels. The algorithm requires P2 \> P1 . See stereo_match.cpp sample where some reasonably good
P1 and P2 values are shown (like 8\*number_of_image_channels\*blockSize\*blockSize and
32\*number_of_image_channels\*blockSize\*blockSize , respectively).
@param disp12MaxDiff Maximum allowed difference (in integer pixel units) in the left-right
disparity check. Set it to a non-positive value to disable the check.
@param preFilterCap Truncation value for the prefiltered image pixels. The algorithm first
computes x-derivative at each pixel and clips its value by [-preFilterCap, preFilterCap] interval.
The result values are passed to the Birchfield-Tomasi pixel cost function.
@param uniquenessRatio Margin in percentage by which the best (minimum) computed cost function
value should "win" the second best value to consider the found match correct. Normally, a value
within the 5-15 range is good enough.
@param speckleWindowSize Maximum size of smooth disparity regions to consider their noise speckles
and invalidate. Set it to 0 to disable speckle filtering. Otherwise, set it somewhere in the
50-200 range.
@param speckleRange Maximum disparity variation within each connected component. If you do speckle
filtering, set the parameter to a positive value, it will be implicitly multiplied by 16.
Normally, 1 or 2 is good enough.
@param mode Set it to StereoSGBM::MODE_HH to run the full-scale two-pass dynamic programming
algorithm. It will consume O(W\*H\*numDisparities) bytes, which is large for 640x480 stereo and
huge for HD-size pictures. By default, it is set to false .

The first constructor initializes StereoSGBM with all the default parameters. So, you only have to
set StereoSGBM::numDisparities at minimum. The second constructor enables you to set each parameter
to a custom value.
```

<a id="sym-702347"></a>

## cv::undistort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3487 · prototype

```
CV_EXPORTS_W void cv::undistort(InputArray src,OutputArray dst,InputArray cameraMatrix,InputArray distCoeffs,InputArray newCameraMatrix=noArray ())
```

Комментарий исходника

```
@brief Transforms an image to compensate for lens distortion.

The function transforms an image to compensate radial and tangential lens distortion.

The function is simply a combination of #initUndistortRectifyMap (with unity R ) and #remap
(with bilinear interpolation). See the former function for details of the transformation being
performed.

Those pixels in the destination image, for which there is no correspondent pixels in the source
image, are filled with zeros (black color).

A particular subset of the source image that will be visible in the corrected image can be regulated
by newCameraMatrix. You can use #getOptimalNewCameraMatrix to compute the appropriate
newCameraMatrix depending on your requirements.

The camera matrix and the distortion parameters can be determined using #calibrateCamera. If
the resolution of images is different from the resolution used at the calibration stage, \f$f_x,
f_y, c_x\f$ and \f$c_y\f$ need to be scaled accordingly, while the distortion coefficients remain
the same.

@param src Input (distorted) image.
@param dst Output (corrected) image that has the same size and type as src .
@param cameraMatrix Input camera matrix \f$A = \vecthreethree{f_x}{0}{c_x}{0}{f_y}{c_y}{0}{0}{1}\f$ .
@param distCoeffs Input vector of distortion coefficients
\f$(k_1, k_2, p_1, p_2[, k_3[, k_4, k_5, k_6[, s_1, s_2, s_3, s_4[, \tau_x, \tau_y]]]])\f$
of 4, 5, 8, 12 or 14 elements. If the vector is NULL/empty, the zero distortion coefficients are assumed.
@param newCameraMatrix Camera matrix of the distorted image. By default, it is the same as
cameraMatrix but you may additionally scale and shift the result by using a different matrix.
```

<a id="sym-702348"></a>

## cv::initUndistortRectifyMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3555 · prototype

```
CV_EXPORTS_W void cv::initUndistortRectifyMap(InputArray cameraMatrix,InputArray distCoeffs,InputArray R,InputArray newCameraMatrix,Size size,int m1type,OutputArray map1,OutputArray map2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702349"></a>

## cv::initInverseRectificationMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3626 · prototype

```
CV_EXPORTS_W void cv::initInverseRectificationMap(InputArray cameraMatrix,InputArray distCoeffs,InputArray R,InputArray newCameraMatrix,const Size & size,int m1type,OutputArray map1,OutputArray map2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702350"></a>

## cv::initWideAngleProjMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3632 · prototype

```
CV_EXPORTS float cv::initWideAngleProjMap(InputArray cameraMatrix,InputArray distCoeffs,Size imageSize,int destImageWidth,int m1type,OutputArray map1,OutputArray map2,enum UndistortTypes projType=PROJ_SPHERICAL_EQRECT,double alpha=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-702351"></a>

## cv::initWideAngleProjMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3637 · function

```
float cv::initWideAngleProjMap(InputArray cameraMatrix,InputArray distCoeffs,Size imageSize,int destImageWidth,int m1type,OutputArray map1,OutputArray map2,int projType,double alpha=0)
```

AST · строки 3637–3644

```
3642 Возвращает initWideAngleProjMap(cameraMatrix, distCoeffs, imageSize, destImageWidth, m1type, map1, map2, (UndistortTypes)projType, alpha)
```

<a id="sym-702352"></a>

## cv::getDefaultNewCameraMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3669 · prototype

```
CV_EXPORTS_W Mat cv::getDefaultNewCameraMatrix(InputArray cameraMatrix,Size imgsize=Size (),bool centerPrincipalPoint=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-702353"></a>

## cv::undistortPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3713 · prototype

```
CV_EXPORTS_W void cv::undistortPoints(InputArray src,OutputArray dst,InputArray cameraMatrix,InputArray distCoeffs,InputArray R=noArray (),InputArray P=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702354"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3719 · prototype

```
cv::CV_EXPORTS_AS(undistortPointsIter)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@overload
@note Default version of #undistortPoints does 5 iterations to compute undistorted points.
```

<a id="sym-702355"></a>

## cv::fisheye::projectPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3769 · prototype

```
CV_EXPORTS void cv::fisheye::projectPoints(InputArray objectPoints,OutputArray imagePoints,const Affine3d & affine,InputArray K,InputArray D,double alpha=0,OutputArray jacobian=noArray ())
```

Комментарий исходника

```
@brief Projects points using fisheye model

@param objectPoints Array of object points, 1xN/Nx1 3-channel (or vector\<Point3f\> ), where N is
the number of points in the view.
@param imagePoints Output array of image points, 2xN/Nx2 1-channel or 1xN/Nx1 2-channel, or
vector\<Point2f\>.
@param affine
@param K Camera intrinsic matrix \f$cameramatrix{K}\f$.
@param D Input vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param alpha The skew coefficient.
@param jacobian Optional output 2Nx15 jacobian matrix of derivatives of image points with respect
to components of the focal lengths, coordinates of the principal point, distortion coefficients,
rotation vector, translation vector, and the skew. In the old interface different components of
the jacobian are returned via different output parameters.

The function computes projections of 3D points to the image plane given intrinsic and extrinsic
camera parameters. Optionally, the function computes Jacobians - matrices of partial derivatives of
image points coordinates (as functions of all the input parameters) with respect to the particular
parameters, intrinsic and/or extrinsic.
```

<a id="sym-702356"></a>

## cv::fisheye::projectPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3773 · prototype

```
CV_EXPORTS_W void cv::fisheye::projectPoints(InputArray objectPoints,OutputArray imagePoints,InputArray rvec,InputArray tvec,InputArray K,InputArray D,double alpha=0,OutputArray jacobian=noArray ())
```

Комментарий исходника

```
@overload
```

<a id="sym-702357"></a>

## cv::fisheye::distortPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3789 · prototype

```
CV_EXPORTS_W void cv::fisheye::distortPoints(InputArray undistorted,OutputArray distorted,InputArray K,InputArray D,double alpha=0)
```

Комментарий исходника

```
@brief Distorts 2D points using fisheye model.

@param undistorted Array of object points, 1xN/Nx1 2-channel (or vector\<Point2f\> ), where N is
the number of points in the view.
@param K Camera intrinsic matrix \f$cameramatrix{K}\f$.
@param D Input vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param alpha The skew coefficient.
@param distorted Output array of image points, 1xN/Nx1 2-channel, or vector\<Point2f\> .

Note that the function assumes the camera intrinsic matrix of the undistorted points to be identity.
This means if you want to transform back points undistorted with #fisheye::undistortPoints you have to
multiply them with \f$P^{-1}\f$.
```

<a id="sym-702358"></a>

## cv::fisheye::undistortPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3802 · prototype

```
CV_EXPORTS_W void cv::fisheye::undistortPoints(InputArray distorted,OutputArray undistorted,InputArray K,InputArray D,InputArray R=noArray (),InputArray P=noArray ())
```

Комментарий исходника

```
@brief Undistorts 2D points using fisheye model

@param distorted Array of object points, 1xN/Nx1 2-channel (or vector\<Point2f\> ), where N is the
number of points in the view.
@param K Camera intrinsic matrix \f$cameramatrix{K}\f$.
@param D Input vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param R Rectification transformation in the object space: 3x3 1-channel, or vector: 3x1/1x3
1-channel or 1x1 3-channel
@param P New camera intrinsic matrix (3x3) or new projection matrix (3x4)
@param undistorted Output array of image points, 1xN/Nx1 2-channel, or vector\<Point2f\> .
```

<a id="sym-702359"></a>

## cv::fisheye::initUndistortRectifyMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3819 · prototype

```
CV_EXPORTS_W void cv::fisheye::initUndistortRectifyMap(InputArray K,InputArray D,InputArray R,InputArray P,const cv::Size & size,int m1type,OutputArray map1,OutputArray map2)
```

Комментарий исходника

```
@brief Computes undistortion and rectification maps for image transform by #remap. If D is empty zero
distortion is used, if R or P is empty identity matrixes are used.

@param K Camera intrinsic matrix \f$cameramatrix{K}\f$.
@param D Input vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param R Rectification transformation in the object space: 3x3 1-channel, or vector: 3x1/1x3
1-channel or 1x1 3-channel
@param P New camera intrinsic matrix (3x3) or new projection matrix (3x4)
@param size Undistorted image size.
@param m1type Type of the first output map that can be CV_32FC1 or CV_16SC2 . See #convertMaps
for details.
@param map1 The first output map.
@param map2 The second output map.
```

<a id="sym-702360"></a>

## cv::fisheye::undistortImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3850 · prototype

```
CV_EXPORTS_W void cv::fisheye::undistortImage(InputArray distorted,OutputArray undistorted,InputArray K,InputArray D,InputArray Knew=cv::noArray (),const Size & new_size=Size ())
```

Комментарий исходника

```
@brief Transforms an image to compensate for fisheye lens distortion.

@param distorted image with fisheye lens distortion.
@param undistorted Output image with compensated fisheye lens distortion.
@param K Camera intrinsic matrix \f$cameramatrix{K}\f$.
@param D Input vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param Knew Camera intrinsic matrix of the distorted image. By default, it is the identity matrix but you
may additionally scale and shift the result by using a different matrix.
@param new_size the new size

The function transforms an image to compensate radial and tangential lens distortion.

The function is simply a combination of #fisheye::initUndistortRectifyMap (with unity R ) and #remap
(with bilinear interpolation). See the former function for details of the transformation being
performed.

See below the results of undistortImage.
-   a\) result of undistort of perspective camera model (all possible coefficients (k_1, k_2, k_3,
k_4, k_5, k_6) of distortion were optimized under calibration)
-   b\) result of #fisheye::undistortImage of fisheye camera model (all possible coefficients (k_1, k_2,
k_3, k_4) of fisheye distortion were optimized under calibration)
-   c\) original image was captured with fisheye lens

Pictures a) and b) almost the same. But if we consider points of image located far from the center
of image, we can notice that on image a) these points are distorted.

![image](pics/fisheye_undistorted.jpg)
```

<a id="sym-702361"></a>

## cv::fisheye::estimateNewCameraMatrixForUndistortRectify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3866 · prototype

```
CV_EXPORTS_W void cv::fisheye::estimateNewCameraMatrixForUndistortRectify(InputArray K,InputArray D,const Size & image_size,InputArray R,OutputArray P,double balance=0.0,const Size & new_size=Size (),double fov_scale=1.0)
```

Комментарий исходника

```
@brief Estimates new camera intrinsic matrix for undistortion or rectification.

@param K Camera intrinsic matrix \f$cameramatrix{K}\f$.
@param image_size Size of the image
@param D Input vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param R Rectification transformation in the object space: 3x3 1-channel, or vector: 3x1/1x3
1-channel or 1x1 3-channel
@param P New camera intrinsic matrix (3x3) or new projection matrix (3x4)
@param balance Sets the new focal length in range between the min focal length and the max focal
length. Balance is in range of [0, 1].
@param new_size the new size
@param fov_scale Divisor for new focal length.
```

<a id="sym-702362"></a>

## cv::fisheye::calibrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3904 · prototype

```
CV_EXPORTS_W double cv::fisheye::calibrate(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,const Size & image_size,InputOutputArray K,InputOutputArray D,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,100,DBL_EPSILON))
```

Комментарий исходника

```
@brief Performs camera calibaration

@param objectPoints vector of vectors of calibration pattern points in the calibration pattern
coordinate space.
@param imagePoints vector of vectors of the projections of calibration pattern points.
imagePoints.size() and objectPoints.size() and imagePoints[i].size() must be equal to
objectPoints[i].size() for each i.
@param image_size Size of the image used only to initialize the camera intrinsic matrix.
@param K Output 3x3 floating-point camera intrinsic matrix
\f$\cameramatrix{A}\f$ . If
@ref fisheye::CALIB_USE_INTRINSIC_GUESS is specified, some or all of fx, fy, cx, cy must be
initialized before calling the function.
@param D Output vector of distortion coefficients \f$\distcoeffsfisheye\f$.
@param rvecs Output vector of rotation vectors (see Rodrigues ) estimated for each pattern view.
That is, each k-th rotation vector together with the corresponding k-th translation vector (see
the next output parameter description) brings the calibration pattern from the model coordinate
space (in which object points are specified) to the world coordinate space, that is, a real
position of the calibration pattern in the k-th pattern view (k=0.. *M* -1).
@param tvecs Output vector of translation vectors estimated for each pattern view.
@param flags Different flags that may be zero or a combination of the following values:
-    @ref fisheye::CALIB_USE_INTRINSIC_GUESS  cameraMatrix contains valid initial values of
fx, fy, cx, cy that are optimized further. Otherwise, (cx, cy) is initially set to the image
center ( imageSize is used), and focal distances are computed in a least-squares fashion.
-    @ref fisheye::CALIB_RECOMPUTE_EXTRINSIC  Extrinsic will be recomputed after each iteration
of intrinsic optimization.
-    @ref fisheye::CALIB_CHECK_COND  The functions will check validity of condition number.
-    @ref fisheye::CALIB_FIX_SKEW  Skew coefficient (alpha) is set to zero and stay zero.
-    @ref fisheye::CALIB_FIX_K1,..., @ref fisheye::CALIB_FIX_K4 Selected distortion coefficients
are set to zeros and stay zero.
-    @ref fisheye::CALIB_FIX_PRINCIPAL_POINT  The principal point is not changed during the global
optimization. It stays at the center or at a different location specified when @ref fisheye::CALIB_USE_INTRINSIC_GUESS is set too.
-    @ref fisheye::CALIB_FIX_FOCAL_LENGTH The focal length is not changed during the global
optimization. It is the \f$max(width,height)/\pi\f$ or the provided \f$f_x\f$, \f$f_y\f$ when @ref fisheye::CALIB_USE_INTRINSIC_GUESS is set too.
@param criteria Termination criteria for the iterative optimization algorithm.
```

<a id="sym-702363"></a>

## cv::fisheye::stereoRectify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3938 · prototype

```
CV_EXPORTS_W void cv::fisheye::stereoRectify(InputArray K1,InputArray D1,InputArray K2,InputArray D2,const Size & imageSize,InputArray R,InputArray tvec,OutputArray R1,OutputArray R2,OutputArray P1,OutputArray P2,OutputArray Q,int flags,const Size & newImageSize=Size (),double balance=0.0,double fov_scale=1.0)
```

Комментарий исходника

```
@brief Stereo rectification for fisheye camera model

@param K1 First camera intrinsic matrix.
@param D1 First camera distortion parameters.
@param K2 Second camera intrinsic matrix.
@param D2 Second camera distortion parameters.
@param imageSize Size of the image used for stereo calibration.
@param R Rotation matrix between the coordinate systems of the first and the second
cameras.
@param tvec Translation vector between coordinate systems of the cameras.
@param R1 Output 3x3 rectification transform (rotation matrix) for the first camera.
@param R2 Output 3x3 rectification transform (rotation matrix) for the second camera.
@param P1 Output 3x4 projection matrix in the new (rectified) coordinate systems for the first
camera.
@param P2 Output 3x4 projection matrix in the new (rectified) coordinate systems for the second
camera.
@param Q Output \f$4 \times 4\f$ disparity-to-depth mapping matrix (see reprojectImageTo3D ).
@param flags Operation flags that may be zero or @ref fisheye::CALIB_ZERO_DISPARITY . If the flag is set,
the function makes the principal points of each camera have the same pixel coordinates in the
rectified views. And if the flag is not set, the function may still shift the images in the
horizontal or vertical direction (depending on the orientation of epipolar lines) to maximize the
useful image area.
@param newImageSize New image resolution after rectification. The same size should be passed to
#initUndistortRectifyMap (see the stereo_calib.cpp sample in OpenCV samples directory). When (0,0)
is passed (default), it is set to the original imageSize . Setting it to larger value can help you
preserve details in the original image, especially when there is a big radial distortion.
@param balance Sets the new focal length in range between the min focal length and the max focal
length. Balance is in range of [0, 1].
@param fov_scale Divisor for new focal length.
```

<a id="sym-702364"></a>

## cv::fisheye::stereoCalibrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d.hpp, строка 3974 · prototype

```
CV_EXPORTS_W double cv::fisheye::stereoCalibrate(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints1,InputArrayOfArrays imagePoints2,InputOutputArray K1,InputOutputArray D1,InputOutputArray K2,InputOutputArray D2,Size imageSize,OutputArray R,OutputArray T,int flags=fisheye::CALIB_FIX_INTRINSIC,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,100,DBL_EPSILON))
```

Комментарий исходника

```
@brief Performs stereo calibration

@param objectPoints Vector of vectors of the calibration pattern points.
@param imagePoints1 Vector of vectors of the projections of the calibration pattern points,
observed by the first camera.
@param imagePoints2 Vector of vectors of the projections of the calibration pattern points,
observed by the second camera.
@param K1 Input/output first camera intrinsic matrix:
\f$\vecthreethree{f_x^{(j)}}{0}{c_x^{(j)}}{0}{f_y^{(j)}}{c_y^{(j)}}{0}{0}{1}\f$ , \f$j = 0,\, 1\f$ . If
any of @ref fisheye::CALIB_USE_INTRINSIC_GUESS , @ref fisheye::CALIB_FIX_INTRINSIC are specified,
some or all of the matrix components must be initialized.
@param D1 Input/output vector of distortion coefficients \f$\distcoeffsfisheye\f$ of 4 elements.
@param K2 Input/output second camera intrinsic matrix. The parameter is similar to K1 .
@param D2 Input/output lens distortion coefficients for the second camera. The parameter is
similar to D1 .
@param imageSize Size of the image used only to initialize camera intrinsic matrix.
@param R Output rotation matrix between the 1st and the 2nd camera coordinate systems.
@param T Output translation vector between the coordinate systems of the cameras.
@param flags Different flags that may be zero or a combination of the following values:
-    @ref fisheye::CALIB_FIX_INTRINSIC  Fix K1, K2? and D1, D2? so that only R, T matrices
are estimated.
-    @ref fisheye::CALIB_USE_INTRINSIC_GUESS  K1, K2 contains valid initial values of
fx, fy, cx, cy that are optimized further. Otherwise, (cx, cy) is initially set to the image
center (imageSize is used), and focal distances are computed in a least-squares fashion.
-    @ref fisheye::CALIB_RECOMPUTE_EXTRINSIC  Extrinsic will be recomputed after each iteration
of intrinsic optimization.
-    @ref fisheye::CALIB_CHECK_COND  The functions will check validity of condition number.
-    @ref fisheye::CALIB_FIX_SKEW  Skew coefficient (alpha) is set to zero and stay zero.
-   @ref fisheye::CALIB_FIX_K1,..., @ref fisheye::CALIB_FIX_K4 Selected distortion coefficients are set to zeros and stay
zero.
@param criteria Termination criteria for the iterative optimization algorithm.
```

<a id="sym-702365"></a>

## CvLevMarq::CvLevMarq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 114 · prototype

```
CvLevMarq::CvLevMarq()
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается CvLevMarq(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-702366"></a>

## CvLevMarq::CvLevMarq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 115 · prototype

```
CvLevMarq::CvLevMarq(int nparams,int nerrs,CvTermCriteria criteria=cvTermCriteria (CV_TERMCRIT_EPS+CV_TERMCRIT_ITER,30,DBL_EPSILON),bool completeSymmFlag=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-702367"></a>

## CvLevMarq::~CvLevMarq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 118 · prototype

```
CvLevMarq::~CvLevMarq()
```

Реализация для этой записи пока не установлена.

<a id="sym-702368"></a>

## CvLevMarq::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 119 · prototype

```
void CvLevMarq::init(int nparams,int nerrs,CvTermCriteria criteria=cvTermCriteria (CV_TERMCRIT_EPS+CV_TERMCRIT_ITER,30,DBL_EPSILON),bool completeSymmFlag=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-702369"></a>

## CvLevMarq::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 122 · prototype

```
bool CvLevMarq::update(const CvMat * & param,CvMat * & J,CvMat * & err)
```

Реализация для этой записи пока не установлена.

<a id="sym-702370"></a>

## CvLevMarq::updateAlt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 123 · prototype

```
bool CvLevMarq::updateAlt(const CvMat * & param,CvMat * & JtJ,CvMat * & JtErr,double * & errNorm)
```

Реализация для этой записи пока не установлена.

<a id="sym-702371"></a>

## CvLevMarq::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 125 · prototype

```
void CvLevMarq::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-702372"></a>

## CvLevMarq::step

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/calib3d/calib3d_c.h, строка 126 · prototype

```
void CvLevMarq::step()
```

Реализация для этой записи пока не установлена.

<a id="sym-702373"></a>

## cv::ccalib::CustomPattern::CustomPattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 63 · prototype

```
cv::ccalib::CustomPattern::CustomPattern()
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается CustomPattern(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-702374"></a>

## cv::ccalib::CustomPattern::~CustomPattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 64 · prototype

```
cv::ccalib::CustomPattern::~CustomPattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-702375"></a>

## cv::ccalib::CustomPattern::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 66 · prototype

```
bool cv::ccalib::CustomPattern::create(InputArray pattern,const Size2f boardSize,OutputArray output=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702376"></a>

## cv::ccalib::CustomPattern::findPattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 68 · prototype

```
bool cv::ccalib::CustomPattern::findPattern(InputArray image,OutputArray matched_features,OutputArray pattern_points,const double ratio=0.7,const double proj_error=8.0,const bool refine_position=false,OutputArray out=noArray (),OutputArray H=noArray (),OutputArray pattern_corners=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702377"></a>

## cv::ccalib::CustomPattern::isInitialized

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 72 · prototype

```
bool cv::ccalib::CustomPattern::isInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-702378"></a>

## cv::ccalib::CustomPattern::getPatternPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 74 · prototype

```
void cv::ccalib::CustomPattern::getPatternPoints(std::vector<KeyPoint> & original_points)
```

Реализация для этой записи пока не установлена.

<a id="sym-702379"></a>

## cv::ccalib::CustomPattern::getPixelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 78 · prototype

```
double cv::ccalib::CustomPattern::getPixelSize()
```

Комментарий исходника

```
<
Returns a vector<Point> of the original points.
```

<a id="sym-702380"></a>

## cv::ccalib::CustomPattern::setFeatureDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 83 · prototype

```
bool cv::ccalib::CustomPattern::setFeatureDetector(Ptr<FeatureDetector> featureDetector)
```

Реализация для этой записи пока не установлена.

<a id="sym-702381"></a>

## cv::ccalib::CustomPattern::setDescriptorExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 84 · prototype

```
bool cv::ccalib::CustomPattern::setDescriptorExtractor(Ptr<DescriptorExtractor> extractor)
```

Реализация для этой записи пока не установлена.

<a id="sym-702382"></a>

## cv::ccalib::CustomPattern::setDescriptorMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 85 · prototype

```
bool cv::ccalib::CustomPattern::setDescriptorMatcher(Ptr<DescriptorMatcher> matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-702383"></a>

## cv::ccalib::CustomPattern::getFeatureDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 87 · prototype

```
Ptr<FeatureDetector> cv::ccalib::CustomPattern::getFeatureDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-702384"></a>

## cv::ccalib::CustomPattern::getDescriptorExtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 88 · prototype

```
Ptr<DescriptorExtractor> cv::ccalib::CustomPattern::getDescriptorExtractor()
```

Реализация для этой записи пока не установлена.

<a id="sym-702385"></a>

## cv::ccalib::CustomPattern::getDescriptorMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 89 · prototype

```
Ptr<DescriptorMatcher> cv::ccalib::CustomPattern::getDescriptorMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-702386"></a>

## cv::ccalib::CustomPattern::calibrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 91 · prototype

```
double cv::ccalib::CustomPattern::calibrate(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,Size imageSize,InputOutputArray cameraMatrix,InputOutputArray distCoeffs,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,30,DBL_EPSILON))
```

Реализация для этой записи пока не установлена.

<a id="sym-702387"></a>

## cv::ccalib::CustomPattern::findRt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 99 · prototype

```
bool cv::ccalib::CustomPattern::findRt(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,bool useExtrinsicGuess=false,int flags=SOLVEPNP_ITERATIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-702388"></a>

## cv::ccalib::CustomPattern::findRt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 101 · prototype

```
bool cv::ccalib::CustomPattern::findRt(InputArray image,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,bool useExtrinsicGuess=false,int flags=SOLVEPNP_ITERATIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-702389"></a>

## cv::ccalib::CustomPattern::findRtRANSAC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 108 · prototype

```
bool cv::ccalib::CustomPattern::findRtRANSAC(InputArray objectPoints,InputArray imagePoints,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,bool useExtrinsicGuess=false,int iterationsCount=100,float reprojectionError=8.0,int minInliersCount=100,OutputArray inliers=noArray (),int flags=SOLVEPNP_ITERATIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-702390"></a>

## cv::ccalib::CustomPattern::findRtRANSAC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 111 · prototype

```
bool cv::ccalib::CustomPattern::findRtRANSAC(InputArray image,InputArray cameraMatrix,InputArray distCoeffs,InputOutputArray rvec,InputOutputArray tvec,bool useExtrinsicGuess=false,int iterationsCount=100,float reprojectionError=8.0,int minInliersCount=100,OutputArray inliers=noArray (),int flags=SOLVEPNP_ITERATIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-702391"></a>

## cv::ccalib::CustomPattern::drawOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 118 · prototype

```
void cv::ccalib::CustomPattern::drawOrientation(InputOutputArray image,InputArray tvec,InputArray rvec,InputArray cameraMatrix,InputArray distCoeffs,double axis_length=3,int axis_width=2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702392"></a>

## cv::ccalib::CustomPattern::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 140 · prototype

```
bool cv::ccalib::CustomPattern::init(Mat & image,const float pixel_size,OutputArray output=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702393"></a>

## cv::ccalib::CustomPattern::findPatternPass

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 141 · prototype

```
bool cv::ccalib::CustomPattern::findPatternPass(const Mat & image,std::vector<Point2f> & matched_features,std::vector<Point3f> & pattern_points,Mat & H,std::vector<Point2f> & scene_corners,const double pratio,const double proj_error,const bool refine_position=false,const Mat & mask=Mat (),OutputArray output=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702394"></a>

## cv::ccalib::CustomPattern::scaleFoundPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 144 · prototype

```
void cv::ccalib::CustomPattern::scaleFoundPoints(const double squareSize,const std::vector<KeyPoint> & corners,std::vector<Point3f> & pts3d)
```

Реализация для этой записи пока не установлена.

<a id="sym-702395"></a>

## cv::ccalib::CustomPattern::check_matches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 145 · prototype

```
void cv::ccalib::CustomPattern::check_matches(std::vector<Point2f> & matched,const std::vector<Point2f> & pattern,std::vector<DMatch> & good,std::vector<Point3f> & pattern_3d,const Mat & H)
```

Реализация для этой записи пока не установлена.

<a id="sym-702396"></a>

## cv::ccalib::CustomPattern::keypoints2points

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 147 · prototype

```
void cv::ccalib::CustomPattern::keypoints2points(const std::vector<KeyPoint> & in,std::vector<Point2f> & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-702397"></a>

## cv::ccalib::CustomPattern::updateKeypointsPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 148 · prototype

```
void cv::ccalib::CustomPattern::updateKeypointsPos(std::vector<KeyPoint> & in,const std::vector<Point2f> & new_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-702398"></a>

## cv::ccalib::CustomPattern::refinePointsPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 149 · prototype

```
void cv::ccalib::CustomPattern::refinePointsPos(const Mat & img,std::vector<Point2f> & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-702399"></a>

## cv::ccalib::CustomPattern::refineKeypointsPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib.hpp, строка 150 · prototype

```
void cv::ccalib::CustomPattern::refineKeypointsPos(const Mat & img,std::vector<KeyPoint> & kp)
```

Реализация для этой записи пока не установлена.

<a id="sym-702400"></a>

## cv::multicalib::MultiCameraCalibration::edge::edge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 89 · function

```
cv::multicalib::MultiCameraCalibration::edge::edge(int cv,int pv,int pi,Mat trans)
```

AST · строки 89–95

```
91 Записывает в cameraVertex значение cv
92 Записывает в photoVertex значение pv
93 Записывает в photoIndex значение pi
94 Записывает в transform значение trans
```

<a id="sym-702401"></a>

## cv::multicalib::MultiCameraCalibration::vertex::vertex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 105 · function

```
cv::multicalib::MultiCameraCalibration::vertex::vertex(Mat po,int ts)
```

AST · строки 105–109

```
107 Записывает в pose значение po
108 Записывает в timestamp значение ts
```

<a id="sym-702402"></a>

## cv::multicalib::MultiCameraCalibration::vertex::vertex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 111 · function

```
cv::multicalib::MultiCameraCalibration::vertex::vertex()
```

AST · строки 111–115

```
113 Записывает в pose значение Mat::eye(4, 4, CV_32F)
114 Записывает в timestamp значение -1
```

<a id="sym-702403"></a>

## cv::multicalib::MultiCameraCalibration::MultiCameraCalibration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 132 · prototype

```
cv::multicalib::MultiCameraCalibration::MultiCameraCalibration(int cameraType,int nCameras,const std::string & fileName,float patternWidth,float patternHeight,int verbose=0,int showExtration=0,int nMiniMatches=20,int flags=0,TermCriteria criteria=TermCriteria (TermCriteria::COUNT+TermCriteria::EPS,200,1e-7),Ptr<FeatureDetector> detector=AKAZE::create (AKAZE::DESCRIPTOR_MLDB,0,3,0.006f),Ptr<DescriptorExtractor> descriptor=AKAZE::create (AKAZE::DESCRIPTOR_MLDB,0,3,0.006f),Ptr<DescriptorMatcher> matcher=DescriptorMatcher::create ("BruteForce-L1"))
```

Комментарий исходника

```
@brief Constructor
@param cameraType camera type, PINHOLE or OMNIDIRECTIONAL
@param nCameras number of cameras
@fileName filename of string list that are used for calibration, the file is generated
by imagelist_creator from OpenCv samples. The first one in the list is the pattern filename.
@patternWidth the physical width of pattern, in user defined unit.
@patternHeight the physical height of pattern, in user defined unit.
@showExtration whether show extracted features and feature filtering.
@nMiniMatches minimal number of matched features for a frame.
@flags Calibration flags
@criteria optimization stopping criteria.
@detector feature detector that detect feature points in pattern and images.
@descriptor feature descriptor.
@matcher feature matcher.
```

<a id="sym-702404"></a>

## cv::multicalib::MultiCameraCalibration::loadImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 141 · prototype

```
void cv::multicalib::MultiCameraCalibration::loadImages()
```

Комментарий исходника

```
@brief load images
```

<a id="sym-702405"></a>

## cv::multicalib::MultiCameraCalibration::initialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 145 · prototype

```
void cv::multicalib::MultiCameraCalibration::initialize()
```

Комментарий исходника

```
@brief initialize multiple camera calibration. It calibrates each camera individually.
```

<a id="sym-702406"></a>

## cv::multicalib::MultiCameraCalibration::optimizeExtrinsics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 149 · prototype

```
double cv::multicalib::MultiCameraCalibration::optimizeExtrinsics()
```

Комментарий исходника

```
@brief optimization extrinsic parameters
```

<a id="sym-702407"></a>

## cv::multicalib::MultiCameraCalibration::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 153 · prototype

```
double cv::multicalib::MultiCameraCalibration::run()
```

Комментарий исходника

```
@brief run multi-camera camera calibration, it runs loadImage(), initialize() and optimizeExtrinsics()
```

<a id="sym-702408"></a>

## cv::multicalib::MultiCameraCalibration::writeParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 157 · prototype

```
void cv::multicalib::MultiCameraCalibration::writeParameters(const std::string & filename)
```

Комментарий исходника

```
@brief write camera parameters to file.
```

<a id="sym-702409"></a>

## cv::multicalib::MultiCameraCalibration::readStringList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 160 · prototype

```
std::vector<std::string> cv::multicalib::MultiCameraCalibration::readStringList()
```

Реализация для этой записи пока не установлена.

<a id="sym-702410"></a>

## cv::multicalib::MultiCameraCalibration::getPhotoVertex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 162 · prototype

```
int cv::multicalib::MultiCameraCalibration::getPhotoVertex(int timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-702411"></a>

## cv::multicalib::MultiCameraCalibration::graphTraverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 164 · prototype

```
void cv::multicalib::MultiCameraCalibration::graphTraverse(const Mat & G,int begin,std::vector<int> & order,std::vector<int> & pre)
```

Реализация для этой записи пока не установлена.

<a id="sym-702412"></a>

## cv::multicalib::MultiCameraCalibration::findRowNonZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 166 · prototype

```
void cv::multicalib::MultiCameraCalibration::findRowNonZero(const Mat & row,Mat & idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702413"></a>

## cv::multicalib::MultiCameraCalibration::computeJacobianExtrinsic

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 168 · prototype

```
void cv::multicalib::MultiCameraCalibration::computeJacobianExtrinsic(const Mat & extrinsicParams,Mat & JTJ_inv,Mat & JTE)
```

Реализация для этой записи пока не установлена.

<a id="sym-702414"></a>

## cv::multicalib::MultiCameraCalibration::computePhotoCameraJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 170 · prototype

```
void cv::multicalib::MultiCameraCalibration::computePhotoCameraJacobian(const Mat & rvecPhoto,const Mat & tvecPhoto,const Mat & rvecCamera,const Mat & tvecCamera,Mat & rvecTran,Mat & tvecTran,const Mat & objectPoints,const Mat & imagePoints,const Mat & K,const Mat & distort,const Mat & xi,Mat & jacobianPhoto,Mat & jacobianCamera,Mat & E)
```

Реализация для этой записи пока не установлена.

<a id="sym-702415"></a>

## cv::multicalib::MultiCameraCalibration::compose_motion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 174 · prototype

```
void cv::multicalib::MultiCameraCalibration::compose_motion(InputArray _om1,InputArray _T1,InputArray _om2,InputArray _T2,Mat & om3,Mat & T3,Mat & dom3dom1,Mat & dom3dT1,Mat & dom3dom2,Mat & dom3dT2,Mat & dT3dom1,Mat & dT3dT1,Mat & dT3dom2,Mat & dT3dT2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702416"></a>

## cv::multicalib::MultiCameraCalibration::JRodriguesMatlab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 177 · prototype

```
void cv::multicalib::MultiCameraCalibration::JRodriguesMatlab(const Mat & src,Mat & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-702417"></a>

## cv::multicalib::MultiCameraCalibration::dAB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 178 · prototype

```
void cv::multicalib::MultiCameraCalibration::dAB(InputArray A,InputArray B,OutputArray dABdA,OutputArray dABdB)
```

Реализация для этой записи пока не установлена.

<a id="sym-702418"></a>

## cv::multicalib::MultiCameraCalibration::computeProjectError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 180 · prototype

```
double cv::multicalib::MultiCameraCalibration::computeProjectError(Mat & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-702419"></a>

## cv::multicalib::MultiCameraCalibration::vector2parameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 182 · prototype

```
void cv::multicalib::MultiCameraCalibration::vector2parameters(const Mat & parameters,std::vector<Vec3f> & rvecVertex,std::vector<Vec3f> & tvecVertexs)
```

Реализация для этой записи пока не установлена.

<a id="sym-702420"></a>

## cv::multicalib::MultiCameraCalibration::parameters2vector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/multicalib.hpp, строка 183 · prototype

```
void cv::multicalib::MultiCameraCalibration::parameters2vector(const std::vector<Vec3f> & rvecVertex,const std::vector<Vec3f> & tvecVertex,Mat & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-702421"></a>

## cv::omnidir::projectPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 103 · prototype

```
CV_EXPORTS_W void cv::omnidir::projectPoints(InputArray objectPoints,OutputArray imagePoints,InputArray rvec,InputArray tvec,InputArray K,double xi,InputArray D,OutputArray jacobian=noArray ())
```

Комментарий исходника

```
@brief Projects points for omnidirectional camera using CMei's model

@param objectPoints Object points in world coordinate, vector of vector of Vec3f or Mat of
1xN/Nx1 3-channel of type CV_32F and N is the number of points. 64F is also acceptable.
@param imagePoints Output array of image points, vector of vector of Vec2f or
1xN/Nx1 2-channel of type CV_32F. 64F is also acceptable.
@param rvec vector of rotation between world coordinate and camera coordinate, i.e., om
@param tvec vector of translation between pattern coordinate and camera coordinate
@param K Camera matrix \f$K = \vecthreethree{f_x}{s}{c_x}{0}{f_y}{c_y}{0}{0}{_1}\f$.
@param D Input vector of distortion coefficients \f$(k_1, k_2, p_1, p_2)\f$.
@param xi The parameter xi for CMei's model
@param jacobian Optional output 2Nx16 of type CV_64F jacobian matrix, contains the derivatives of
image pixel points wrt parameters including \f$om, T, f_x, f_y, s, c_x, c_y, xi, k_1, k_2, p_1, p_2\f$.
This matrix will be used in calibration by optimization.

The function projects object 3D points of world coordinate to image pixels, parameter by intrinsic
and extrinsic parameters. Also, it optionally compute a by-product: the jacobian matrix containing
contains the derivatives of image pixel points wrt intrinsic and extrinsic parameters.
```

<a id="sym-702422"></a>

## cv::omnidir::projectPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 107 · prototype

```
CV_EXPORTS void cv::omnidir::projectPoints(InputArray objectPoints,OutputArray imagePoints,const Affine3d & affine,InputArray K,double xi,InputArray D,OutputArray jacobian=noArray ())
```

Комментарий исходника

```
@overload
```

<a id="sym-702423"></a>

## cv::omnidir::undistortPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 122 · prototype

```
CV_EXPORTS_W void cv::omnidir::undistortPoints(InputArray distorted,OutputArray undistorted,InputArray K,InputArray D,InputArray xi,InputArray R)
```

Комментарий исходника

```
@brief Undistort 2D image points for omnidirectional camera using CMei's model

@param distorted Array of distorted image points, vector of Vec2f
or 1xN/Nx1 2-channel Mat of type CV_32F, 64F depth is also acceptable
@param K Camera matrix \f$K = \vecthreethree{f_x}{s}{c_x}{0}{f_y}{c_y}{0}{0}{_1}\f$.
@param D Distortion coefficients \f$(k_1, k_2, p_1, p_2)\f$.
@param xi The parameter xi for CMei's model
@param R Rotation trainsform between the original and object space : 3x3 1-channel, or vector: 3x1/1x3
1-channel or 1x1 3-channel
@param undistorted array of normalized object points, vector of Vec2f/Vec2d or 1xN/Nx1 2-channel Mat with the same
depth of distorted points.
```

<a id="sym-702424"></a>

## cv::omnidir::initUndistortRectifyMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 141 · prototype

```
CV_EXPORTS_W void cv::omnidir::initUndistortRectifyMap(InputArray K,InputArray D,InputArray xi,InputArray R,InputArray P,const cv::Size & size,int m1type,OutputArray map1,OutputArray map2,int flags)
```

Комментарий исходника

```
@brief Computes undistortion and rectification maps for omnidirectional camera image transform by a rotation R.
It output two maps that are used for cv::remap(). If D is empty then zero distortion is used,
if R or P is empty then identity matrices are used.

@param K Camera matrix \f$K = \vecthreethree{f_x}{s}{c_x}{0}{f_y}{c_y}{0}{0}{_1}\f$, with depth CV_32F or CV_64F
@param D Input vector of distortion coefficients \f$(k_1, k_2, p_1, p_2)\f$, with depth CV_32F or CV_64F
@param xi The parameter xi for CMei's model
@param R Rotation transform between the original and object space : 3x3 1-channel, or vector: 3x1/1x3, with depth CV_32F or CV_64F
@param P New camera matrix (3x3) or new projection matrix (3x4)
@param size Undistorted image size.
@param m1type Type of the first output map that can be CV_32FC1 or CV_16SC2 . See convertMaps()
for details.
@param map1 The first output map.
@param map2 The second output map.
@param flags Flags indicates the rectification type,  RECTIFY_PERSPECTIVE, RECTIFY_CYLINDRICAL, RECTIFY_LONGLATI and RECTIFY_STEREOGRAPHIC
are supported.
```

<a id="sym-702425"></a>

## cv::omnidir::undistortImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 156 · prototype

```
CV_EXPORTS_W void cv::omnidir::undistortImage(InputArray distorted,OutputArray undistorted,InputArray K,InputArray D,InputArray xi,int flags,InputArray Knew=cv::noArray (),const Size & new_size=Size (),InputArray R=Mat::eye (3,3,CV_64F))
```

Комментарий исходника

```
@brief Undistort omnidirectional images to perspective images

@param distorted The input omnidirectional image.
@param undistorted The output undistorted image.
@param K Camera matrix \f$K = \vecthreethree{f_x}{s}{c_x}{0}{f_y}{c_y}{0}{0}{_1}\f$.
@param D Input vector of distortion coefficients \f$(k_1, k_2, p_1, p_2)\f$.
@param xi The parameter xi for CMei's model.
@param flags Flags indicates the rectification type,  RECTIFY_PERSPECTIVE, RECTIFY_CYLINDRICAL, RECTIFY_LONGLATI and RECTIFY_STEREOGRAPHIC
@param Knew Camera matrix of the distorted image. If it is not assigned, it is just K.
@param new_size The new image size. By default, it is the size of distorted.
@param R Rotation matrix between the input and output images. By default, it is identity matrix.
```

<a id="sym-702426"></a>

## cv::omnidir::calibrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 176 · prototype

```
CV_EXPORTS_W double cv::omnidir::calibrate(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,Size size,InputOutputArray K,InputOutputArray xi,InputOutputArray D,OutputArrayOfArrays rvecs,OutputArrayOfArrays tvecs,int flags,TermCriteria criteria,OutputArray idx=noArray ())
```

Комментарий исходника

```
@brief Perform omnidirectional camera calibration, the default depth of outputs is CV_64F.

@param objectPoints Vector of vector of Vec3f object points in world (pattern) coordinate.
It also can be vector of Mat with size 1xN/Nx1 and type CV_32FC3. Data with depth of 64_F is also acceptable.
@param imagePoints Vector of vector of Vec2f corresponding image points of objectPoints. It must be the same
size and the same type with objectPoints.
@param size Image size of calibration images.
@param K Output calibrated camera matrix.
@param xi Output parameter xi for CMei's model
@param D Output distortion parameters \f$(k_1, k_2, p_1, p_2)\f$
@param rvecs Output rotations for each calibration images
@param tvecs Output translation for each calibration images
@param flags The flags that control calibrate
@param criteria Termination criteria for optimization
@param idx Indices of images that pass initialization, which are really used in calibration. So the size of rvecs is the
same as idx.total().
```

<a id="sym-702427"></a>

## cv::omnidir::stereoCalibrate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 207 · prototype

```
CV_EXPORTS_W double cv::omnidir::stereoCalibrate(InputOutputArrayOfArrays objectPoints,InputOutputArrayOfArrays imagePoints1,InputOutputArrayOfArrays imagePoints2,const Size & imageSize1,const Size & imageSize2,InputOutputArray K1,InputOutputArray xi1,InputOutputArray D1,InputOutputArray K2,InputOutputArray xi2,InputOutputArray D2,OutputArray rvec,OutputArray tvec,OutputArrayOfArrays rvecsL,OutputArrayOfArrays tvecsL,int flags,TermCriteria criteria,OutputArray idx=noArray ())
```

Комментарий исходника

```
@brief Stereo calibration for omnidirectional camera model. It computes the intrinsic parameters for two
cameras and the extrinsic parameters between two cameras. The default depth of outputs is CV_64F.

@param objectPoints Object points in world (pattern) coordinate. Its type is vector<vector<Vec3f> >.
It also can be vector of Mat with size 1xN/Nx1 and type CV_32FC3. Data with depth of 64_F is also acceptable.
@param imagePoints1 The corresponding image points of the first camera, with type vector<vector<Vec2f> >.
It must be the same size and the same type as objectPoints.
@param imagePoints2 The corresponding image points of the second camera, with type vector<vector<Vec2f> >.
It must be the same size and the same type as objectPoints.
@param imageSize1 Image size of calibration images of the first camera.
@param imageSize2 Image size of calibration images of the second camera.
@param K1 Output camera matrix for the first camera.
@param xi1 Output parameter xi of Mei's model for the first camera
@param D1 Output distortion parameters \f$(k_1, k_2, p_1, p_2)\f$ for the first camera
@param K2 Output camera matrix for the first camera.
@param xi2 Output parameter xi of CMei's model for the second camera
@param D2 Output distortion parameters \f$(k_1, k_2, p_1, p_2)\f$ for the second camera
@param rvec Output rotation between the first and second camera
@param tvec Output translation between the first and second camera
@param rvecsL Output rotation for each image of the first camera
@param tvecsL Output translation for each image of the first camera
@param flags The flags that control stereoCalibrate
@param criteria Termination criteria for optimization
@param idx Indices of image pairs that pass initialization, which are really used in calibration. So the size of rvecs is the
same as idx.total().
@
```

<a id="sym-702428"></a>

## cv::omnidir::stereoRectify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 218 · prototype

```
CV_EXPORTS_W void cv::omnidir::stereoRectify(InputArray R,InputArray T,OutputArray R1,OutputArray R2)
```

Комментарий исходника

```
@brief Stereo rectification for omnidirectional camera model. It computes the rectification rotations for two cameras

@param R Rotation between the first and second camera
@param T Translation between the first and second camera
@param R1 Output 3x3 rotation matrix for the first camera
@param R2 Output 3x3 rotation matrix for the second camera
```

<a id="sym-702429"></a>

## cv::omnidir::stereoReconstruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 243 · prototype

```
CV_EXPORTS_W void cv::omnidir::stereoReconstruct(InputArray image1,InputArray image2,InputArray K1,InputArray D1,InputArray xi1,InputArray K2,InputArray D2,InputArray xi2,InputArray R,InputArray T,int flag,int numDisparities,int SADWindowSize,OutputArray disparity,OutputArray image1Rec,OutputArray image2Rec,const Size & newSize=Size (),InputArray Knew=cv::noArray (),OutputArray pointCloud=cv::noArray (),int pointType=XYZRGB)
```

Комментарий исходника

```
@brief Stereo 3D reconstruction from a pair of images

@param image1 The first input image
@param image2 The second input image
@param K1 Input camera matrix of the first camera
@param D1 Input distortion parameters \f$(k_1, k_2, p_1, p_2)\f$ for the first camera
@param xi1 Input parameter xi for the first camera for CMei's model
@param K2 Input camera matrix of the second camera
@param D2 Input distortion parameters \f$(k_1, k_2, p_1, p_2)\f$ for the second camera
@param xi2 Input parameter xi for the second camera for CMei's model
@param R Rotation between the first and second camera
@param T Translation between the first and second camera
@param flag Flag of rectification type, RECTIFY_PERSPECTIVE or RECTIFY_LONGLATI
@param numDisparities The parameter 'numDisparities' in StereoSGBM, see StereoSGBM for details.
@param SADWindowSize The parameter 'SADWindowSize' in StereoSGBM, see StereoSGBM for details.
@param disparity Disparity map generated by stereo matching
@param image1Rec Rectified image of the first image
@param image2Rec rectified image of the second image
@param newSize Image size of rectified image, see omnidir::undistortImage
@param Knew New camera matrix of rectified image, see omnidir::undistortImage
@param pointCloud Point cloud of 3D reconstruction, with type CV_64FC3
@param pointType Point cloud type, it can be XYZRGB or XYZ
```

<a id="sym-702430"></a>

## cv::omnidir::internal::initializeCalibration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 250 · prototype

```
void cv::omnidir::internal::initializeCalibration(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,Size size,OutputArrayOfArrays omAll,OutputArrayOfArrays tAll,OutputArray K,double & xi,OutputArray idx=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-702431"></a>

## cv::omnidir::internal::initializeStereoCalibration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 253 · prototype

```
void cv::omnidir::internal::initializeStereoCalibration(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints1,InputArrayOfArrays imagePoints2,const Size & size1,const Size & size2,OutputArray om,OutputArray T,OutputArrayOfArrays omL,OutputArrayOfArrays tL,OutputArray K1,OutputArray D1,OutputArray K2,OutputArray D2,double & xi1,double & xi2,int flags,OutputArray idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702432"></a>

## cv::omnidir::internal::computeJacobian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 257 · prototype

```
void cv::omnidir::internal::computeJacobian(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,InputArray parameters,Mat & JTJ_inv,Mat & JTE,int flags,double epsilon)
```

Реализация для этой записи пока не установлена.

<a id="sym-702433"></a>

## cv::omnidir::internal::computeJacobianStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 260 · prototype

```
void cv::omnidir::internal::computeJacobianStereo(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints1,InputArrayOfArrays imagePoints2,InputArray parameters,Mat & JTJ_inv,Mat & JTE,int flags,double epsilon)
```

Реализация для этой записи пока не установлена.

<a id="sym-702434"></a>

## cv::omnidir::internal::encodeParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 263 · prototype

```
void cv::omnidir::internal::encodeParameters(InputArray K,InputArrayOfArrays omAll,InputArrayOfArrays tAll,InputArray distoaration,double xi,OutputArray parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-702435"></a>

## cv::omnidir::internal::encodeParametersStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 265 · prototype

```
void cv::omnidir::internal::encodeParametersStereo(InputArray K1,InputArray K2,InputArray om,InputArray T,InputArrayOfArrays omL,InputArrayOfArrays tL,InputArray D1,InputArray D2,double xi1,double xi2,OutputArray parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-702436"></a>

## cv::omnidir::internal::decodeParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 268 · prototype

```
void cv::omnidir::internal::decodeParameters(InputArray paramsters,OutputArray K,OutputArrayOfArrays omAll,OutputArrayOfArrays tAll,OutputArray distoration,double & xi)
```

Реализация для этой записи пока не установлена.

<a id="sym-702437"></a>

## cv::omnidir::internal::decodeParametersStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 270 · prototype

```
void cv::omnidir::internal::decodeParametersStereo(InputArray parameters,OutputArray K1,OutputArray K2,OutputArray om,OutputArray T,OutputArrayOfArrays omL,OutputArrayOfArrays tL,OutputArray D1,OutputArray D2,double & xi1,double & xi2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702438"></a>

## cv::omnidir::internal::estimateUncertainties

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 273 · prototype

```
void cv::omnidir::internal::estimateUncertainties(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,InputArray parameters,Mat & errors,Vec2d & std_error,double & rms,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-702439"></a>

## cv::omnidir::internal::estimateUncertaintiesStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 275 · prototype

```
void cv::omnidir::internal::estimateUncertaintiesStereo(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints1,InputArrayOfArrays imagePoints2,InputArray parameters,Mat & errors,Vec2d & std_error,double & rms,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-702440"></a>

## cv::omnidir::internal::computeMeanReproErr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 278 · prototype

```
double cv::omnidir::internal::computeMeanReproErr(InputArrayOfArrays imagePoints,InputArrayOfArrays proImagePoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-702441"></a>

## cv::omnidir::internal::computeMeanReproErr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 280 · prototype

```
double cv::omnidir::internal::computeMeanReproErr(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints,InputArray K,InputArray D,double xi,InputArrayOfArrays omAll,InputArrayOfArrays tAll)
```

Реализация для этой записи пока не установлена.

<a id="sym-702442"></a>

## cv::omnidir::internal::computeMeanReproErrStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 283 · prototype

```
double cv::omnidir::internal::computeMeanReproErrStereo(InputArrayOfArrays objectPoints,InputArrayOfArrays imagePoints1,InputArrayOfArrays imagePoints2,InputArray K1,InputArray K2,InputArray D1,InputArray D2,double xi1,double xi2,InputArray om,InputArray T,InputArrayOfArrays omL,InputArrayOfArrays TL)
```

Реализация для этой записи пока не установлена.

<a id="sym-702443"></a>

## cv::omnidir::internal::subMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 286 · prototype

```
void cv::omnidir::internal::subMatrix(const Mat & src,Mat & dst,const std::vector<int> & cols,const std::vector<int> & rows)
```

Реализация для этой записи пока не установлена.

<a id="sym-702444"></a>

## cv::omnidir::internal::flags2idx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 288 · prototype

```
void cv::omnidir::internal::flags2idx(int flags,std::vector<int> & idx,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-702445"></a>

## cv::omnidir::internal::flags2idxStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 290 · prototype

```
void cv::omnidir::internal::flags2idxStereo(int flags,std::vector<int> & idx,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-702446"></a>

## cv::omnidir::internal::fillFixed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 292 · prototype

```
void cv::omnidir::internal::fillFixed(Mat & G,int flags,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-702447"></a>

## cv::omnidir::internal::fillFixedStereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 294 · prototype

```
void cv::omnidir::internal::fillFixedStereo(Mat & G,int flags,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-702448"></a>

## cv::omnidir::internal::findMedian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 296 · prototype

```
double cv::omnidir::internal::findMedian(const Mat & row)
```

Реализация для этой записи пока не установлена.

<a id="sym-702449"></a>

## cv::omnidir::internal::findMedian3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 298 · prototype

```
Vec3d cv::omnidir::internal::findMedian3(InputArray mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-702450"></a>

## cv::omnidir::internal::getInterset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 300 · prototype

```
void cv::omnidir::internal::getInterset(InputArray idx1,InputArray idx2,OutputArray inter1,OutputArray inter2,OutputArray inter_ori)
```

Реализация для этой записи пока не установлена.

<a id="sym-702451"></a>

## cv::omnidir::internal::compose_motion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/omnidir.hpp, строка 302 · prototype

```
void cv::omnidir::internal::compose_motion(InputArray _om1,InputArray _T1,InputArray _om2,InputArray _T2,Mat & om3,Mat & T3,Mat & dom3dom1,Mat & dom3dT1,Mat & dom3dom2,Mat & dom3dT2,Mat & dT3dom1,Mat & dT3dT1,Mat & dT3dom2,Mat & dT3dT2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702452"></a>

## cv::randpattern::RandomPatternCornerFinder::RandomPatternCornerFinder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 80 · prototype

```
cv::randpattern::RandomPatternCornerFinder::RandomPatternCornerFinder(float patternWidth,float patternHeight,int nminiMatch=20,int depth=CV_32F,int verbose=0,int showExtraction=0,Ptr<FeatureDetector> detector=AKAZE::create (AKAZE::DESCRIPTOR_MLDB,0,3,0.005f),Ptr<DescriptorExtractor> descriptor=AKAZE::create (AKAZE::DESCRIPTOR_MLDB,0,3,0.005f),Ptr<DescriptorMatcher> matcher=DescriptorMatcher::create ("BruteForce-L1"))
```

Комментарий исходника

```
@brief Construct RandomPatternCornerFinder object

@param patternWidth the real width of "random" pattern in a user defined unit.
@param patternHeight the real height of "random" pattern in a user defined unit.
@param nMiniMatch number of minimal matches, otherwise that image is abandoned
@depth depth of output objectPoints and imagePoints, set it to be CV_32F or CV_64F.
@showExtraction whether show feature extraction, 0 for no and 1 for yes.
@detector feature detector to detect feature points in pattern and images.
@descriptor feature descriptor.
@matcher feature matcher.
```

<a id="sym-702453"></a>

## cv::randpattern::RandomPatternCornerFinder::loadPattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 89 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::loadPattern(const cv::Mat & patternImage)
```

Комментарий исходника

```
@brief Load pattern image and compute features for pattern
@param patternImage image for "random" pattern generated by RandomPatternGenerator, run it first.
```

<a id="sym-702454"></a>

## cv::randpattern::RandomPatternCornerFinder::loadPattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 96 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::loadPattern(const cv::Mat & patternImage,const std::vector<cv::KeyPoint> & patternKeyPoints,const cv::Mat & patternDescriptors)
```

Комментарий исходника

```
@brief Load pattern and features
@param patternImage image for "random" pattern generated by RandomPatternGenerator, run it first.
@param patternKeyPoints keyPoints created from a FeatureDetector.
@param patternDescriptors descriptors created from a DescriptorExtractor.
```

<a id="sym-702455"></a>

## cv::randpattern::RandomPatternCornerFinder::computeObjectImagePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 105 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::computeObjectImagePoints(std::vector<cv::Mat> inputImages)
```

Комментарий исходника

```
@brief Compute matched object points and image points which are used for calibration
The objectPoints (3D) and imagePoints (2D) are stored inside the class. Run getObjectPoints()
and getImagePoints() to get them.

@param inputImages vector of 8-bit grayscale images containing "random" pattern
that are used for calibration.
```

<a id="sym-702456"></a>

## cv::randpattern::RandomPatternCornerFinder::computeObjectImagePointsForSingle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 114 · prototype

```
std::vector<cv::Mat> cv::randpattern::RandomPatternCornerFinder::computeObjectImagePointsForSingle(cv::Mat inputImage)
```

Комментарий исходника

```
@brief Compute object and image points for a single image. It returns a vector<Mat> that
the first element stores the imagePoints and the second one stores the objectPoints.

@param inputImage single input image for calibration
```

<a id="sym-702457"></a>

## cv::randpattern::RandomPatternCornerFinder::getObjectPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 118 · prototype

```
const std::vector<cv::Mat> & cv::randpattern::RandomPatternCornerFinder::getObjectPoints()
```

Комментарий исходника

```
@brief Get object(3D) points
```

<a id="sym-702458"></a>

## cv::randpattern::RandomPatternCornerFinder::getImagePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 122 · prototype

```
const std::vector<cv::Mat> & cv::randpattern::RandomPatternCornerFinder::getImagePoints()
```

Комментарий исходника

```
@brief and image(2D) points
```

<a id="sym-702459"></a>

## cv::randpattern::RandomPatternCornerFinder::keyPoints2MatchedLocation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 141 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::keyPoints2MatchedLocation(const std::vector<cv::KeyPoint> & imageKeypoints,const std::vector<cv::KeyPoint> & patternKeypoints,const std::vector<cv::DMatch> matchces,cv::Mat & matchedImagelocation,cv::Mat & matchedPatternLocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-702460"></a>

## cv::randpattern::RandomPatternCornerFinder::getFilteredLocation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 144 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::getFilteredLocation(cv::Mat & imageKeypoints,cv::Mat & patternKeypoints,const cv::Mat mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-702461"></a>

## cv::randpattern::RandomPatternCornerFinder::getObjectImagePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 145 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::getObjectImagePoints(const cv::Mat & imageKeypoints,const cv::Mat & patternKeypoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-702462"></a>

## cv::randpattern::RandomPatternCornerFinder::crossCheckMatching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 146 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::crossCheckMatching(cv::Ptr<DescriptorMatcher> & descriptorMatcher,const Mat & descriptors1,const Mat & descriptors2,std::vector<DMatch> & filteredMatches12,int knn=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-702463"></a>

## cv::randpattern::RandomPatternCornerFinder::drawCorrespondence

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 149 · prototype

```
void cv::randpattern::RandomPatternCornerFinder::drawCorrespondence(const Mat & image1,const std::vector<cv::KeyPoint> keypoint1,const Mat & image2,const std::vector<cv::KeyPoint> keypoint2,const std::vector<cv::DMatch> matchces,const Mat & mask1,const Mat & mask2,const int step)
```

Реализация для этой записи пока не установлена.

<a id="sym-702464"></a>

## cv::randpattern::RandomPatternGenerator::RandomPatternGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 168 · prototype

```
cv::randpattern::RandomPatternGenerator::RandomPatternGenerator(int imageWidth,int imageHeight)
```

Комментарий исходника

```
@brief Construct RandomPatternGenerator

@param imageWidth image width of the generated pattern image
@param imageHeight image height of the generated pattern image
```

<a id="sym-702465"></a>

## cv::randpattern::RandomPatternGenerator::generatePattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 172 · prototype

```
void cv::randpattern::RandomPatternGenerator::generatePattern()
```

Комментарий исходника

```
@brief Generate pattern
```

<a id="sym-702466"></a>

## cv::randpattern::RandomPatternGenerator::getPattern

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ccalib/randpattern.hpp, строка 175 · prototype

```
cv::Mat cv::randpattern::RandomPatternGenerator::getPattern()
```

Комментарий исходника

```
@brief Get pattern
```

<a id="sym-702467"></a>

## cv::Exception::Exception

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 124 · prototype

```
cv::Exception::Exception()
```

Комментарий исходника

```
!
Default constructor
```

<a id="sym-702468"></a>

## cv::Exception::Exception

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 129 · prototype

```
cv::Exception::Exception(int _code,const String & _err,const String & _func,const String & _file,int _line)
```

Комментарий исходника

```
!
Full constructor. Normally the constructor is not called explicitly.
Instead, the macros CV_Error(), CV_Error_() and CV_Assert() are used.
```

<a id="sym-702469"></a>

## cv::Exception::~Exception

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 130 · prototype

```
cv::Exception::~Exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-702470"></a>

## cv::Exception::what

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 135 · prototype

```
const char * cv::Exception::what() const
```

Комментарий исходника

```
!
\return the error description and the context as a text string.
```

<a id="sym-702471"></a>

## cv::Exception::formatMessage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 136 · prototype

```
void cv::Exception::formatMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-702472"></a>

## cv::error

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 155 · prototype

```
CV_EXPORTS CV_NORETURN void cv::error(const Exception & exc)
```

Комментарий исходника

```
! @brief Signals an error and raises the exception.

By default the function prints information about the error to stderr,
then it either stops if cv::setBreakOnError() had been called before or raises the exception.
It is possible to alternate error processing by using #redirectError().
@param exc the exception raisen.
@deprecated drop this version
```

<a id="sym-702473"></a>

## cv::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 240 · prototype

```
CV_EXPORTS void cv::swap(Mat & a,Mat & b)
```

Комментарий исходника

```
@brief Swaps two matrices
```

<a id="sym-702474"></a>

## cv::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 242 · prototype

```
CV_EXPORTS void cv::swap(UMat & a,UMat & b)
```

Комментарий исходника

```
@overload
```

<a id="sym-702475"></a>

## cv::borderInterpolate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 270 · prototype

```
CV_EXPORTS_W int cv::borderInterpolate(int p,int len,int borderType)
```

Комментарий исходника

```
@brief Computes the source location of an extrapolated pixel.

The function computes and returns the coordinate of a donor pixel corresponding to the specified
extrapolated pixel when using the specified extrapolation border mode. For example, if you use
cv::BORDER_WRAP mode in the horizontal direction, cv::BORDER_REFLECT_101 in the vertical direction and
want to compute value of the "virtual" pixel Point(-5, 100) in a floating-point image img , it
looks like:
@code{.cpp}
float val = img.at<float>(borderInterpolate(100, img.rows, cv::BORDER_REFLECT_101),
borderInterpolate(-5, img.cols, cv::BORDER_WRAP));
@endcode
Normally, the function is not called directly. It is used inside filtering functions and also in
copyMakeBorder.
@param p 0-based coordinate of the extrapolated pixel along one of the axes, likely \<0 or \>= len
@param len Length of the array along the corresponding axis.
@param borderType Border type, one of the #BorderTypes, except for #BORDER_TRANSPARENT and
#BORDER_ISOLATED . When borderType==#BORDER_CONSTANT , the function always returns -1, regardless
of p and len.

@sa copyMakeBorder
```

<a id="sym-702476"></a>

## cv::copyMakeBorder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 320 · prototype

```
CV_EXPORTS_W void cv::copyMakeBorder(InputArray src,OutputArray dst,int top,int bottom,int left,int right,int borderType,const Scalar & value=Scalar ())
```

Комментарий исходника

```
@brief Forms a border around an image.

The function copies the source image into the middle of the destination image. The areas to the
left, to the right, above and below the copied source image will be filled with extrapolated
pixels. This is not what filtering functions based on it do (they extrapolate pixels on-fly), but
what other more complex functions, including your own, may do to simplify image boundary handling.

The function supports the mode when src is already in the middle of dst . In this case, the
function does not copy src itself but simply constructs the border, for example:

@code{.cpp}
// let border be the same in all directions
int border=2;
// constructs a larger image to fit both the image and the border
Mat gray_buf(rgb.rows + border*2, rgb.cols + border*2, rgb.depth());
// select the middle part of it w/o copying data
Mat gray(gray_canvas, Rect(border, border, rgb.cols, rgb.rows));
// convert image from RGB to grayscale
cvtColor(rgb, gray, COLOR_RGB2GRAY);
// form a border in-place
copyMakeBorder(gray, gray_buf, border, border,
border, border, BORDER_REPLICATE);
// now do some custom filtering ...
...
@endcode
@note When the source image is a part (ROI) of a bigger image, the function will try to use the
pixels outside of the ROI to form a border. To disable this feature and always do extrapolation, as
if src was not a ROI, use borderType | #BORDER_ISOLATED.

@param src Source image.
@param dst Destination image of the same type as src and the size Size(src.cols+left+right,
src.rows+top+bottom) .
@param top the top pixels
@param bottom the bottom pixels
@param left the left pixels
@param right Parameter specifying how many pixels in each direction from the source image rectangle
to extrapolate. For example, top=1, bottom=1, left=1, right=1 mean that 1 pixel-wide border needs
to be built.
@param borderType Border type. See borderInterpolate for details.
@param value Border value if borderType==BORDER_CONSTANT .

@sa  borderInterpolate
```

<a id="sym-702477"></a>

## cv::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 360 · prototype

```
CV_EXPORTS_W void cv::add(InputArray src1,InputArray src2,OutputArray dst,InputArray mask=noArray (),int dtype=-1)
```

Комментарий исходника

```
@brief Calculates the per-element sum of two arrays or an array and a scalar.

The function add calculates:
- Sum of two arrays when both input arrays have the same size and the same number of channels:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1}(I) +  \texttt{src2}(I)) \quad \texttt{if mask}(I) \ne0\f]
- Sum of an array and a scalar when src2 is constructed from Scalar or has the same number of
elements as `src1.channels()`:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1}(I) +  \texttt{src2} ) \quad \texttt{if mask}(I) \ne0\f]
- Sum of a scalar and an array when src1 is constructed from Scalar or has the same number of
elements as `src2.channels()`:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1} +  \texttt{src2}(I) ) \quad \texttt{if mask}(I) \ne0\f]
where `I` is a multi-dimensional index of array elements. In case of multi-channel arrays, each
channel is processed independently.

The first function in the list above can be replaced with matrix expressions:
@code{.cpp}
dst = src1 + src2;
dst += src1; // equivalent to add(dst, src1, dst);
@endcode
The input arrays and the output array can all have the same or different depths. For example, you
can add a 16-bit unsigned array to a 8-bit signed array and store the sum as a 32-bit
floating-point array. Depth of the output array is determined by the dtype parameter. In the second
and third cases above, as well as in the first case, when src1.depth() == src2.depth(), dtype can
be set to the default -1. In this case, the output array will have the same depth as the input
array, be it src1, src2 or both.
@note Saturation is not applied when the output array has the depth CV_32S. You may even get
result of an incorrect sign in the case of overflow.
@param src1 first input array or a scalar.
@param src2 second input array or a scalar.
@param dst output array that has the same size and number of channels as the input array(s); the
depth is defined by dtype or src1/src2.
@param mask optional operation mask - 8-bit single channel array, that specifies elements of the
output array to be changed.
@param dtype optional depth of the output array (see the discussion below).
@sa subtract, addWeighted, scaleAdd, Mat::convertTo
```

<a id="sym-702478"></a>

## cv::subtract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 400 · prototype

```
CV_EXPORTS_W void cv::subtract(InputArray src1,InputArray src2,OutputArray dst,InputArray mask=noArray (),int dtype=-1)
```

Комментарий исходника

```
@brief Calculates the per-element difference between two arrays or array and a scalar.

The function subtract calculates:
- Difference between two arrays, when both input arrays have the same size and the same number of
channels:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1}(I) -  \texttt{src2}(I)) \quad \texttt{if mask}(I) \ne0\f]
- Difference between an array and a scalar, when src2 is constructed from Scalar or has the same
number of elements as `src1.channels()`:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1}(I) -  \texttt{src2} ) \quad \texttt{if mask}(I) \ne0\f]
- Difference between a scalar and an array, when src1 is constructed from Scalar or has the same
number of elements as `src2.channels()`:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src1} -  \texttt{src2}(I) ) \quad \texttt{if mask}(I) \ne0\f]
- The reverse difference between a scalar and an array in the case of `SubRS`:
\f[\texttt{dst}(I) =  \texttt{saturate} ( \texttt{src2} -  \texttt{src1}(I) ) \quad \texttt{if mask}(I) \ne0\f]
where I is a multi-dimensional index of array elements. In case of multi-channel arrays, each
channel is processed independently.

The first function in the list above can be replaced with matrix expressions:
@code{.cpp}
dst = src1 - src2;
dst -= src1; // equivalent to subtract(dst, src1, dst);
@endcode
The input arrays and the output array can all have the same or different depths. For example, you
can subtract to 8-bit unsigned arrays and store the difference in a 16-bit signed array. Depth of
the output array is determined by dtype parameter. In the second and third cases above, as well as
in the first case, when src1.depth() == src2.depth(), dtype can be set to the default -1. In this
case the output array will have the same depth as the input array, be it src1, src2 or both.
@note Saturation is not applied when the output array has the depth CV_32S. You may even get
result of an incorrect sign in the case of overflow.
@param src1 first input array or a scalar.
@param src2 second input array or a scalar.
@param dst output array of the same size and the same number of channels as the input array.
@param mask optional operation mask; this is an 8-bit single channel array that specifies elements
of the output array to be changed.
@param dtype optional depth of the output array
@sa  add, addWeighted, scaleAdd, Mat::convertTo
```

<a id="sym-702479"></a>

## cv::multiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 425 · prototype

```
CV_EXPORTS_W void cv::multiply(InputArray src1,InputArray src2,OutputArray dst,double scale=1,int dtype=-1)
```

Комментарий исходника

```
@brief Calculates the per-element scaled product of two arrays.

The function multiply calculates the per-element product of two arrays:

\f[\texttt{dst} (I)= \texttt{saturate} ( \texttt{scale} \cdot \texttt{src1} (I)  \cdot \texttt{src2} (I))\f]

There is also a @ref MatrixExpressions -friendly variant of the first function. See Mat::mul .

For a not-per-element matrix product, see gemm .

@note Saturation is not applied when the output array has the depth
CV_32S. You may even get result of an incorrect sign in the case of
overflow.
@param src1 first input array.
@param src2 second input array of the same size and the same type as src1.
@param dst output array of the same size and type as src1.
@param scale optional scale factor.
@param dtype optional depth of the output array
@sa add, subtract, divide, scaleAdd, addWeighted, accumulate, accumulateProduct, accumulateSquare,
Mat::convertTo
```

<a id="sym-702480"></a>

## cv::divide

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 453 · prototype

```
CV_EXPORTS_W void cv::divide(InputArray src1,InputArray src2,OutputArray dst,double scale=1,int dtype=-1)
```

Комментарий исходника

```
@brief Performs per-element division of two arrays or a scalar by an array.

The function cv::divide divides one array by another:
\f[\texttt{dst(I) = saturate(src1(I)*scale/src2(I))}\f]
or a scalar by an array when there is no src1 :
\f[\texttt{dst(I) = saturate(scale/src2(I))}\f]

Different channels of multi-channel arrays are processed independently.

For integer types when src2(I) is zero, dst(I) will also be zero.

@note In case of floating point data there is no special defined behavior for zero src2(I) values.
Regular floating-point division is used.
Expect correct IEEE-754 behaviour for floating-point data (with NaN, Inf result values).

@note Saturation is not applied when the output array has the depth CV_32S. You may even get
result of an incorrect sign in the case of overflow.
@param src1 first input array.
@param src2 second input array of the same size and type as src1.
@param scale scalar factor.
@param dst output array of the same size and type as src2.
@param dtype optional depth of the output array; if -1, dst will have depth src2.depth(), but in
case of an array-by-array division, you can only pass -1 when src1.depth()==src2.depth().
@sa  multiply, add, subtract
```

<a id="sym-702481"></a>

## cv::divide

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 457 · prototype

```
CV_EXPORTS_W void cv::divide(double scale,InputArray src2,OutputArray dst,int dtype=-1)
```

Комментарий исходника

```
@overload
```

<a id="sym-702482"></a>

## cv::scaleAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 478 · prototype

```
CV_EXPORTS_W void cv::scaleAdd(InputArray src1,double alpha,InputArray src2,OutputArray dst)
```

Комментарий исходника

```
@brief Calculates the sum of a scaled array and another array.

The function scaleAdd is one of the classical primitive linear algebra operations, known as DAXPY
or SAXPY in [BLAS](http://en.wikipedia.org/wiki/Basic_Linear_Algebra_Subprograms). It calculates
the sum of a scaled array and another array:
\f[\texttt{dst} (I)= \texttt{scale} \cdot \texttt{src1} (I) +  \texttt{src2} (I)\f]
The function can also be emulated with a matrix expression, for example:
@code{.cpp}
Mat A(3, 3, CV_64F);
...
A.row(0) = A.row(1)*2 + A.row(2);
@endcode
@param src1 first input array.
@param alpha scale factor for the first array.
@param src2 second input array of the same size and type as src1.
@param dst output array of the same size and type as src1.
@sa add, addWeighted, subtract, Mat::dot, Mat::convertTo
```

<a id="sym-702483"></a>

## cv::addWeighted

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 506 · prototype

```
CV_EXPORTS_W void cv::addWeighted(InputArray src1,double alpha,InputArray src2,double beta,double gamma,OutputArray dst,int dtype=-1)
```

Комментарий исходника

```
@brief Calculates the weighted sum of two arrays.

The function addWeighted calculates the weighted sum of two arrays as follows:
\f[\texttt{dst} (I)= \texttt{saturate} ( \texttt{src1} (I)* \texttt{alpha} +  \texttt{src2} (I)* \texttt{beta} +  \texttt{gamma} )\f]
where I is a multi-dimensional index of array elements. In case of multi-channel arrays, each
channel is processed independently.
The function can be replaced with a matrix expression:
@code{.cpp}
dst = src1*alpha + src2*beta + gamma;
@endcode
@note Saturation is not applied when the output array has the depth CV_32S. You may even get
result of an incorrect sign in the case of overflow.
@param src1 first input array.
@param alpha weight of the first array elements.
@param src2 second input array of the same size and channel number as src1.
@param beta weight of the second array elements.
@param gamma scalar added to each sum.
@param dst output array that has the same size and number of channels as the input arrays.
@param dtype optional depth of the output array; when both input arrays have the same depth, dtype
can be set to -1, which will be equivalent to src1.depth().
@sa  add, subtract, scaleAdd, Mat::convertTo
```

<a id="sym-702484"></a>

## cv::convertScaleAbs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 534 · prototype

```
CV_EXPORTS_W void cv::convertScaleAbs(InputArray src,OutputArray dst,double alpha=1,double beta=0)
```

Комментарий исходника

```
@brief Scales, calculates absolute values, and converts the result to 8-bit.

On each element of the input array, the function convertScaleAbs
performs three operations sequentially: scaling, taking an absolute
value, conversion to an unsigned 8-bit type:
\f[\texttt{dst} (I)= \texttt{saturate\_cast<uchar>} (| \texttt{src} (I)* \texttt{alpha} +  \texttt{beta} |)\f]
In case of multi-channel arrays, the function processes each channel
independently. When the output is not 8-bit, the operation can be
emulated by calling the Mat::convertTo method (or by using matrix
expressions) and then by calculating an absolute value of the result.
For example:
@code{.cpp}
Mat_<float> A(30,30);
randu(A, Scalar(-100), Scalar(100));
Mat_<float> B = A*5 + 3;
B = abs(B);
// Mat_<float> B = abs(A*5+3) will also do the job,
// but it will allocate a temporary matrix
@endcode
@param src input array.
@param dst output array.
@param alpha optional scale factor.
@param beta optional delta added to the scaled values.
@sa  Mat::convertTo, cv::abs(const Mat&)
```

<a id="sym-702485"></a>

## cv::convertFp16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 547 · prototype

```
CV_EXPORTS_W void cv::convertFp16(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Converts an array to half precision floating number.

This function converts FP32 (single precision floating point) from/to FP16 (half precision floating point). CV_16S format is used to represent FP16 data.
There are two use modes (src -> dst): CV_32F -> CV_16S and CV_16S -> CV_32F. The input array has to have type of CV_32F or
CV_16S to represent the bit depth. If the input array is neither of them, the function will raise an error.
The format of half precision floating point is defined in IEEE 754-2008.

@param src input array.
@param dst output array.
```

<a id="sym-702486"></a>

## cv::LUT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 563 · prototype

```
CV_EXPORTS_W void cv::LUT(InputArray src,InputArray lut,OutputArray dst)
```

Комментарий исходника

```
@brief Performs a look-up table transform of an array.

The function LUT fills the output array with values from the look-up table. Indices of the entries
are taken from the input array. That is, the function processes each element of src as follows:
\f[\texttt{dst} (I)  \leftarrow \texttt{lut(src(I) + d)}\f]
where
\f[d =  \fork{0}{if \(\texttt{src}\) has depth \(\texttt{CV_8U}\)}{128}{if \(\texttt{src}\) has depth \(\texttt{CV_8S}\)}\f]
@param src input array of 8-bit elements.
@param lut look-up table of 256 elements; in case of multi-channel input array, the table should
either have a single channel (in this case the same table is used for all channels) or the same
number of channels as in the input array.
@param dst output array of the same size and number of channels as src, and the same depth as lut.
@sa  convertScaleAbs, Mat::convertTo
```

<a id="sym-702487"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 572 · prototype

```
cv::CV_EXPORTS_AS(sumElems)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Calculates the sum of array elements.

The function cv::sum calculates and returns the sum of array elements,
independently for each channel.
@param src input array that must have from 1 to 4 channels.
@sa  countNonZero, mean, meanStdDev, norm, minMaxLoc, reduce
```

<a id="sym-702488"></a>

## cv::countNonZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 581 · prototype

```
CV_EXPORTS_W int cv::countNonZero(InputArray src)
```

Комментарий исходника

```
@brief Counts non-zero array elements.

The function returns the number of non-zero elements in src :
\f[\sum _{I: \; \texttt{src} (I) \ne0 } 1\f]
@param src single-channel array.
@sa  mean, meanStdDev, norm, minMaxLoc, calcCovarMatrix
```

<a id="sym-702489"></a>

## cv::findNonZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 609 · prototype

```
CV_EXPORTS_W void cv::findNonZero(InputArray src,OutputArray idx)
```

Комментарий исходника

```
@brief Returns the list of locations of non-zero pixels

Given a binary matrix (likely returned from an operation such
as threshold(), compare(), >, ==, etc, return all of
the non-zero indices as a cv::Mat or std::vector<cv::Point> (x,y)
For example:
@code{.cpp}
cv::Mat binaryImage; // input, binary image
cv::Mat locations;   // output, locations of non-zero pixels
cv::findNonZero(binaryImage, locations);

// access pixel coordinates
Point pnt = locations.at<Point>(i);
@endcode
or
@code{.cpp}
cv::Mat binaryImage; // input, binary image
vector<Point> locations;   // output, locations of non-zero pixels
cv::findNonZero(binaryImage, locations);

// access pixel coordinates
Point pnt = locations[i];
@endcode
@param src single-channel array
@param idx the output array, type of cv::Mat or std::vector<Point>, corresponding to non-zero indices in the input
```

<a id="sym-702490"></a>

## cv::mean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 622 · prototype

```
CV_EXPORTS_W Scalar cv::mean(InputArray src,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates an average (mean) of array elements.

The function cv::mean calculates the mean value M of array elements,
independently for each channel, and return it:
\f[\begin{array}{l} N =  \sum _{I: \; \texttt{mask} (I) \ne 0} 1 \\ M_c =  \left ( \sum _{I: \; \texttt{mask} (I) \ne 0}{ \texttt{mtx} (I)_c} \right )/N \end{array}\f]
When all the mask elements are 0's, the function returns Scalar::all(0)
@param src input array that should have from 1 to 4 channels so that the result can be stored in
Scalar_ .
@param mask optional operation mask.
@sa  countNonZero, meanStdDev, norm, minMaxLoc
```

<a id="sym-702491"></a>

## cv::meanStdDev

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 644 · prototype

```
CV_EXPORTS_W void cv::meanStdDev(InputArray src,OutputArray mean,OutputArray stddev,InputArray mask=noArray ())
```

Комментарий исходника

```
Calculates a mean and standard deviation of array elements.

The function cv::meanStdDev calculates the mean and the standard deviation M
of array elements independently for each channel and returns it via the
output parameters:
\f[\begin{array}{l} N =  \sum _{I, \texttt{mask} (I)  \ne 0} 1 \\ \texttt{mean} _c =  \frac{\sum_{ I: \; \texttt{mask}(I) \ne 0} \texttt{src} (I)_c}{N} \\ \texttt{stddev} _c =  \sqrt{\frac{\sum_{ I: \; \texttt{mask}(I) \ne 0} \left ( \texttt{src} (I)_c -  \texttt{mean} _c \right )^2}{N}} \end{array}\f]
When all the mask elements are 0's, the function returns
mean=stddev=Scalar::all(0).
@note The calculated standard deviation is only the diagonal of the
complete normalized covariance matrix. If the full matrix is needed, you
can reshape the multi-channel array M x N to the single-channel array
M\*N x mtx.channels() (only possible when the matrix is continuous) and
then pass the matrix to calcCovarMatrix .
@param src input array that should have from 1 to 4 channels so that the results can be stored in
Scalar_ 's.
@param mean output parameter: calculated mean value.
@param stddev output parameter: calculated standard deviation.
@param mask optional operation mask.
@sa  countNonZero, mean, norm, minMaxLoc, calcCovarMatrix
```

<a id="sym-702492"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 683 · prototype

```
CV_EXPORTS_W double cv::norm(InputArray src1,int normType=NORM_L2,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates the  absolute norm of an array.

This version of #norm calculates the absolute norm of src1. The type of norm to calculate is specified using #NormTypes.

As example for one array consider the function \f$r(x)= \begin{pmatrix} x \\ 1-x \end{pmatrix}, x \in [-1;1]\f$.
The \f$ L_{1}, L_{2} \f$ and \f$ L_{\infty} \f$ norm for the sample value \f$r(-1) = \begin{pmatrix} -1 \\ 2 \end{pmatrix}\f$
is calculated as follows
\f{align*}
\| r(-1) \|_{L_1} &= |-1| + |2| = 3 \\
\| r(-1) \|_{L_2} &= \sqrt{(-1)^{2} + (2)^{2}} = \sqrt{5} \\
\| r(-1) \|_{L_\infty} &= \max(|-1|,|2|) = 2
\f}
and for \f$r(0.5) = \begin{pmatrix} 0.5 \\ 0.5 \end{pmatrix}\f$ the calculation is
\f{align*}
\| r(0.5) \|_{L_1} &= |0.5| + |0.5| = 1 \\
\| r(0.5) \|_{L_2} &= \sqrt{(0.5)^{2} + (0.5)^{2}} = \sqrt{0.5} \\
\| r(0.5) \|_{L_\infty} &= \max(|0.5|,|0.5|) = 0.5.
\f}
The following graphic shows all values for the three norm functions \f$\| r(x) \|_{L_1}, \| r(x) \|_{L_2}\f$ and \f$\| r(x) \|_{L_\infty}\f$.
It is notable that the \f$ L_{1} \f$ norm forms the upper and the \f$ L_{\infty} \f$ norm forms the lower border for the example function \f$ r(x) \f$.
![Graphs for the different norm functions from the above example](pics/NormTypes_OneArray_1-2-INF.png)

When the mask parameter is specified and it is not empty, the norm is

If normType is not specified, #NORM_L2 is used.
calculated only over the region specified by the mask.

Multi-channel input arrays are treated as single-channel arrays, that is,
the results for all channels are combined.

Hamming norms can only be calculated with CV_8U depth arrays.

@param src1 first input array.
@param normType type of the norm (see #NormTypes).
@param mask optional operation mask; it must have the same size as src1 and CV_8UC1 type.
```

<a id="sym-702493"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 696 · prototype

```
CV_EXPORTS_W double cv::norm(InputArray src1,InputArray src2,int normType=NORM_L2,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates an absolute difference norm or a relative difference norm.

This version of cv::norm calculates the absolute difference norm
or the relative difference norm of arrays src1 and src2.
The type of norm to calculate is specified using #NormTypes.

@param src1 first input array.
@param src2 second input array of the same size and the same type as src1.
@param normType type of the norm (see #NormTypes).
@param mask optional operation mask; it must have the same size as src1 and CV_8UC1 type.
```

<a id="sym-702494"></a>

## cv::norm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 702 · prototype

```
CV_EXPORTS double cv::norm(const SparseMat & src,int normType)
```

Комментарий исходника

```
@overload
@param src first input array.
@param normType type of the norm (see #NormTypes).
```

<a id="sym-702495"></a>

## cv::PSNR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 723 · prototype

```
CV_EXPORTS_W double cv::PSNR(InputArray src1,InputArray src2,double R=255.)
```

Комментарий исходника

```
@brief Computes the Peak Signal-to-Noise Ratio (PSNR) image quality metric.

This function calculates the Peak Signal-to-Noise Ratio (PSNR) image quality metric in decibels (dB),
between two input arrays src1 and src2. The arrays must have the same type.

The PSNR is calculated as follows:

\f[
\texttt{PSNR} = 10 \cdot \log_{10}{\left( \frac{R^2}{MSE} \right) }
\f]

where R is the maximum integer value of depth (e.g. 255 in the case of CV_8U data)
and MSE is the mean squared error between the two arrays.

@param src1 first input array.
@param src2 second input array of the same size as src1.
@param R the maximum pixel value (255 by default)
```

<a id="sym-702496"></a>

## cv::batchDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 730 · prototype

```
CV_EXPORTS_W void cv::batchDistance(InputArray src1,InputArray src2,OutputArray dist,int dtype,OutputArray nidx,int normType=NORM_L2,int K=0,InputArray mask=noArray (),int update=0,bool crosscheck=false)
```

Комментарий исходника

```
@brief naive nearest neighbor finder

see http://en.wikipedia.org/wiki/Nearest_neighbor_search
@todo document
```

<a id="sym-702497"></a>

## cv::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 794 · prototype

```
CV_EXPORTS_W void cv::normalize(InputArray src,InputOutputArray dst,double alpha=1,double beta=0,int norm_type=NORM_L2,int dtype=-1,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Normalizes the norm or value range of an array.

The function cv::normalize normalizes scale and shift the input array elements so that
\f[\| \texttt{dst} \| _{L_p}= \texttt{alpha}\f]
(where p=Inf, 1 or 2) when normType=NORM_INF, NORM_L1, or NORM_L2, respectively; or so that
\f[\min _I  \texttt{dst} (I)= \texttt{alpha} , \, \, \max _I  \texttt{dst} (I)= \texttt{beta}\f]

when normType=NORM_MINMAX (for dense arrays only). The optional mask specifies a sub-array to be
normalized. This means that the norm or min-n-max are calculated over the sub-array, and then this
sub-array is modified to be normalized. If you want to only use the mask to calculate the norm or
min-max but modify the whole array, you can use norm and Mat::convertTo.

In case of sparse matrices, only the non-zero values are analyzed and transformed. Because of this,
the range transformation for sparse matrices is not allowed since it can shift the zero level.

Possible usage with some positive example data:
@code{.cpp}
vector<double> positiveData = { 2.0, 8.0, 10.0 };
vector<double> normalizedData_l1, normalizedData_l2, normalizedData_inf, normalizedData_minmax;

// Norm to probability (total count)
// sum(numbers) = 20.0
// 2.0      0.1     (2.0/20.0)
// 8.0      0.4     (8.0/20.0)
// 10.0     0.5     (10.0/20.0)
normalize(positiveData, normalizedData_l1, 1.0, 0.0, NORM_L1);

// Norm to unit vector: ||positiveData|| = 1.0
// 2.0      0.15
// 8.0      0.62
// 10.0     0.77
normalize(positiveData, normalizedData_l2, 1.0, 0.0, NORM_L2);

// Norm to max element
// 2.0      0.2     (2.0/10.0)
// 8.0      0.8     (8.0/10.0)
// 10.0     1.0     (10.0/10.0)
normalize(positiveData, normalizedData_inf, 1.0, 0.0, NORM_INF);

// Norm to range [0.0;1.0]
// 2.0      0.0     (shift to left border)
// 8.0      0.75    (6.0/8.0)
// 10.0     1.0     (shift to right border)
normalize(positiveData, normalizedData_minmax, 1.0, 0.0, NORM_MINMAX);
@endcode

@param src input array.
@param dst output array of the same size as src .
@param alpha norm value to normalize to or the lower range boundary in case of the range
normalization.
@param beta upper range boundary in case of the range normalization; it is not used for the norm
normalization.
@param norm_type normalization type (see cv::NormTypes).
@param dtype when negative, the output array has the same type as src; otherwise, it has the same
number of channels as src and the depth =CV_MAT_DEPTH(dtype).
@param mask optional operation mask.
@sa norm, Mat::convertTo, SparseMat::convertTo
```

<a id="sym-702498"></a>

## cv::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 804 · prototype

```
CV_EXPORTS void cv::normalize(const SparseMat & src,SparseMat & dst,double alpha,int normType)
```

Комментарий исходника

```
@overload
@param src input array.
@param dst output array of the same size as src .
@param alpha norm value to normalize to or the lower range boundary in case of the range
normalization.
@param normType normalization type (see cv::NormTypes).
```

<a id="sym-702499"></a>

## cv::minMaxLoc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 824 · prototype

```
CV_EXPORTS_W void cv::minMaxLoc(InputArray src,CV_OUT double * minVal,CV_OUT double * maxVal=0,CV_OUT Point * minLoc=0,CV_OUT Point * maxLoc=0,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Finds the global minimum and maximum in an array.

The function cv::minMaxLoc finds the minimum and maximum element values and their positions. The
extremums are searched across the whole array or, if mask is not an empty array, in the specified
array region.

The function do not work with multi-channel arrays. If you need to find minimum or maximum
elements across all the channels, use Mat::reshape first to reinterpret the array as
single-channel. Or you may extract the particular channel using either extractImageCOI , or
mixChannels , or split .
@param src input single-channel array.
@param minVal pointer to the returned minimum value; NULL is used if not required.
@param maxVal pointer to the returned maximum value; NULL is used if not required.
@param minLoc pointer to the returned minimum location (in 2D case); NULL is used if not required.
@param maxLoc pointer to the returned maximum location (in 2D case); NULL is used if not required.
@param mask optional mask used to select a sub-array.
@sa max, min, reduceArgMin, reduceArgMax, compare, inRange, extractImageCOI, mixChannels, split, Mat::reshape
```

<a id="sym-702500"></a>

## cv::reduceArgMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 843 · prototype

```
CV_EXPORTS_W void cv::reduceArgMin(InputArray src,OutputArray dst,int axis,bool lastIndex=false)
```

Комментарий исходника

```
@brief Finds indices of min elements along provided axis

@note
     - If input or output array is not continuous, this function will create an internal copy.
     - NaN handling is left unspecified, see patchNaNs().
     - The returned index is always in bounds of input matrix.

@param src input single-channel array.
@param dst output array of type CV_32SC1 with the same dimensionality as src,
except for axis being reduced - it should be set to 1.
@param lastIndex whether to get the index of first or last occurrence of min.
@param axis axis to reduce along.
@sa reduceArgMax, minMaxLoc, min, max, compare, reduce
```

<a id="sym-702501"></a>

## cv::reduceArgMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 860 · prototype

```
CV_EXPORTS_W void cv::reduceArgMax(InputArray src,OutputArray dst,int axis,bool lastIndex=false)
```

Комментарий исходника

```
@brief Finds indices of max elements along provided axis

@note
     - If input or output array is not continuous, this function will create an internal copy.
     - NaN handling is left unspecified, see patchNaNs().
     - The returned index is always in bounds of input matrix.

@param src input single-channel array.
@param dst output array of type CV_32SC1 with the same dimensionality as src,
except for axis being reduced - it should be set to 1.
@param lastIndex whether to get the index of first or last occurrence of max.
@param axis axis to reduce along.
@sa reduceArgMin, minMaxLoc, min, max, compare, reduce
```

<a id="sym-702502"></a>

## cv::minMaxIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 885 · prototype

```
CV_EXPORTS void cv::minMaxIdx(InputArray src,double * minVal,double * maxVal=0,int * minIdx=0,int * maxIdx=0,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Finds the global minimum and maximum in an array

The function cv::minMaxIdx finds the minimum and maximum element values and their positions. The
extremums are searched across the whole array or, if mask is not an empty array, in the specified
array region. The function does not work with multi-channel arrays. If you need to find minimum or
maximum elements across all the channels, use Mat::reshape first to reinterpret the array as
single-channel. Or you may extract the particular channel using either extractImageCOI , or
mixChannels , or split . In case of a sparse matrix, the minimum is found among non-zero elements
only.
@note When minIdx is not NULL, it must have at least 2 elements (as well as maxIdx), even if src is
a single-row or single-column matrix. In OpenCV (following MATLAB) each array has at least 2
dimensions, i.e. single-column matrix is Mx1 matrix (and therefore minIdx/maxIdx will be
(i1,0)/(i2,0)) and single-row matrix is 1xN matrix (and therefore minIdx/maxIdx will be
(0,j1)/(0,j2)).
@param src input single-channel array.
@param minVal pointer to the returned minimum value; NULL is used if not required.
@param maxVal pointer to the returned maximum value; NULL is used if not required.
@param minIdx pointer to the returned minimum location (in nD case); NULL is used if not required;
Otherwise, it must point to an array of src.dims elements, the coordinates of the minimum element
in each dimension are stored there sequentially.
@param maxIdx pointer to the returned maximum location (in nD case). NULL is used if not required.
@param mask specified array region
```

<a id="sym-702503"></a>

## cv::minMaxLoc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 897 · prototype

```
CV_EXPORTS void cv::minMaxLoc(const SparseMat & a,double * minVal,double * maxVal,int * minIdx=0,int * maxIdx=0)
```

Комментарий исходника

```
@overload
@param a input single-channel array.
@param minVal pointer to the returned minimum value; NULL is used if not required.
@param maxVal pointer to the returned maximum value; NULL is used if not required.
@param minIdx pointer to the returned minimum location (in nD case); NULL is used if not required;
Otherwise, it must point to an array of src.dims elements, the coordinates of the minimum element
in each dimension are stored there sequentially.
@param maxIdx pointer to the returned maximum location (in nD case). NULL is used if not required.
```

<a id="sym-702504"></a>

## cv::reduce

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 924 · prototype

```
CV_EXPORTS_W void cv::reduce(InputArray src,OutputArray dst,int dim,int rtype,int dtype=-1)
```

Комментарий исходника

```
@brief Reduces a matrix to a vector.

The function #reduce reduces the matrix to a vector by treating the matrix rows/columns as a set of
1D vectors and performing the specified operation on the vectors until a single row/column is
obtained. For example, the function can be used to compute horizontal and vertical projections of a
raster image. In case of #REDUCE_MAX and #REDUCE_MIN , the output image should have the same type as the source one.
In case of #REDUCE_SUM and #REDUCE_AVG , the output may have a larger element bit-depth to preserve accuracy.
And multi-channel arrays are also supported in these two reduction modes.

The following code demonstrates its usage for a single channel matrix.
@snippet snippets/core_reduce.cpp example

And the following code demonstrates its usage for a two-channel matrix.
@snippet snippets/core_reduce.cpp example2

@param src input 2D matrix.
@param dst output vector. Its size and type is defined by dim and dtype parameters.
@param dim dimension index along which the matrix is reduced. 0 means that the matrix is reduced to
a single row. 1 means that the matrix is reduced to a single column.
@param rtype reduction operation that could be one of #ReduceTypes
@param dtype when negative, the output vector will have the same type as the input matrix,
otherwise, its type will be CV_MAKE_TYPE(CV_MAT_DEPTH(dtype), src.channels()).
@sa repeat, reduceArgMin, reduceArgMax
```

<a id="sym-702505"></a>

## cv::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 945 · prototype

```
CV_EXPORTS void cv::merge(const Mat * mv,size_t count,OutputArray dst)
```

Комментарий исходника

```
@brief Creates one multi-channel array out of several single-channel ones.

The function cv::merge merges several arrays to make a single multi-channel array. That is, each
element of the output array will be a concatenation of the elements of the input arrays, where
elements of i-th input array are treated as mv[i].channels()-element vectors.

The function cv::split does the reverse operation. If you need to shuffle channels in some other
advanced way, use cv::mixChannels.

The following example shows how to merge 3 single channel matrices into a single 3-channel matrix.
@snippet snippets/core_merge.cpp example

@param mv input array of matrices to be merged; all the matrices in mv must have the same
size and the same depth.
@param count number of input matrices when mv is a plain C array; it must be greater than zero.
@param dst output array of the same size and the same depth as mv[0]; The number of channels will
be equal to the parameter count.
@sa  mixChannels, split, Mat::reshape
```

<a id="sym-702506"></a>

## cv::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 953 · prototype

```
CV_EXPORTS_W void cv::merge(InputArrayOfArrays mv,OutputArray dst)
```

Комментарий исходника

```
@overload
@param mv input vector of matrices to be merged; all the matrices in mv must have the same
size and the same depth.
@param dst output array of the same size and the same depth as mv[0]; The number of channels will
be the total number of channels in the matrix array.
```

<a id="sym-702507"></a>

## cv::split

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 970 · prototype

```
CV_EXPORTS void cv::split(const Mat & src,Mat * mvbegin)
```

Комментарий исходника

```
@brief Divides a multi-channel array into several single-channel arrays.

The function cv::split splits a multi-channel array into separate single-channel arrays:
\f[\texttt{mv} [c](I) =  \texttt{src} (I)_c\f]
If you need to extract a single channel or do some other sophisticated channel permutation, use
mixChannels .

The following example demonstrates how to split a 3-channel matrix into 3 single channel matrices.
@snippet snippets/core_split.cpp example

@param src input multi-channel array.
@param mvbegin output array; the number of arrays must match src.channels(); the arrays themselves are
reallocated, if needed.
@sa merge, mixChannels, cvtColor
```

<a id="sym-702508"></a>

## cv::split

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 976 · prototype

```
CV_EXPORTS_W void cv::split(InputArray m,OutputArrayOfArrays mv)
```

Комментарий исходника

```
@overload
@param m input multi-channel array.
@param mv output vector of arrays; the arrays themselves are reallocated, if needed.
```

<a id="sym-702509"></a>

## cv::mixChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1019 · prototype

```
CV_EXPORTS void cv::mixChannels(const Mat * src,size_t nsrcs,Mat * dst,size_t ndsts,const int * fromTo,size_t npairs)
```

Комментарий исходника

```
@brief Copies specified channels from input arrays to the specified channels of
output arrays.

The function cv::mixChannels provides an advanced mechanism for shuffling image channels.

cv::split,cv::merge,cv::extractChannel,cv::insertChannel and some forms of cv::cvtColor are partial cases of cv::mixChannels.

In the example below, the code splits a 4-channel BGRA image into a 3-channel BGR (with B and R
channels swapped) and a separate alpha-channel image:
@code{.cpp}
Mat bgra( 100, 100, CV_8UC4, Scalar(255,0,0,255) );
Mat bgr( bgra.rows, bgra.cols, CV_8UC3 );
Mat alpha( bgra.rows, bgra.cols, CV_8UC1 );

// forming an array of matrices is a quite efficient operation,
// because the matrix data is not copied, only the headers
Mat out[] = { bgr, alpha };
// bgra[0] -> bgr[2], bgra[1] -> bgr[1],
// bgra[2] -> bgr[0], bgra[3] -> alpha[0]
int from_to[] = { 0,2, 1,1, 2,0, 3,3 };
mixChannels( &bgra, 1, out, 2, from_to, 4 );
@endcode
@note Unlike many other new-style C++ functions in OpenCV (see the introduction section and
Mat::create ), cv::mixChannels requires the output arrays to be pre-allocated before calling the
function.
@param src input array or vector of matrices; all of the matrices must have the same size and the
same depth.
@param nsrcs number of matrices in `src`.
@param dst output array or vector of matrices; all the matrices **must be allocated**; their size and
depth must be the same as in `src[0]`.
@param ndsts number of matrices in `dst`.
@param fromTo array of index pairs specifying which channels are copied and where; fromTo[k\*2] is
a 0-based index of the input channel in src, fromTo[k\*2+1] is an index of the output channel in
dst; the continuous channel numbering is used: the first input image channels are indexed from 0 to
src[0].channels()-1, the second input image channels are indexed from src[0].channels() to
src[0].channels() + src[1].channels()-1, and so on, the same scheme is used for the output image
channels; as a special case, when fromTo[k\*2] is negative, the corresponding output channel is
filled with zero .
@param npairs number of index pairs in `fromTo`.
@sa split, merge, extractChannel, insertChannel, cvtColor
```

<a id="sym-702510"></a>

## cv::mixChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1036 · prototype

```
CV_EXPORTS void cv::mixChannels(InputArrayOfArrays src,InputOutputArrayOfArrays dst,const int * fromTo,size_t npairs)
```

Комментарий исходника

```
@overload
@param src input array or vector of matrices; all of the matrices must have the same size and the
same depth.
@param dst output array or vector of matrices; all the matrices **must be allocated**; their size and
depth must be the same as in src[0].
@param fromTo array of index pairs specifying which channels are copied and where; fromTo[k\*2] is
a 0-based index of the input channel in src, fromTo[k\*2+1] is an index of the output channel in
dst; the continuous channel numbering is used: the first input image channels are indexed from 0 to
src[0].channels()-1, the second input image channels are indexed from src[0].channels() to
src[0].channels() + src[1].channels()-1, and so on, the same scheme is used for the output image
channels; as a special case, when fromTo[k\*2] is negative, the corresponding output channel is
filled with zero .
@param npairs number of index pairs in fromTo.
```

<a id="sym-702511"></a>

## cv::mixChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1052 · prototype

```
CV_EXPORTS_W void cv::mixChannels(InputArrayOfArrays src,InputOutputArrayOfArrays dst,const std::vector<int> & fromTo)
```

Комментарий исходника

```
@overload
@param src input array or vector of matrices; all of the matrices must have the same size and the
same depth.
@param dst output array or vector of matrices; all the matrices **must be allocated**; their size and
depth must be the same as in src[0].
@param fromTo array of index pairs specifying which channels are copied and where; fromTo[k\*2] is
a 0-based index of the input channel in src, fromTo[k\*2+1] is an index of the output channel in
dst; the continuous channel numbering is used: the first input image channels are indexed from 0 to
src[0].channels()-1, the second input image channels are indexed from src[0].channels() to
src[0].channels() + src[1].channels()-1, and so on, the same scheme is used for the output image
channels; as a special case, when fromTo[k\*2] is negative, the corresponding output channel is
filled with zero .
```

<a id="sym-702512"></a>

## cv::extractChannel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1061 · prototype

```
CV_EXPORTS_W void cv::extractChannel(InputArray src,OutputArray dst,int coi)
```

Комментарий исходника

```
@brief Extracts a single channel from src (coi is 0-based index)
@param src input array
@param dst output array
@param coi index of channel to extract
@sa mixChannels, split
```

<a id="sym-702513"></a>

## cv::insertChannel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1069 · prototype

```
CV_EXPORTS_W void cv::insertChannel(InputArray src,InputOutputArray dst,int coi)
```

Комментарий исходника

```
@brief Inserts a single channel to dst (coi is 0-based index)
@param src input array
@param dst output array
@param coi index of channel for insertion
@sa mixChannels, merge
```

<a id="sym-702514"></a>

## cv::flip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1103 · prototype

```
CV_EXPORTS_W void cv::flip(InputArray src,OutputArray dst,int flipCode)
```

Комментарий исходника

```
@brief Flips a 2D array around vertical, horizontal, or both axes.

The function cv::flip flips the array in one of three different ways (row
and column indices are 0-based):
\f[\texttt{dst} _{ij} =
\left\{
\begin{array}{l l}
\texttt{src} _{\texttt{src.rows}-i-1,j} & if\;  \texttt{flipCode} = 0 \\
\texttt{src} _{i, \texttt{src.cols} -j-1} & if\;  \texttt{flipCode} > 0 \\
\texttt{src} _{ \texttt{src.rows} -i-1, \texttt{src.cols} -j-1} & if\; \texttt{flipCode} < 0 \\
\end{array}
\right.\f]
The example scenarios of using the function are the following:
  Vertical flipping of the image (flipCode == 0) to switch between
top-left and bottom-left image origin. This is a typical operation
in video processing on Microsoft Windows\* OS.
  Horizontal flipping of the image with the subsequent horizontal
shift and absolute difference calculation to check for a
vertical-axis symmetry (flipCode \> 0).
  Simultaneous horizontal and vertical flipping of the image with
the subsequent shift and absolute difference calculation to check
for a central symmetry (flipCode \< 0).
  Reversing the order of point arrays (flipCode \> 0 or
flipCode == 0).
@param src input array.
@param dst output array of the same size and type as src.
@param flipCode a flag to specify how to flip the array; 0 means
flipping around the x-axis and positive value (for example, 1) means
flipping around y-axis. Negative value (for example, -1) means flipping
around both axes.
@sa transpose , repeat , completeSymm
```

<a id="sym-702515"></a>

## cv::rotate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1121 · prototype

```
CV_EXPORTS_W void cv::rotate(InputArray src,OutputArray dst,int rotateCode)
```

Комментарий исходника

```
@brief Rotates a 2D array in multiples of 90 degrees.
The function cv::rotate rotates the array in one of three different ways:
  Rotate by 90 degrees clockwise (rotateCode = ROTATE_90_CLOCKWISE).
  Rotate by 180 degrees clockwise (rotateCode = ROTATE_180).
  Rotate by 270 degrees clockwise (rotateCode = ROTATE_90_COUNTERCLOCKWISE).
@param src input array.
@param dst output array of the same type as src.  The size is the same with ROTATE_180,
and the rows and cols are switched for ROTATE_90_CLOCKWISE and ROTATE_90_COUNTERCLOCKWISE.
@param rotateCode an enum to specify how to rotate the array; see the enum #RotateFlags
@sa transpose , repeat , completeSymm, flip, RotateFlags
```

<a id="sym-702516"></a>

## cv::repeat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1136 · prototype

```
CV_EXPORTS_W void cv::repeat(InputArray src,int ny,int nx,OutputArray dst)
```

Комментарий исходника

```
@brief Fills the output array with repeated copies of the input array.

The function cv::repeat duplicates the input array one or more times along each of the two axes:
\f[\texttt{dst} _{ij}= \texttt{src} _{i\mod src.rows, \; j\mod src.cols }\f]
The second variant of the function is more convenient to use with @ref MatrixExpressions.
@param src input array to replicate.
@param ny Flag to specify how many times the `src` is repeated along the
vertical axis.
@param nx Flag to specify how many times the `src` is repeated along the
horizontal axis.
@param dst output array of the same type as `src`.
@sa cv::reduce
```

<a id="sym-702517"></a>

## cv::repeat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1145 · prototype

```
CV_EXPORTS Mat cv::repeat(const Mat & src,int ny,int nx)
```

Комментарий исходника

```
@overload
@param src input array to replicate.
@param ny Flag to specify how many times the `src` is repeated along the
vertical axis.
@param nx Flag to specify how many times the `src` is repeated along the
horizontal axis.
```

<a id="sym-702518"></a>

## cv::hconcat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1168 · prototype

```
CV_EXPORTS void cv::hconcat(const Mat * src,size_t nsrc,OutputArray dst)
```

Комментарий исходника

```
@brief Applies horizontal concatenation to given matrices.

The function horizontally concatenates two or more cv::Mat matrices (with the same number of rows).
@code{.cpp}
cv::Mat matArray[] = { cv::Mat(4, 1, CV_8UC1, cv::Scalar(1)),
cv::Mat(4, 1, CV_8UC1, cv::Scalar(2)),
cv::Mat(4, 1, CV_8UC1, cv::Scalar(3)),};

cv::Mat out;
cv::hconcat( matArray, 3, out );
//out:
//[1, 2, 3;
// 1, 2, 3;
// 1, 2, 3;
// 1, 2, 3]
@endcode
@param src input array or vector of matrices. all of the matrices must have the same number of rows and the same depth.
@param nsrc number of matrices in src.
@param dst output array. It has the same number of rows and depth as the src, and the sum of cols of the src.
@sa cv::vconcat(const Mat*, size_t, OutputArray), @sa cv::vconcat(InputArrayOfArrays, OutputArray) and @sa cv::vconcat(InputArray, InputArray, OutputArray)
```

<a id="sym-702519"></a>

## cv::hconcat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1189 · prototype

```
CV_EXPORTS void cv::hconcat(InputArray src1,InputArray src2,OutputArray dst)
```

Комментарий исходника

```
@overload
@code{.cpp}
cv::Mat_<float> A = (cv::Mat_<float>(3, 2) << 1, 4,
2, 5,
3, 6);
cv::Mat_<float> B = (cv::Mat_<float>(3, 2) << 7, 10,
8, 11,
9, 12);

cv::Mat C;
cv::hconcat(A, B, C);
//C:
//[1, 4, 7, 10;
// 2, 5, 8, 11;
// 3, 6, 9, 12]
@endcode
@param src1 first input array to be considered for horizontal concatenation.
@param src2 second input array to be considered for horizontal concatenation.
@param dst output array. It has the same number of rows and depth as the src1 and src2, and the sum of cols of the src1 and src2.
```

<a id="sym-702520"></a>

## cv::hconcat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1208 · prototype

```
CV_EXPORTS_W void cv::hconcat(InputArrayOfArrays src,OutputArray dst)
```

Комментарий исходника

```
@overload
@code{.cpp}
std::vector<cv::Mat> matrices = { cv::Mat(4, 1, CV_8UC1, cv::Scalar(1)),
cv::Mat(4, 1, CV_8UC1, cv::Scalar(2)),
cv::Mat(4, 1, CV_8UC1, cv::Scalar(3)),};

cv::Mat out;
cv::hconcat( matrices, out );
//out:
//[1, 2, 3;
// 1, 2, 3;
// 1, 2, 3;
// 1, 2, 3]
@endcode
@param src input array or vector of matrices. all of the matrices must have the same number of rows and the same depth.
@param dst output array. It has the same number of rows and depth as the src, and the sum of cols of the src.
same depth.
```

<a id="sym-702521"></a>

## cv::vconcat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1230 · prototype

```
CV_EXPORTS void cv::vconcat(const Mat * src,size_t nsrc,OutputArray dst)
```

Комментарий исходника

```
@brief Applies vertical concatenation to given matrices.

The function vertically concatenates two or more cv::Mat matrices (with the same number of cols).
@code{.cpp}
cv::Mat matArray[] = { cv::Mat(1, 4, CV_8UC1, cv::Scalar(1)),
cv::Mat(1, 4, CV_8UC1, cv::Scalar(2)),
cv::Mat(1, 4, CV_8UC1, cv::Scalar(3)),};

cv::Mat out;
cv::vconcat( matArray, 3, out );
//out:
//[1,   1,   1,   1;
// 2,   2,   2,   2;
// 3,   3,   3,   3]
@endcode
@param src input array or vector of matrices. all of the matrices must have the same number of cols and the same depth.
@param nsrc number of matrices in src.
@param dst output array. It has the same number of cols and depth as the src, and the sum of rows of the src.
@sa cv::hconcat(const Mat*, size_t, OutputArray), @sa cv::hconcat(InputArrayOfArrays, OutputArray) and @sa cv::hconcat(InputArray, InputArray, OutputArray)
```

<a id="sym-702522"></a>

## cv::vconcat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1254 · prototype

```
CV_EXPORTS void cv::vconcat(InputArray src1,InputArray src2,OutputArray dst)
```

Комментарий исходника

```
@overload
@code{.cpp}
cv::Mat_<float> A = (cv::Mat_<float>(3, 2) << 1, 7,
2, 8,
3, 9);
cv::Mat_<float> B = (cv::Mat_<float>(3, 2) << 4, 10,
5, 11,
6, 12);

cv::Mat C;
cv::vconcat(A, B, C);
//C:
//[1, 7;
// 2, 8;
// 3, 9;
// 4, 10;
// 5, 11;
// 6, 12]
@endcode
@param src1 first input array to be considered for vertical concatenation.
@param src2 second input array to be considered for vertical concatenation.
@param dst output array. It has the same number of cols and depth as the src1 and src2, and the sum of rows of the src1 and src2.
```

<a id="sym-702523"></a>

## cv::vconcat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1272 · prototype

```
CV_EXPORTS_W void cv::vconcat(InputArrayOfArrays src,OutputArray dst)
```

Комментарий исходника

```
@overload
@code{.cpp}
std::vector<cv::Mat> matrices = { cv::Mat(1, 4, CV_8UC1, cv::Scalar(1)),
cv::Mat(1, 4, CV_8UC1, cv::Scalar(2)),
cv::Mat(1, 4, CV_8UC1, cv::Scalar(3)),};

cv::Mat out;
cv::vconcat( matrices, out );
//out:
//[1,   1,   1,   1;
// 2,   2,   2,   2;
// 3,   3,   3,   3]
@endcode
@param src input array or vector of matrices. all of the matrices must have the same number of cols and the same depth
@param dst output array. It has the same number of cols and depth as the src, and the sum of rows of the src.
same depth.
```

<a id="sym-702524"></a>

## cv::bitwise_and

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1299 · prototype

```
CV_EXPORTS_W void cv::bitwise_and(InputArray src1,InputArray src2,OutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief computes bitwise conjunction of the two arrays (dst = src1 & src2)
Calculates the per-element bit-wise conjunction of two arrays or an
array and a scalar.

The function cv::bitwise_and calculates the per-element bit-wise logical conjunction for:
  Two arrays when src1 and src2 have the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \wedge \texttt{src2} (I) \quad \texttt{if mask} (I) \ne0\f]
  An array and a scalar when src2 is constructed from Scalar or has
the same number of elements as `src1.channels()`:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \wedge \texttt{src2} \quad \texttt{if mask} (I) \ne0\f]
  A scalar and an array when src1 is constructed from Scalar or has
the same number of elements as `src2.channels()`:
\f[\texttt{dst} (I) =  \texttt{src1}  \wedge \texttt{src2} (I) \quad \texttt{if mask} (I) \ne0\f]
In case of floating-point arrays, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel arrays, each channel is processed
independently. In the second and third cases above, the scalar is first
converted to the array type.
@param src1 first input array or a scalar.
@param src2 second input array or a scalar.
@param dst output array that has the same size and type as the input
arrays.
@param mask optional operation mask, 8-bit single channel array, that
specifies elements of the output array to be changed.
```

<a id="sym-702525"></a>

## cv::bitwise_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1326 · prototype

```
CV_EXPORTS_W void cv::bitwise_or(InputArray src1,InputArray src2,OutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates the per-element bit-wise disjunction of two arrays or an
array and a scalar.

The function cv::bitwise_or calculates the per-element bit-wise logical disjunction for:
  Two arrays when src1 and src2 have the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \vee \texttt{src2} (I) \quad \texttt{if mask} (I) \ne0\f]
  An array and a scalar when src2 is constructed from Scalar or has
the same number of elements as `src1.channels()`:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \vee \texttt{src2} \quad \texttt{if mask} (I) \ne0\f]
  A scalar and an array when src1 is constructed from Scalar or has
the same number of elements as `src2.channels()`:
\f[\texttt{dst} (I) =  \texttt{src1}  \vee \texttt{src2} (I) \quad \texttt{if mask} (I) \ne0\f]
In case of floating-point arrays, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel arrays, each channel is processed
independently. In the second and third cases above, the scalar is first
converted to the array type.
@param src1 first input array or a scalar.
@param src2 second input array or a scalar.
@param dst output array that has the same size and type as the input
arrays.
@param mask optional operation mask, 8-bit single channel array, that
specifies elements of the output array to be changed.
```

<a id="sym-702526"></a>

## cv::bitwise_xor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1354 · prototype

```
CV_EXPORTS_W void cv::bitwise_xor(InputArray src1,InputArray src2,OutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Calculates the per-element bit-wise "exclusive or" operation on two
arrays or an array and a scalar.

The function cv::bitwise_xor calculates the per-element bit-wise logical "exclusive-or"
operation for:
  Two arrays when src1 and src2 have the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \oplus \texttt{src2} (I) \quad \texttt{if mask} (I) \ne0\f]
  An array and a scalar when src2 is constructed from Scalar or has
the same number of elements as `src1.channels()`:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \oplus \texttt{src2} \quad \texttt{if mask} (I) \ne0\f]
  A scalar and an array when src1 is constructed from Scalar or has
the same number of elements as `src2.channels()`:
\f[\texttt{dst} (I) =  \texttt{src1}  \oplus \texttt{src2} (I) \quad \texttt{if mask} (I) \ne0\f]
In case of floating-point arrays, their machine-specific bit
representations (usually IEEE754-compliant) are used for the operation.
In case of multi-channel arrays, each channel is processed
independently. In the 2nd and 3rd cases above, the scalar is first
converted to the array type.
@param src1 first input array or a scalar.
@param src2 second input array or a scalar.
@param dst output array that has the same size and type as the input
arrays.
@param mask optional operation mask, 8-bit single channel array, that
specifies elements of the output array to be changed.
```

<a id="sym-702527"></a>

## cv::bitwise_not

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1371 · prototype

```
CV_EXPORTS_W void cv::bitwise_not(InputArray src,OutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief  Inverts every bit of an array.

The function cv::bitwise_not calculates per-element bit-wise inversion of the input
array:
\f[\texttt{dst} (I) =  \neg \texttt{src} (I)\f]
In case of a floating-point input array, its machine-specific bit
representation (usually IEEE754-compliant) is used for the operation. In
case of multi-channel arrays, each channel is processed independently.
@param src input array.
@param dst output array that has the same size and type as the input
array.
@param mask optional operation mask, 8-bit single channel array, that
specifies elements of the output array to be changed.
```

<a id="sym-702528"></a>

## cv::absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1397 · prototype

```
CV_EXPORTS_W void cv::absdiff(InputArray src1,InputArray src2,OutputArray dst)
```

Комментарий исходника

```
@brief Calculates the per-element absolute difference between two arrays or between an array and a scalar.

The function cv::absdiff calculates:
  Absolute difference between two arrays when they have the same
size and type:
\f[\texttt{dst}(I) =  \texttt{saturate} (| \texttt{src1}(I) -  \texttt{src2}(I)|)\f]
  Absolute difference between an array and a scalar when the second
array is constructed from Scalar or has as many elements as the
number of channels in `src1`:
\f[\texttt{dst}(I) =  \texttt{saturate} (| \texttt{src1}(I) -  \texttt{src2} |)\f]
  Absolute difference between a scalar and an array when the first
array is constructed from Scalar or has as many elements as the
number of channels in `src2`:
\f[\texttt{dst}(I) =  \texttt{saturate} (| \texttt{src1} -  \texttt{src2}(I) |)\f]
where I is a multi-dimensional index of array elements. In case of
multi-channel arrays, each channel is processed independently.
@note Saturation is not applied when the arrays have the depth CV_32S.
You may even get a negative value in the case of overflow.
@param src1 first input array or a scalar.
@param src2 second input array or a scalar.
@param dst output array that has the same size and type as input arrays.
@sa cv::abs(const Mat&)
```

<a id="sym-702529"></a>

## cv::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1409 · prototype

```
void CV_EXPORTS_W cv::copyTo(InputArray src,OutputArray dst,InputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-702530"></a>

## cv::inRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1429 · prototype

```
CV_EXPORTS_W void cv::inRange(InputArray src,InputArray lowerb,InputArray upperb,OutputArray dst)
```

Комментарий исходника

```
@brief  Checks if array elements lie between the elements of two other arrays.

The function checks the range as follows:
-   For every element of a single-channel input array:
\f[\texttt{dst} (I)= \texttt{lowerb} (I)_0  \leq \texttt{src} (I)_0 \leq  \texttt{upperb} (I)_0\f]
-   For two-channel arrays:
\f[\texttt{dst} (I)= \texttt{lowerb} (I)_0  \leq \texttt{src} (I)_0 \leq  \texttt{upperb} (I)_0  \land \texttt{lowerb} (I)_1  \leq \texttt{src} (I)_1 \leq  \texttt{upperb} (I)_1\f]
-   and so forth.

That is, dst (I) is set to 255 (all 1 -bits) if src (I) is within the
specified 1D, 2D, 3D, ... box and 0 otherwise.

When the lower and/or upper boundary parameters are scalars, the indexes
(I) at lowerb and upperb in the above formulas should be omitted.
@param src first input array.
@param lowerb inclusive lower boundary array or a scalar.
@param upperb inclusive upper boundary array or a scalar.
@param dst output array of the same size as src and CV_8U type.
```

<a id="sym-702531"></a>

## cv::compare

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1458 · prototype

```
CV_EXPORTS_W void cv::compare(InputArray src1,InputArray src2,OutputArray dst,int cmpop)
```

Комментарий исходника

```
@brief Performs the per-element comparison of two arrays or an array and scalar value.

The function compares:
  Elements of two arrays when src1 and src2 have the same size:
\f[\texttt{dst} (I) =  \texttt{src1} (I)  \,\texttt{cmpop}\, \texttt{src2} (I)\f]
  Elements of src1 with a scalar src2 when src2 is constructed from
Scalar or has a single element:
\f[\texttt{dst} (I) =  \texttt{src1}(I) \,\texttt{cmpop}\,  \texttt{src2}\f]
  src1 with elements of src2 when src1 is constructed from Scalar or
has a single element:
\f[\texttt{dst} (I) =  \texttt{src1}  \,\texttt{cmpop}\, \texttt{src2} (I)\f]
When the comparison result is true, the corresponding element of output
array is set to 255. The comparison operations can be replaced with the
equivalent matrix expressions:
@code{.cpp}
Mat dst1 = src1 >= src2;
Mat dst2 = src1 < 8;
...
@endcode
@param src1 first input array or a scalar; when it is an array, it must have a single channel.
@param src2 second input array or a scalar; when it is an array, it must have a single channel.
@param dst output array of type ref CV_8U that has the same size and the same number of channels as
the input arrays.
@param cmpop a flag, that specifies correspondence between the arrays (cv::CmpTypes)
@sa checkRange, min, max, threshold
```

<a id="sym-702532"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1471 · prototype

```
CV_EXPORTS_W void cv::min(InputArray src1,InputArray src2,OutputArray dst)
```

Употребления имени в той же области · [строка 81](symbols-0716.md#sym-715766)

Комментарий исходника

```
@brief Calculates per-element minimum of two arrays or an array and a scalar.

The function cv::min calculates the per-element minimum of two arrays:
\f[\texttt{dst} (I)= \min ( \texttt{src1} (I), \texttt{src2} (I))\f]
or array and a scalar:
\f[\texttt{dst} (I)= \min ( \texttt{src1} (I), \texttt{value} )\f]
@param src1 first input array.
@param src2 second input array of the same size and type as src1.
@param dst output array of the same size and type as src1.
@sa max, compare, inRange, minMaxLoc
```

<a id="sym-702533"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1475 · prototype

```
CV_EXPORTS void cv::min(const Mat & src1,const Mat & src2,Mat & dst)
```

Употребления имени в той же области · [строка 81](symbols-0716.md#sym-715766)

Комментарий исходника

```
@overload
needed to avoid conflicts with const _Tp& std::min(const _Tp&, const _Tp&, _Compare)
```

<a id="sym-702534"></a>

## cv::min

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1479 · prototype

```
CV_EXPORTS void cv::min(const UMat & src1,const UMat & src2,UMat & dst)
```

Употребления имени в той же области · [строка 81](symbols-0716.md#sym-715766)

Комментарий исходника

```
@overload
needed to avoid conflicts with const _Tp& std::min(const _Tp&, const _Tp&, _Compare)
```

<a id="sym-702535"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1492 · prototype

```
CV_EXPORTS_W void cv::max(InputArray src1,InputArray src2,OutputArray dst)
```

Употребления имени в той же области · [строка 138](symbols-0705.md#sym-704401) · [строка 82](symbols-0716.md#sym-715766)

Комментарий исходника

```
@brief Calculates per-element maximum of two arrays or an array and a scalar.

The function cv::max calculates the per-element maximum of two arrays:
\f[\texttt{dst} (I)= \max ( \texttt{src1} (I), \texttt{src2} (I))\f]
or array and a scalar:
\f[\texttt{dst} (I)= \max ( \texttt{src1} (I), \texttt{value} )\f]
@param src1 first input array.
@param src2 second input array of the same size and type as src1 .
@param dst output array of the same size and type as src1.
@sa  min, compare, inRange, minMaxLoc, @ref MatrixExpressions
```

<a id="sym-702536"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1496 · prototype

```
CV_EXPORTS void cv::max(const Mat & src1,const Mat & src2,Mat & dst)
```

Употребления имени в той же области · [строка 138](symbols-0705.md#sym-704401) · [строка 82](symbols-0716.md#sym-715766)

Комментарий исходника

```
@overload
needed to avoid conflicts with const _Tp& std::min(const _Tp&, const _Tp&, _Compare)
```

<a id="sym-702537"></a>

## cv::max

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1500 · prototype

```
CV_EXPORTS void cv::max(const UMat & src1,const UMat & src2,UMat & dst)
```

Употребления имени в той же области · [строка 138](symbols-0705.md#sym-704401) · [строка 82](symbols-0716.md#sym-715766)

Комментарий исходника

```
@overload
needed to avoid conflicts with const _Tp& std::min(const _Tp&, const _Tp&, _Compare)
```

<a id="sym-702538"></a>

## cv::sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1511 · prototype

```
CV_EXPORTS_W void cv::sqrt(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Calculates a square root of array elements.

The function cv::sqrt calculates a square root of each input array element.
In case of multi-channel arrays, each channel is processed
independently. The accuracy is approximately the same as of the built-in
std::sqrt .
@param src input floating-point array.
@param dst output array of the same size and type as src.
```

<a id="sym-702539"></a>

## cv::pow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1536 · prototype

```
CV_EXPORTS_W void cv::pow(InputArray src,double power,OutputArray dst)
```

Комментарий исходника

```
@brief Raises every array element to a power.

The function cv::pow raises every element of the input array to power :
\f[\texttt{dst} (I) =  \fork{\texttt{src}(I)^{power}}{if \(\texttt{power}\) is integer}{|\texttt{src}(I)|^{power}}{otherwise}\f]

So, for a non-integer power exponent, the absolute values of input array
elements are used. However, it is possible to get true values for
negative values using some extra operations. In the example below,
computing the 5th root of array src shows:
@code{.cpp}
Mat mask = src < 0;
pow(src, 1./5, dst);
subtract(Scalar::all(0), dst, dst, mask);
@endcode
For some values of power, such as integer values, 0.5 and -0.5,
specialized faster algorithms are used.

Special values (NaN, Inf) are not handled.
@param src input array.
@param power exponent of power.
@param dst output array of the same size and type as src.
@sa sqrt, exp, log, cartToPolar, polarToCart
```

<a id="sym-702540"></a>

## cv::exp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1552 · prototype

```
CV_EXPORTS_W void cv::exp(InputArray src,OutputArray dst)
```

Употребления имени в той же области · [строка 429](symbols-0711.md#sym-710410)

Комментарий исходника

```
@brief Calculates the exponent of every array element.

The function cv::exp calculates the exponent of every element of the input
array:
\f[\texttt{dst} [I] = e^{ src(I) }\f]

The maximum relative error is about 7e-6 for single-precision input and
less than 1e-10 for double-precision input. Currently, the function
converts denormalized values to zeros on output. Special values (NaN,
Inf) are not handled.
@param src input array.
@param dst output array of the same size and type as src.
@sa log , cartToPolar , polarToCart , phase , pow , sqrt , magnitude
```

<a id="sym-702541"></a>

## cv::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1565 · prototype

```
CV_EXPORTS_W void cv::log(InputArray src,OutputArray dst)
```

Употребления имени в той же области · [строка 583](symbols-0711.md#sym-710430) · [строка 595](symbols-0711.md#sym-710432)

Комментарий исходника

```
@brief Calculates the natural logarithm of every array element.

The function cv::log calculates the natural logarithm of every element of the input array:
\f[\texttt{dst} (I) =  \log (\texttt{src}(I)) \f]

Output on zero, negative and special (NaN, Inf) values is undefined.

@param src input array.
@param dst output array of the same size and type as src .
@sa exp, cartToPolar, polarToCart, phase, pow, sqrt, magnitude
```

<a id="sym-702542"></a>

## cv::polarToCart

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1587 · prototype

```
CV_EXPORTS_W void cv::polarToCart(InputArray magnitude,InputArray angle,OutputArray x,OutputArray y,bool angleInDegrees=false)
```

Комментарий исходника

```
@brief Calculates x and y coordinates of 2D vectors from their magnitude and angle.

The function cv::polarToCart calculates the Cartesian coordinates of each 2D
vector represented by the corresponding elements of magnitude and angle:
\f[\begin{array}{l} \texttt{x} (I) =  \texttt{magnitude} (I) \cos ( \texttt{angle} (I)) \\ \texttt{y} (I) =  \texttt{magnitude} (I) \sin ( \texttt{angle} (I)) \\ \end{array}\f]

The relative accuracy of the estimated coordinates is about 1e-6.
@param magnitude input floating-point array of magnitudes of 2D vectors;
it can be an empty matrix (=Mat()), in this case, the function assumes
that all the magnitudes are =1; if it is not empty, it must have the
same size and type as angle.
@param angle input floating-point array of angles of 2D vectors.
@param x output array of x-coordinates of 2D vectors; it has the same
size and type as angle.
@param y output array of y-coordinates of 2D vectors; it has the same
size and type as angle.
@param angleInDegrees when true, the input angles are measured in
degrees, otherwise, they are measured in radians.
@sa cartToPolar, magnitude, phase, exp, log, pow, sqrt
```

<a id="sym-702543"></a>

## cv::cartToPolar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1608 · prototype

```
CV_EXPORTS_W void cv::cartToPolar(InputArray x,InputArray y,OutputArray magnitude,OutputArray angle,bool angleInDegrees=false)
```

Комментарий исходника

```
@brief Calculates the magnitude and angle of 2D vectors.

The function cv::cartToPolar calculates either the magnitude, angle, or both
for every 2D vector (x(I),y(I)):
\f[\begin{array}{l} \texttt{magnitude} (I)= \sqrt{\texttt{x}(I)^2+\texttt{y}(I)^2} , \\ \texttt{angle} (I)= \texttt{atan2} ( \texttt{y} (I), \texttt{x} (I))[ \cdot180 / \pi ] \end{array}\f]

The angles are calculated with accuracy about 0.3 degrees. For the point
(0,0), the angle is set to 0.
@param x array of x-coordinates; this must be a single-precision or
double-precision floating-point array.
@param y array of y-coordinates, that must have the same size and same type as x.
@param magnitude output array of magnitudes of the same size and type as x.
@param angle output array of angles that has the same size and type as
x; the angles are measured in radians (from 0 to 2\*Pi) or in degrees (0 to 360 degrees).
@param angleInDegrees a flag, indicating whether the angles are measured
in radians (which is by default), or in degrees.
@sa Sobel, Scharr
```

<a id="sym-702544"></a>

## cv::phase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1628 · prototype

```
CV_EXPORTS_W void cv::phase(InputArray x,InputArray y,OutputArray angle,bool angleInDegrees=false)
```

Комментарий исходника

```
@brief Calculates the rotation angle of 2D vectors.

The function cv::phase calculates the rotation angle of each 2D vector that
is formed from the corresponding elements of x and y :
\f[\texttt{angle} (I) =  \texttt{atan2} ( \texttt{y} (I), \texttt{x} (I))\f]

The angle estimation accuracy is about 0.3 degrees. When x(I)=y(I)=0 ,
the corresponding angle(I) is set to 0.
@param x input floating-point array of x-coordinates of 2D vectors.
@param y input array of y-coordinates of 2D vectors; it must have the
same size and the same type as x.
@param angle output array of vector angles; it has the same size and
same type as x .
@param angleInDegrees when true, the function calculates the angle in
degrees, otherwise, they are measured in radians.
```

<a id="sym-702545"></a>

## cv::magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1642 · prototype

```
CV_EXPORTS_W void cv::magnitude(InputArray x,InputArray y,OutputArray magnitude)
```

Комментарий исходника

```
@brief Calculates the magnitude of 2D vectors.

The function cv::magnitude calculates the magnitude of 2D vectors formed
from the corresponding elements of x and y arrays:
\f[\texttt{dst} (I) =  \sqrt{\texttt{x}(I)^2 + \texttt{y}(I)^2}\f]
@param x floating-point array of x-coordinates of the vectors.
@param y floating-point array of y-coordinates of the vectors; it must
have the same size as x.
@param magnitude output array of the same size and type as x.
@sa cartToPolar, polarToCart, phase, sqrt
```

<a id="sym-702546"></a>

## cv::checkRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1659 · prototype

```
CV_EXPORTS_W bool cv::checkRange(InputArray a,bool quiet=true,CV_OUT Point * pos=0,double minVal=-DBL_MAX,double maxVal=DBL_MAX)
```

Комментарий исходника

```
@brief Checks every element of an input array for invalid values.

The function cv::checkRange checks that every array element is neither NaN nor infinite. When minVal \>
-DBL_MAX and maxVal \< DBL_MAX, the function also checks that each value is between minVal and
maxVal. In case of multi-channel arrays, each channel is processed independently. If some values
are out of range, position of the first outlier is stored in pos (when pos != NULL). Then, the
function either returns false (when quiet=true) or throws an exception.
@param a input array.
@param quiet a flag, indicating whether the functions quietly return false when the array elements
are out of range or they throw an exception.
@param pos optional output parameter, when not NULL, must be a pointer to array of src.dims
elements.
@param minVal inclusive lower boundary of valid values range.
@param maxVal exclusive upper boundary of valid values range.
```

<a id="sym-702547"></a>

## cv::patchNaNs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1666 · prototype

```
CV_EXPORTS_W void cv::patchNaNs(InputOutputArray a,double val=0)
```

Комментарий исходника

```
@brief converts NaNs to the given number
@param a input/output matrix (CV_32F type).
@param val value to convert the NaNs
```

<a id="sym-702548"></a>

## cv::gemm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1696 · prototype

```
CV_EXPORTS_W void cv::gemm(InputArray src1,InputArray src2,double alpha,InputArray src3,double beta,OutputArray dst,int flags=0)
```

Комментарий исходника

```
@brief Performs generalized matrix multiplication.

The function cv::gemm performs generalized matrix multiplication similar to the
gemm functions in BLAS level 3. For example,
`gemm(src1, src2, alpha, src3, beta, dst, GEMM_1_T + GEMM_3_T)`
corresponds to
\f[\texttt{dst} =  \texttt{alpha} \cdot \texttt{src1} ^T  \cdot \texttt{src2} +  \texttt{beta} \cdot \texttt{src3} ^T\f]

In case of complex (two-channel) data, performed a complex matrix
multiplication.

The function can be replaced with a matrix expression. For example, the
above call can be replaced with:
@code{.cpp}
dst = alpha*src1.t()*src2 + beta*src3.t();
@endcode
@param src1 first multiplied input matrix that could be real(CV_32FC1,
CV_64FC1) or complex(CV_32FC2, CV_64FC2).
@param src2 second multiplied input matrix of the same type as src1.
@param alpha weight of the matrix product.
@param src3 third optional delta matrix added to the matrix product; it
should have the same type as src1 and src2.
@param beta weight of src3.
@param dst output matrix; it has the proper size and the same type as
input matrices.
@param flags operation flags (cv::GemmFlags)
@sa mulTransposed , transform
```

<a id="sym-702549"></a>

## cv::mulTransposed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1727 · prototype

```
CV_EXPORTS_W void cv::mulTransposed(InputArray src,OutputArray dst,bool aTa,InputArray delta=noArray (),double scale=1,int dtype=-1)
```

Комментарий исходника

```
@brief Calculates the product of a matrix and its transposition.

The function cv::mulTransposed calculates the product of src and its
transposition:
\f[\texttt{dst} = \texttt{scale} ( \texttt{src} - \texttt{delta} )^T ( \texttt{src} - \texttt{delta} )\f]
if aTa=true , and
\f[\texttt{dst} = \texttt{scale} ( \texttt{src} - \texttt{delta} ) ( \texttt{src} - \texttt{delta} )^T\f]
otherwise. The function is used to calculate the covariance matrix. With
zero delta, it can be used as a faster substitute for general matrix
product A\*B when B=A'
@param src input single-channel matrix. Note that unlike gemm, the
function can multiply not only floating-point matrices.
@param dst output square matrix.
@param aTa Flag specifying the multiplication ordering. See the
description below.
@param delta Optional delta matrix subtracted from src before the
multiplication. When the matrix is empty ( delta=noArray() ), it is
assumed to be zero, that is, nothing is subtracted. If it has the same
size as src , it is simply subtracted. Otherwise, it is "repeated" (see
repeat ) to cover the full src and then subtracted. Type of the delta
matrix, when it is not empty, must be the same as the type of created
output matrix. See the dtype parameter description below.
@param scale Optional scale factor for the matrix product.
@param dtype Optional type of the output matrix. When it is negative,
the output matrix will have the same type as src . Otherwise, it will be
type=CV_MAT_DEPTH(dtype) that should be either CV_32F or CV_64F .
@sa calcCovarMatrix, gemm, repeat, reduce
```

<a id="sym-702550"></a>

## cv::transpose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1740 · prototype

```
CV_EXPORTS_W void cv::transpose(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Transposes a matrix.

The function cv::transpose transposes the matrix src :
\f[\texttt{dst} (i,j) =  \texttt{src} (j,i)\f]
@note No complex conjugation is done in case of a complex matrix. It
should be done separately if needed.
@param src input array.
@param dst output array of the same type as src.
```

<a id="sym-702551"></a>

## cv::transform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1766 · prototype

```
CV_EXPORTS_W void cv::transform(InputArray src,OutputArray dst,InputArray m)
```

Комментарий исходника

```
@brief Performs the matrix transformation of every array element.

The function cv::transform performs the matrix transformation of every
element of the array src and stores the results in dst :
\f[\texttt{dst} (I) =  \texttt{m} \cdot \texttt{src} (I)\f]
(when m.cols=src.channels() ), or
\f[\texttt{dst} (I) =  \texttt{m} \cdot [ \texttt{src} (I); 1]\f]
(when m.cols=src.channels()+1 )

Every element of the N -channel array src is interpreted as N -element
vector that is transformed using the M x N or M x (N+1) matrix m to
M-element vector - the corresponding element of the output array dst .

The function may be used for geometrical transformation of
N -dimensional points, arbitrary linear color space transformation (such
as various kinds of RGB to YUV transforms), shuffling the image
channels, and so forth.
@param src input array that must have as many channels (1 to 4) as
m.cols or m.cols-1.
@param dst output array of the same size and depth as src; it has as
many channels as m.rows.
@param m transformation 2x2 or 2x3 floating-point matrix.
@sa perspectiveTransform, getAffineTransform, estimateAffine2D, warpAffine, warpPerspective
```

<a id="sym-702552"></a>

## cv::perspectiveTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1793 · prototype

```
CV_EXPORTS_W void cv::perspectiveTransform(InputArray src,OutputArray dst,InputArray m)
```

Комментарий исходника

```
@brief Performs the perspective matrix transformation of vectors.

The function cv::perspectiveTransform transforms every element of src by
treating it as a 2D or 3D vector, in the following way:
\f[(x, y, z)  \rightarrow (x'/w, y'/w, z'/w)\f]
where
\f[(x', y', z', w') =  \texttt{mat} \cdot \begin{bmatrix} x & y & z & 1  \end{bmatrix}\f]
and
\f[w =  \fork{w'}{if \(w' \ne 0\)}{\infty}{otherwise}\f]

Here a 3D vector transformation is shown. In case of a 2D vector
transformation, the z component is omitted.

@note The function transforms a sparse set of 2D or 3D vectors. If you
want to transform an image using perspective transformation, use
warpPerspective . If you have an inverse problem, that is, you want to
compute the most probable perspective transformation out of several
pairs of corresponding points, you can use getPerspectiveTransform or
findHomography .
@param src input two-channel or three-channel floating-point array; each
element is a 2D/3D vector to be transformed.
@param dst output array of the same size and type as src.
@param m 3x3 or 4x4 floating-point transformation matrix.
@sa  transform, warpPerspective, getPerspectiveTransform, findHomography
```

<a id="sym-702553"></a>

## cv::completeSymm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1809 · prototype

```
CV_EXPORTS_W void cv::completeSymm(InputOutputArray m,bool lowerToUpper=false)
```

Комментарий исходника

```
@brief Copies the lower or the upper half of a square matrix to its another half.

The function cv::completeSymm copies the lower or the upper half of a square matrix to
its another half. The matrix diagonal remains unchanged:
- \f$\texttt{m}_{ij}=\texttt{m}_{ji}\f$ for \f$i > j\f$ if
lowerToUpper=false
- \f$\texttt{m}_{ij}=\texttt{m}_{ji}\f$ for \f$i < j\f$ if
lowerToUpper=true

@param m input-output floating-point square matrix.
@param lowerToUpper operation flag; if true, the lower half is copied to
the upper half. Otherwise, the upper half is copied to the lower half.
@sa flip, transpose
```

<a id="sym-702554"></a>

## cv::setIdentity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1826 · prototype

```
CV_EXPORTS_W void cv::setIdentity(InputOutputArray mtx,const Scalar & s=Scalar (1))
```

Комментарий исходника

```
@brief Initializes a scaled identity matrix.

The function cv::setIdentity initializes a scaled identity matrix:
\f[\texttt{mtx} (i,j)= \fork{\texttt{value}}{ if \(i=j\)}{0}{otherwise}\f]

The function can also be emulated using the matrix initializers and the
matrix expressions:
@code
Mat A = Mat::eye(4, 3, CV_32F)*5;
// A will be set to [[5, 0, 0], [0, 5, 0], [0, 0, 5], [0, 0, 0]]
@endcode
@param mtx matrix to initialize (not necessarily square).
@param s value to assign to diagonal elements.
@sa Mat::zeros, Mat::ones, Mat::setTo, Mat::operator=
```

<a id="sym-702555"></a>

## cv::determinant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1841 · prototype

```
CV_EXPORTS_W double cv::determinant(InputArray mtx)
```

Комментарий исходника

```
@brief Returns the determinant of a square floating-point matrix.

The function cv::determinant calculates and returns the determinant of the
specified matrix. For small matrices ( mtx.cols=mtx.rows\<=3 ), the
direct method is used. For larger matrices, the function uses LU
factorization with partial pivoting.

For symmetric positively-determined matrices, it is also possible to use
eigen decomposition to calculate the determinant.
@param mtx input matrix that must have CV_32FC1 or CV_64FC1 type and
square size.
@sa trace, invert, solve, eigen, @ref MatrixExpressions
```

<a id="sym-702556"></a>

## cv::trace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1850 · prototype

```
CV_EXPORTS_W Scalar cv::trace(InputArray mtx)
```

Комментарий исходника

```
@brief Returns the trace of a matrix.

The function cv::trace returns the sum of the diagonal elements of the
matrix mtx .
\f[\mathrm{tr} ( \texttt{mtx} ) =  \sum _i  \texttt{mtx} (i,i)\f]
@param mtx input matrix.
```

<a id="sym-702557"></a>

## cv::invert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1877 · prototype

```
CV_EXPORTS_W double cv::invert(InputArray src,OutputArray dst,int flags=DECOMP_LU)
```

Комментарий исходника

```
@brief Finds the inverse or pseudo-inverse of a matrix.

The function cv::invert inverts the matrix src and stores the result in dst
. When the matrix src is singular or non-square, the function calculates
the pseudo-inverse matrix (the dst matrix) so that norm(src\*dst - I) is
minimal, where I is an identity matrix.

In case of the #DECOMP_LU method, the function returns non-zero value if
the inverse has been successfully calculated and 0 if src is singular.

In case of the #DECOMP_SVD method, the function returns the inverse
condition number of src (the ratio of the smallest singular value to the
largest singular value) and 0 if src is singular. The SVD method
calculates a pseudo-inverse matrix if src is singular.

Similarly to #DECOMP_LU, the method #DECOMP_CHOLESKY works only with
non-singular square matrices that should also be symmetrical and
positively defined. In this case, the function stores the inverted
matrix in dst and returns non-zero. Otherwise, it returns 0.

@param src input floating-point M x N matrix.
@param dst output matrix of N x M size and the same type as src.
@param flags inversion method (cv::DecompTypes)
@sa solve, SVD
```

<a id="sym-702558"></a>

## cv::solve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1901 · prototype

```
CV_EXPORTS_W bool cv::solve(InputArray src1,InputArray src2,OutputArray dst,int flags=DECOMP_LU)
```

Комментарий исходника

```
@brief Solves one or more linear systems or least-squares problems.

The function cv::solve solves a linear system or least-squares problem (the
latter is possible with SVD or QR methods, or by specifying the flag
#DECOMP_NORMAL ):
\f[\texttt{dst} =  \arg \min _X \| \texttt{src1} \cdot \texttt{X} -  \texttt{src2} \|\f]

If #DECOMP_LU or #DECOMP_CHOLESKY method is used, the function returns 1
if src1 (or \f$\texttt{src1}^T\texttt{src1}\f$ ) is non-singular. Otherwise,
it returns 0. In the latter case, dst is not valid. Other methods find a
pseudo-solution in case of a singular left-hand side part.

@note If you want to find a unity-norm solution of an under-defined
singular system \f$\texttt{src1}\cdot\texttt{dst}=0\f$ , the function solve
will not do the work. Use SVD::solveZ instead.

@param src1 input matrix on the left-hand side of the system.
@param src2 input matrix on the right-hand side of the system.
@param dst output solution.
@param flags solution (matrix inversion) method (#DecompTypes)
@sa invert, SVD, eigen
```

<a id="sym-702559"></a>

## cv::sort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1917 · prototype

```
CV_EXPORTS_W void cv::sort(InputArray src,OutputArray dst,int flags)
```

Комментарий исходника

```
@brief Sorts each row or each column of a matrix.

The function cv::sort sorts each matrix row or each matrix column in
ascending or descending order. So you should pass two operation flags to
get desired behaviour. If you want to sort matrix rows or columns
lexicographically, you can use STL std::sort generic function with the
proper comparison predicate.

@param src input single-channel array.
@param dst output array of the same size and type as src.
@param flags operation flags, a combination of #SortFlags
@sa sortIdx, randShuffle
```

<a id="sym-702560"></a>

## cv::sortIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1937 · prototype

```
CV_EXPORTS_W void cv::sortIdx(InputArray src,OutputArray dst,int flags)
```

Комментарий исходника

```
@brief Sorts each row or each column of a matrix.

The function cv::sortIdx sorts each matrix row or each matrix column in the
ascending or descending order. So you should pass two operation flags to
get desired behaviour. Instead of reordering the elements themselves, it
stores the indices of sorted elements in the output array. For example:
@code
Mat A = Mat::eye(3,3,CV_32F), B;
sortIdx(A, B, SORT_EVERY_ROW + SORT_ASCENDING);
// B will probably contain
// (because of equal elements in A some permutations are possible):
// [[1, 2, 0], [0, 2, 1], [0, 1, 2]]
@endcode
@param src input single-channel array.
@param dst output integer array of the same size as src.
@param flags operation flags that could be a combination of cv::SortFlags
@sa sort, randShuffle
```

<a id="sym-702561"></a>

## cv::solveCubic

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1952 · prototype

```
CV_EXPORTS_W int cv::solveCubic(InputArray coeffs,OutputArray roots)
```

Комментарий исходника

```
@brief Finds the real roots of a cubic equation.

The function solveCubic finds the real roots of a cubic equation:
-   if coeffs is a 4-element vector:
\f[\texttt{coeffs} [0] x^3 +  \texttt{coeffs} [1] x^2 +  \texttt{coeffs} [2] x +  \texttt{coeffs} [3] = 0\f]
-   if coeffs is a 3-element vector:
\f[x^3 +  \texttt{coeffs} [0] x^2 +  \texttt{coeffs} [1] x +  \texttt{coeffs} [2] = 0\f]

The roots are stored in the roots array.
@param coeffs equation coefficients, an array of 3 or 4 elements.
@param roots output array of real roots that has 1 or 3 elements.
@return number of real roots. It can be 0, 1 or 2.
```

<a id="sym-702562"></a>

## cv::solvePoly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1962 · prototype

```
CV_EXPORTS_W double cv::solvePoly(InputArray coeffs,OutputArray roots,int maxIters=300)
```

Комментарий исходника

```
@brief Finds the real or complex roots of a polynomial equation.

The function cv::solvePoly finds real and complex roots of a polynomial equation:
\f[\texttt{coeffs} [n] x^{n} +  \texttt{coeffs} [n-1] x^{n-1} + ... +  \texttt{coeffs} [1] x +  \texttt{coeffs} [0] = 0\f]
@param coeffs array of polynomial coefficients.
@param roots output (complex) array of roots.
@param maxIters maximum number of iterations the algorithm does.
```

<a id="sym-702563"></a>

## cv::eigen

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 1983 · prototype

```
CV_EXPORTS_W bool cv::eigen(InputArray src,OutputArray eigenvalues,OutputArray eigenvectors=noArray ())
```

Комментарий исходника

```
@brief Calculates eigenvalues and eigenvectors of a symmetric matrix.

The function cv::eigen calculates just eigenvalues, or eigenvalues and eigenvectors of the symmetric
matrix src:
@code
src*eigenvectors.row(i).t() = eigenvalues.at<srcType>(i)*eigenvectors.row(i).t()
@endcode

@note Use cv::eigenNonSymmetric for calculation of real eigenvalues and eigenvectors of non-symmetric matrix.

@param src input matrix that must have CV_32FC1 or CV_64FC1 type, square size and be symmetrical
(src ^T^ == src).
@param eigenvalues output vector of eigenvalues of the same type as src; the eigenvalues are stored
in the descending order.
@param eigenvectors output matrix of eigenvectors; it has the same size and type as src; the
eigenvectors are stored as subsequent matrix rows, in the same order as the corresponding
eigenvalues.
@sa eigenNonSymmetric, completeSymm , PCA
```

<a id="sym-702564"></a>

## cv::eigenNonSymmetric

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2000 · prototype

```
CV_EXPORTS_W void cv::eigenNonSymmetric(InputArray src,OutputArray eigenvalues,OutputArray eigenvectors)
```

Комментарий исходника

```
@brief Calculates eigenvalues and eigenvectors of a non-symmetric matrix (real eigenvalues only).

@note Assumes real eigenvalues.

The function calculates eigenvalues and eigenvectors (optional) of the square matrix src:
@code
src*eigenvectors.row(i).t() = eigenvalues.at<srcType>(i)*eigenvectors.row(i).t()
@endcode

@param src input matrix (CV_32FC1 or CV_64FC1 type).
@param eigenvalues output vector of eigenvalues (type is the same type as src).
@param eigenvectors output matrix of eigenvectors (type is the same type as src). The eigenvectors are stored as subsequent matrix rows, in the same order as the corresponding eigenvalues.
@sa eigen
```

<a id="sym-702565"></a>

## cv::calcCovarMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2016 · prototype

```
CV_EXPORTS void cv::calcCovarMatrix(const Mat * samples,int nsamples,Mat & covar,Mat & mean,int flags,int ctype=CV_64F)
```

Комментарий исходника

```
@brief Calculates the covariance matrix of a set of vectors.

The function cv::calcCovarMatrix calculates the covariance matrix and, optionally, the mean vector of
the set of input vectors.
@param samples samples stored as separate matrices
@param nsamples number of samples
@param covar output covariance matrix of the type ctype and square size.
@param mean input or output (depending on the flags) array as the average value of the input vectors.
@param flags operation flags as a combination of #CovarFlags
@param ctype type of the matrixl; it equals 'CV_64F' by default.
@sa PCA, mulTransposed, Mahalanobis
@todo InputArrayOfArrays
```

<a id="sym-702566"></a>

## cv::calcCovarMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2027 · prototype

```
CV_EXPORTS_W void cv::calcCovarMatrix(InputArray samples,OutputArray covar,InputOutputArray mean,int flags,int ctype=CV_64F)
```

Комментарий исходника

```
@overload
@note use #COVAR_ROWS or #COVAR_COLS flag
@param samples samples stored as rows/columns of a single matrix.
@param covar output covariance matrix of the type ctype and square size.
@param mean input or output (depending on the flags) array as the average value of the input vectors.
@param flags operation flags as a combination of #CovarFlags
@param ctype type of the matrixl; it equals 'CV_64F' by default.
```

<a id="sym-702567"></a>

## cv::PCACompute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2031 · prototype

```
CV_EXPORTS_W void cv::PCACompute(InputArray data,InputOutputArray mean,OutputArray eigenvectors,int maxComponents=0)
```

Комментарий исходника

```
wrap PCA::operator()
```

<a id="sym-702568"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2035 · prototype

```
cv::CV_EXPORTS_AS(PCACompute2)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
wrap PCA::operator() and add eigenvalues output parameter
```

<a id="sym-702569"></a>

## cv::PCACompute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2040 · prototype

```
CV_EXPORTS_W void cv::PCACompute(InputArray data,InputOutputArray mean,OutputArray eigenvectors,double retainedVariance)
```

Комментарий исходника

```
wrap PCA::operator()
```

<a id="sym-702570"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2044 · prototype

```
cv::CV_EXPORTS_AS(PCACompute2)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
wrap PCA::operator() and add eigenvalues output parameter
```

<a id="sym-702571"></a>

## cv::PCAProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2049 · prototype

```
CV_EXPORTS_W void cv::PCAProject(InputArray data,InputArray mean,InputArray eigenvectors,OutputArray result)
```

Комментарий исходника

```
wrap PCA::project
```

<a id="sym-702572"></a>

## cv::PCABackProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2053 · prototype

```
CV_EXPORTS_W void cv::PCABackProject(InputArray data,InputArray mean,InputArray eigenvectors,OutputArray result)
```

Комментарий исходника

```
wrap PCA::backProject
```

<a id="sym-702573"></a>

## cv::SVDecomp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2057 · prototype

```
CV_EXPORTS_W void cv::SVDecomp(InputArray src,OutputArray w,OutputArray u,OutputArray vt,int flags=0)
```

Комментарий исходника

```
wrap SVD::compute
```

<a id="sym-702574"></a>

## cv::SVBackSubst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2060 · prototype

```
CV_EXPORTS_W void cv::SVBackSubst(InputArray w,InputArray u,InputArray vt,InputArray rhs,OutputArray dst)
```

Комментарий исходника

```
wrap SVD::backSubst
```

<a id="sym-702575"></a>

## cv::Mahalanobis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2073 · prototype

```
CV_EXPORTS_W double cv::Mahalanobis(InputArray v1,InputArray v2,InputArray icovar)
```

Комментарий исходника

```
@brief Calculates the Mahalanobis distance between two vectors.

The function cv::Mahalanobis calculates and returns the weighted distance between two vectors:
\f[d( \texttt{vec1} , \texttt{vec2} )= \sqrt{\sum_{i,j}{\texttt{icovar(i,j)}\cdot(\texttt{vec1}(I)-\texttt{vec2}(I))\cdot(\texttt{vec1(j)}-\texttt{vec2(j)})} }\f]
The covariance matrix may be calculated using the #calcCovarMatrix function and then inverted using
the invert function (preferably using the #DECOMP_SVD method, as the most accurate).
@param v1 first 1D input vector.
@param v2 second 1D input vector.
@param icovar inverse covariance matrix.
```

<a id="sym-702576"></a>

## cv::dft

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2207 · prototype

```
CV_EXPORTS_W void cv::dft(InputArray src,OutputArray dst,int flags=0,int nonzeroRows=0)
```

Комментарий исходника

```
@brief Performs a forward or inverse Discrete Fourier transform of a 1D or 2D floating-point array.

The function cv::dft performs one of the following:
-   Forward the Fourier transform of a 1D vector of N elements:
\f[Y = F^{(N)}  \cdot X,\f]
where \f$F^{(N)}_{jk}=\exp(-2\pi i j k/N)\f$ and \f$i=\sqrt{-1}\f$
-   Inverse the Fourier transform of a 1D vector of N elements:
\f[\begin{array}{l} X'=  \left (F^{(N)} \right )^{-1}  \cdot Y =  \left (F^{(N)} \right )^*  \cdot y  \\ X = (1/N)  \cdot X, \end{array}\f]
where \f$F^*=\left(\textrm{Re}(F^{(N)})-\textrm{Im}(F^{(N)})\right)^T\f$
-   Forward the 2D Fourier transform of a M x N matrix:
\f[Y = F^{(M)}  \cdot X  \cdot F^{(N)}\f]
-   Inverse the 2D Fourier transform of a M x N matrix:
\f[\begin{array}{l} X'=  \left (F^{(M)} \right )^*  \cdot Y  \cdot \left (F^{(N)} \right )^* \\ X =  \frac{1}{M \cdot N} \cdot X' \end{array}\f]

In case of real (single-channel) data, the output spectrum of the forward Fourier transform or input
spectrum of the inverse Fourier transform can be represented in a packed format called *CCS*
(complex-conjugate-symmetrical). It was borrowed from IPL (Intel\* Image Processing Library). Here
is how 2D *CCS* spectrum looks:
\f[\begin{bmatrix} Re Y_{0,0} & Re Y_{0,1} & Im Y_{0,1} & Re Y_{0,2} & Im Y_{0,2} &  \cdots & Re Y_{0,N/2-1} & Im Y_{0,N/2-1} & Re Y_{0,N/2}  \\ Re Y_{1,0} & Re Y_{1,1} & Im Y_{1,1} & Re Y_{1,2} & Im Y_{1,2} &  \cdots & Re Y_{1,N/2-1} & Im Y_{1,N/2-1} & Re Y_{1,N/2}  \\ Im Y_{1,0} & Re Y_{2,1} & Im Y_{2,1} & Re Y_{2,2} & Im Y_{2,2} &  \cdots & Re Y_{2,N/2-1} & Im Y_{2,N/2-1} & Im Y_{1,N/2}  \\ \hdotsfor{9} \\ Re Y_{M/2-1,0} &  Re Y_{M-3,1}  & Im Y_{M-3,1} &  \hdotsfor{3} & Re Y_{M-3,N/2-1} & Im Y_{M-3,N/2-1}& Re Y_{M/2-1,N/2}  \\ Im Y_{M/2-1,0} &  Re Y_{M-2,1}  & Im Y_{M-2,1} &  \hdotsfor{3} & Re Y_{M-2,N/2-1} & Im Y_{M-2,N/2-1}& Im Y_{M/2-1,N/2}  \\ Re Y_{M/2,0}  &  Re Y_{M-1,1} &  Im Y_{M-1,1} &  \hdotsfor{3} & Re Y_{M-1,N/2-1} & Im Y_{M-1,N/2-1}& Re Y_{M/2,N/2} \end{bmatrix}\f]

In case of 1D transform of a real vector, the output looks like the first row of the matrix above.

So, the function chooses an operation mode depending on the flags and size of the input array:
-   If #DFT_ROWS is set or the input array has a single row or single column, the function
performs a 1D forward or inverse transform of each row of a matrix when #DFT_ROWS is set.
Otherwise, it performs a 2D transform.
-   If the input array is real and #DFT_INVERSE is not set, the function performs a forward 1D or
2D transform:
-   When #DFT_COMPLEX_OUTPUT is set, the output is a complex matrix of the same size as
input.
-   When #DFT_COMPLEX_OUTPUT is not set, the output is a real matrix of the same size as
input. In case of 2D transform, it uses the packed format as shown above. In case of a
single 1D transform, it looks like the first row of the matrix above. In case of
multiple 1D transforms (when using the #DFT_ROWS flag), each row of the output matrix
looks like the first row of the matrix above.
-   If the input array is complex and either #DFT_INVERSE or #DFT_REAL_OUTPUT are not set, the
output is a complex array of the same size as input. The function performs a forward or
inverse 1D or 2D transform of the whole input array or each row of the input array
independently, depending on the flags DFT_INVERSE and DFT_ROWS.
-   When #DFT_INVERSE is set and the input array is real, or it is complex but #DFT_REAL_OUTPUT
is set, the output is a real array of the same size as input. The function performs a 1D or 2D
inverse transformation of the whole input array or each individual row, depending on the flags
#DFT_INVERSE and #DFT_ROWS.

If #DFT_SCALE is set, the scaling is done after the transformation.

Unlike dct , the function supports arrays of arbitrary size. But only those arrays are processed
efficiently, whose sizes can be factorized in a product of small prime numbers (2, 3, and 5 in the
current implementation). Such an efficient DFT size can be calculated using the getOptimalDFTSize
method.

The sample below illustrates how to calculate a DFT-based convolution of two 2D real arrays:
@code
void convolveDFT(InputArray A, InputArray B, OutputArray C)
{
// reallocate the output array if needed
C.create(abs(A.rows - B.rows)+1, abs(A.cols - B.cols)+1, A.type());
Size dftSize;
// calculate the size of DFT transform
dftSize.width = getOptimalDFTSize(A.cols + B.cols - 1);
dftSize.height = getOptimalDFTSize(A.rows + B.rows - 1);

// allocate temporary buffers and initialize them with 0's
Mat tempA(dftSize, A.type(), Scalar::all(0));
Mat tempB(dftSize, B.type(), Scalar::all(0));

// copy A and B to the top-left corners of tempA and tempB, respectively
Mat roiA(tempA, Rect(0,0,A.cols,A.rows));
A.copyTo(roiA);
Mat roiB(tempB, Rect(0,0,B.cols,B.rows));
B.copyTo(roiB);

// now transform the padded A & B in-place;
// use "nonzeroRows" hint for faster processing
dft(tempA, tempA, 0, A.rows);
dft(tempB, tempB, 0, B.rows);

// multiply the spectrums;
// the function handles packed spectrum representations well
mulSpectrums(tempA, tempB, tempA);

// transform the product back from the frequency domain.
// Even though all the result rows will be non-zero,
// you need only the first C.rows of them, and thus you
// pass nonzeroRows == C.rows
dft(tempA, tempA, DFT_INVERSE + DFT_SCALE, C.rows);

// now copy the result back to C.
tempA(Rect(0, 0, C.cols, C.rows)).copyTo(C);

// all the temporary buffers will be deallocated automatically
}
@endcode
To optimize this sample, consider the following approaches:
-   Since nonzeroRows != 0 is passed to the forward transform calls and since A and B are copied to
the top-left corners of tempA and tempB, respectively, it is not necessary to clear the whole
tempA and tempB. It is only necessary to clear the tempA.cols - A.cols ( tempB.cols - B.cols)
rightmost columns of the matrices.
-   This DFT-based convolution does not have to be applied to the whole big arrays, especially if B
is significantly smaller than A or vice versa. Instead, you can calculate convolution by parts.
To do this, you need to split the output array C into multiple tiles. For each tile, estimate
which parts of A and B are required to calculate convolution in this tile. If the tiles in C are
too small, the speed will decrease a lot because of repeated work. In the ultimate case, when
each tile in C is a single pixel, the algorithm becomes equivalent to the naive convolution
algorithm. If the tiles are too big, the temporary arrays tempA and tempB become too big and
there is also a slowdown because of bad cache locality. So, there is an optimal tile size
somewhere in the middle.
-   If different tiles in C can be calculated in parallel and, thus, the convolution is done by
parts, the loop can be threaded.

All of the above improvements have been implemented in #matchTemplate and #filter2D . Therefore, by
using them, you can get the performance even better than with the above theoretically optimal
implementation. Though, those two functions actually calculate cross-correlation, not convolution,
so you need to "flip" the second convolution operand B vertically and horizontally using flip .
@note
-   An example using the discrete fourier transform can be found at
opencv_source_code/samples/cpp/dft.cpp
-   (Python) An example using the dft functionality to perform Wiener deconvolution can be found
at opencv_source/samples/python/deconvolution.py
-   (Python) An example rearranging the quadrants of a Fourier image can be found at
opencv_source/samples/python/dft.py
@param src input array that could be real or complex.
@param dst output array whose size and type depends on the flags .
@param flags transformation flags, representing a combination of the #DftFlags
@param nonzeroRows when the parameter is not zero, the function assumes that only the first
nonzeroRows rows of the input array (#DFT_INVERSE is not set) or only the first nonzeroRows of the
output array (#DFT_INVERSE is set) contain non-zeros, thus, the function can handle the rest of the
rows more efficiently and save some time; this technique is very useful for calculating array
cross-correlation or convolution using DFT.
@sa dct , getOptimalDFTSize , mulSpectrums, filter2D , matchTemplate , flip , cartToPolar ,
magnitude , phase
```

<a id="sym-702577"></a>

## cv::idft

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2221 · prototype

```
CV_EXPORTS_W void cv::idft(InputArray src,OutputArray dst,int flags=0,int nonzeroRows=0)
```

Комментарий исходника

```
@brief Calculates the inverse Discrete Fourier Transform of a 1D or 2D array.

idft(src, dst, flags) is equivalent to dft(src, dst, flags | #DFT_INVERSE) .
@note None of dft and idft scales the result by default. So, you should pass #DFT_SCALE to one of
dft or idft explicitly to make these transforms mutually inverse.
@sa dft, dct, idct, mulSpectrums, getOptimalDFTSize
@param src input floating-point real or complex array.
@param dst output array whose size and type depend on the flags.
@param flags operation flags (see dft and #DftFlags).
@param nonzeroRows number of dst rows to process; the rest of the rows have undefined content (see
the convolution sample in dft description.
```

<a id="sym-702578"></a>

## cv::dct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2262 · prototype

```
CV_EXPORTS_W void cv::dct(InputArray src,OutputArray dst,int flags=0)
```

Комментарий исходника

```
@brief Performs a forward or inverse discrete Cosine transform of 1D or 2D array.

The function cv::dct performs a forward or inverse discrete Cosine transform (DCT) of a 1D or 2D
floating-point array:
-   Forward Cosine transform of a 1D vector of N elements:
\f[Y = C^{(N)}  \cdot X\f]
where
\f[C^{(N)}_{jk}= \sqrt{\alpha_j/N} \cos \left ( \frac{\pi(2k+1)j}{2N} \right )\f]
and
\f$\alpha_0=1\f$, \f$\alpha_j=2\f$ for *j \> 0*.
-   Inverse Cosine transform of a 1D vector of N elements:
\f[X =  \left (C^{(N)} \right )^{-1}  \cdot Y =  \left (C^{(N)} \right )^T  \cdot Y\f]
(since \f$C^{(N)}\f$ is an orthogonal matrix, \f$C^{(N)} \cdot \left(C^{(N)}\right)^T = I\f$ )
-   Forward 2D Cosine transform of M x N matrix:
\f[Y = C^{(N)}  \cdot X  \cdot \left (C^{(N)} \right )^T\f]
-   Inverse 2D Cosine transform of M x N matrix:
\f[X =  \left (C^{(N)} \right )^T  \cdot X  \cdot C^{(N)}\f]

The function chooses the mode of operation by looking at the flags and size of the input array:
-   If (flags & #DCT_INVERSE) == 0 , the function does a forward 1D or 2D transform. Otherwise, it
is an inverse 1D or 2D transform.
-   If (flags & #DCT_ROWS) != 0 , the function performs a 1D transform of each row.
-   If the array is a single column or a single row, the function performs a 1D transform.
-   If none of the above is true, the function performs a 2D transform.

@note Currently dct supports even-size arrays (2, 4, 6 ...). For data analysis and approximation, you
can pad the array when necessary.
Also, the function performance depends very much, and not monotonically, on the array size (see
getOptimalDFTSize ). In the current implementation DCT of a vector of size N is calculated via DFT
of a vector of size N/2 . Thus, the optimal DCT size N1 \>= N can be calculated as:
@code
size_t getOptimalDCTSize(size_t N) { return 2*getOptimalDFTSize((N+1)/2); }
N1 = getOptimalDCTSize(N);
@endcode
@param src input floating-point array.
@param dst output array of the same size and type as src .
@param flags transformation flags as a combination of cv::DftFlags (DCT_*)
@sa dft , getOptimalDFTSize , idct
```

<a id="sym-702579"></a>

## cv::idct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2272 · prototype

```
CV_EXPORTS_W void cv::idct(InputArray src,OutputArray dst,int flags=0)
```

Комментарий исходника

```
@brief Calculates the inverse Discrete Cosine Transform of a 1D or 2D array.

idct(src, dst, flags) is equivalent to dct(src, dst, flags | DCT_INVERSE).
@param src input floating-point single-channel array.
@param dst output array of the same size and type as src.
@param flags operation flags.
@sa  dct, dft, idft, getOptimalDFTSize
```

<a id="sym-702580"></a>

## cv::mulSpectrums

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2291 · prototype

```
CV_EXPORTS_W void cv::mulSpectrums(InputArray a,InputArray b,OutputArray c,int flags,bool conjB=false)
```

Комментарий исходника

```
@brief Performs the per-element multiplication of two Fourier spectrums.

The function cv::mulSpectrums performs the per-element multiplication of the two CCS-packed or complex
matrices that are results of a real or complex Fourier transform.

The function, together with dft and idft , may be used to calculate convolution (pass conjB=false )
or correlation (pass conjB=true ) of two arrays rapidly. When the arrays are complex, they are
simply multiplied (per element) with an optional conjugation of the second-array elements. When the
arrays are real, they are assumed to be CCS-packed (see dft for details).
@param a first input array.
@param b second input array of the same size and type as src1 .
@param c output array of the same size and type as src1 .
@param flags operation flags; currently, the only supported flag is cv::DFT_ROWS, which indicates that
each row of src1 and src2 is an independent 1D Fourier spectrum. If you do not want to use this flag, then simply add a `0` as value.
@param conjB optional flag that conjugates the second input array before the multiplication (true)
or not (false).
```

<a id="sym-702581"></a>

## cv::getOptimalDFTSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2315 · prototype

```
CV_EXPORTS_W int cv::getOptimalDFTSize(int vecsize)
```

Комментарий исходника

```
@brief Returns the optimal DFT size for a given vector size.

DFT performance is not a monotonic function of a vector size. Therefore, when you calculate
convolution of two arrays or perform the spectral analysis of an array, it usually makes sense to
pad the input data with zeros to get a bit larger array that can be transformed much faster than the
original one. Arrays whose size is a power-of-two (2, 4, 8, 16, 32, ...) are the fastest to process.
Though, the arrays whose size is a product of 2's, 3's, and 5's (for example, 300 = 5\*5\*3\*2\*2)
are also processed quite efficiently.

The function cv::getOptimalDFTSize returns the minimum number N that is greater than or equal to vecsize
so that the DFT of a vector of size N can be processed efficiently. In the current implementation N
= 2 ^p^ \* 3 ^q^ \* 5 ^r^ for some integer p, q, r.

The function returns a negative number if vecsize is too large (very close to INT_MAX ).

While the function cannot be used directly to estimate the optimal vector size for DCT transform
(since the current DCT implementation supports only even-size vectors), it can be easily processed
as getOptimalDFTSize((vecsize+1)/2)\*2.
@param vecsize vector size.
@sa dft , dct , idft , idct , mulSpectrums
```

<a id="sym-702582"></a>

## cv::theRNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2326 · prototype

```
CV_EXPORTS RNG & cv::theRNG()
```

Комментарий исходника

```
@brief Returns the default random number generator.

The function cv::theRNG returns the default random number generator. For each thread, there is a
separate random number generator, so you can use the function safely in multi-thread environments.
If you just need to get a single random number using this generator or initialize an array, you can
use randu or randn instead. But if you are going to generate many random numbers inside a loop, it
is much faster to use this function to retrieve the generator and then use RNG::operator _Tp() .
@sa RNG, randu, randn
```

<a id="sym-702583"></a>

## cv::setRNGSeed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2334 · prototype

```
CV_EXPORTS_W void cv::setRNGSeed(int seed)
```

Комментарий исходника

```
@brief Sets state of default random number generator.

The function cv::setRNGSeed sets state of default random number generator to custom value.
@param seed new state for default random number generator
@sa RNG, randu, randn
```

<a id="sym-702584"></a>

## cv::randu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2346 · prototype

```
CV_EXPORTS_W void cv::randu(InputOutputArray dst,InputArray low,InputArray high)
```

Комментарий исходника

```
@brief Generates a single uniformly-distributed random number or an array of random numbers.

Non-template variant of the function fills the matrix dst with uniformly-distributed
random numbers from the specified range:
\f[\texttt{low} _c  \leq \texttt{dst} (I)_c <  \texttt{high} _c\f]
@param dst output array of random numbers; the array must be pre-allocated.
@param low inclusive lower boundary of the generated random numbers.
@param high exclusive upper boundary of the generated random numbers.
@sa RNG, randn, theRNG
```

<a id="sym-702585"></a>

## cv::randn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2359 · prototype

```
CV_EXPORTS_W void cv::randn(InputOutputArray dst,InputArray mean,InputArray stddev)
```

Комментарий исходника

```
@brief Fills the array with normally distributed random numbers.

The function cv::randn fills the matrix dst with normally distributed random numbers with the specified
mean vector and the standard deviation matrix. The generated random numbers are clipped to fit the
value range of the output array data type.
@param dst output array of random numbers; the array must be pre-allocated and have 1 to 4 channels.
@param mean mean value (expectation) of the generated random numbers.
@param stddev standard deviation of the generated random numbers; it can be either a vector (in
which case a diagonal standard deviation matrix is assumed) or a square matrix.
@sa RNG, randu
```

<a id="sym-702586"></a>

## cv::randShuffle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2372 · prototype

```
CV_EXPORTS_W void cv::randShuffle(InputOutputArray dst,double iterFactor=1.,RNG * rng=0)
```

Комментарий исходника

```
@brief Shuffles the array elements randomly.

The function cv::randShuffle shuffles the specified 1D array by randomly choosing pairs of elements and
swapping them. The number of such swap operations will be dst.rows\*dst.cols\*iterFactor .
@param dst input/output numerical 1D array.
@param iterFactor scale factor that determines the number of random swap operations (see the details
below).
@param rng optional random number generator used for shuffling; if it is zero, theRNG () is used
instead.
@sa RNG, sort
```

<a id="sym-702587"></a>

## cv::PCA::PCA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2452 · prototype

```
cv::PCA::PCA()
```

Комментарий исходника

```
@brief default constructor

The default constructor initializes an empty %PCA structure. The other
constructors initialize the structure and call PCA::operator()().
```

<a id="sym-702588"></a>

## cv::PCA::PCA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2463 · prototype

```
cv::PCA::PCA(InputArray data,InputArray mean,int flags,int maxComponents=0)
```

Комментарий исходника

```
@overload
@param data input samples stored as matrix rows or matrix columns.
@param mean optional mean value; if the matrix is empty (@c noArray()),
the mean is computed from the data.
@param flags operation flags; currently the parameter is only used to
specify the data layout (PCA::Flags)
@param maxComponents maximum number of components that %PCA should
retain; by default, all the components are retained.
```

<a id="sym-702589"></a>

## cv::PCA::PCA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2475 · prototype

```
cv::PCA::PCA(InputArray data,InputArray mean,int flags,double retainedVariance)
```

Комментарий исходника

```
@overload
@param data input samples stored as matrix rows or matrix columns.
@param mean optional mean value; if the matrix is empty (noArray()),
the mean is computed from the data.
@param flags operation flags; currently the parameter is only used to
specify the data layout (PCA::Flags)
@param retainedVariance Percentage of variance that PCA should retain.
Using this parameter will let the PCA decided how many components to
retain but it will always keep at least 2.
```

<a id="sym-702590"></a>

## cv::PCA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2497 · prototype

```
PCA & cv::PCA::operator ()(InputArray data,InputArray mean,int flags,int maxComponents=0)
```

Комментарий исходника

```
@brief performs %PCA

The operator performs %PCA of the supplied dataset. It is safe to reuse
the same PCA structure for multiple datasets. That is, if the structure
has been previously used with another dataset, the existing internal
data is reclaimed and the new @ref eigenvalues, @ref eigenvectors and @ref
mean are allocated and computed.

The computed @ref eigenvalues are sorted from the largest to the smallest and
the corresponding @ref eigenvectors are stored as eigenvectors rows.

@param data input samples stored as the matrix rows or as the matrix
columns.
@param mean optional mean value; if the matrix is empty (noArray()),
the mean is computed from the data.
@param flags operation flags; currently the parameter is only used to
specify the data layout. (Flags)
@param maxComponents maximum number of components that PCA should
retain; by default, all the components are retained.
```

<a id="sym-702591"></a>

## cv::PCA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2510 · prototype

```
PCA & cv::PCA::operator ()(InputArray data,InputArray mean,int flags,double retainedVariance)
```

Комментарий исходника

```
@overload
@param data input samples stored as the matrix rows or as the matrix
columns.
@param mean optional mean value; if the matrix is empty (noArray()),
the mean is computed from the data.
@param flags operation flags; currently the parameter is only used to
specify the data layout. (PCA::Flags)
@param retainedVariance Percentage of variance that %PCA should retain.
Using this parameter will let the %PCA decided how many components to
retain but it will always keep at least 2.
```

<a id="sym-702592"></a>

## cv::PCA::project

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2526 · prototype

```
Mat cv::PCA::project(InputArray vec) const
```

Комментарий исходника

```
@brief Projects vector(s) to the principal component subspace.

The methods project one or more vectors to the principal component
subspace, where each vector projection is represented by coefficients in
the principal component basis. The first form of the method returns the
matrix that the second form writes to the result. So the first form can
be used as a part of expression while the second form can be more
efficient in a processing loop.
@param vec input vector(s); must have the same dimensionality and the
same layout as the input data used at %PCA phase, that is, if
DATA_AS_ROW are specified, then `vec.cols==data.cols`
(vector dimensionality) and `vec.rows` is the number of vectors to
project, and the same is true for the PCA::DATA_AS_COL case.
```

<a id="sym-702593"></a>

## cv::PCA::project

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2540 · prototype

```
void cv::PCA::project(InputArray vec,OutputArray result) const
```

Комментарий исходника

```
@overload
@param vec input vector(s); must have the same dimensionality and the
same layout as the input data used at PCA phase, that is, if
DATA_AS_ROW are specified, then `vec.cols==data.cols`
(vector dimensionality) and `vec.rows` is the number of vectors to
project, and the same is true for the PCA::DATA_AS_COL case.
@param result output vectors; in case of PCA::DATA_AS_COL, the
output matrix has as many columns as the number of input vectors, this
means that `result.cols==vec.cols` and the number of rows match the
number of principal components (for example, `maxComponents` parameter
passed to the constructor).
```

<a id="sym-702594"></a>

## cv::PCA::backProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2555 · prototype

```
Mat cv::PCA::backProject(InputArray vec) const
```

Комментарий исходника

```
@brief Reconstructs vectors from their PC projections.

The methods are inverse operations to PCA::project. They take PC
coordinates of projected vectors and reconstruct the original vectors.
Unless all the principal components have been retained, the
reconstructed vectors are different from the originals. But typically,
the difference is small if the number of components is large enough (but
still much smaller than the original vector dimensionality). As a
result, PCA is used.
@param vec coordinates of the vectors in the principal component
subspace, the layout and size are the same as of PCA::project output
vectors.
```

<a id="sym-702595"></a>

## cv::PCA::backProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2564 · prototype

```
void cv::PCA::backProject(InputArray vec,OutputArray result) const
```

Комментарий исходника

```
@overload
@param vec coordinates of the vectors in the principal component
subspace, the layout and size are the same as of PCA::project output
vectors.
@param result reconstructed vectors; the layout and size are the same as
of PCA::project input vectors.
```

<a id="sym-702596"></a>

## cv::PCA::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2570 · prototype

```
void cv::PCA::write(FileStorage & fs) const
```

Комментарий исходника

```
@brief write PCA objects

Writes @ref eigenvalues @ref eigenvectors and @ref mean to specified FileStorage
```

<a id="sym-702597"></a>

## cv::PCA::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2576 · prototype

```
void cv::PCA::read(const FileNode & fn)
```

Комментарий исходника

```
@brief load PCA objects

Loads @ref eigenvalues @ref eigenvectors and @ref mean from specified FileNode
```

<a id="sym-702598"></a>

## cv::LDA::LDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2601 · prototype

```
cv::LDA::LDA(int num_components=0)
```

Комментарий исходника

```
@brief constructor
Initializes a LDA with num_components (default 0).
```

<a id="sym-702599"></a>

## cv::LDA::LDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2608 · prototype

```
cv::LDA::LDA(InputArrayOfArrays src,InputArray labels,int num_components=0)
```

Комментарий исходника

```
Initializes and performs a Discriminant Analysis with Fisher's
Optimization Criterion on given data in src and corresponding labels
in labels. If 0 (or less) number of components are given, they are
automatically determined for given data in computation.
```

<a id="sym-702600"></a>

## cv::LDA::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2612 · prototype

```
void cv::LDA::save(const String & filename) const
```

Комментарий исходника

```
Serializes this object to a given filename.
```

<a id="sym-702601"></a>

## cv::LDA::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2616 · prototype

```
void cv::LDA::load(const String & filename)
```

Комментарий исходника

```
Deserializes this object from a given filename.
```

<a id="sym-702602"></a>

## cv::LDA::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2620 · prototype

```
void cv::LDA::save(FileStorage & fs) const
```

Комментарий исходника

```
Serializes this object to a given cv::FileStorage.
```

<a id="sym-702603"></a>

## cv::LDA::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2624 · prototype

```
void cv::LDA::load(const FileStorage & node)
```

Комментарий исходника

```
Deserializes this object from a given cv::FileStorage.
```

<a id="sym-702604"></a>

## cv::LDA::~LDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2628 · prototype

```
cv::LDA::~LDA()
```

Комментарий исходника

```
destructor
```

<a id="sym-702605"></a>

## cv::LDA::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2632 · prototype

```
void cv::LDA::compute(InputArrayOfArrays src,InputArray labels)
```

Комментарий исходника

```
Compute the discriminants for data in src (row aligned) and labels.
```

<a id="sym-702606"></a>

## cv::LDA::project

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2637 · prototype

```
Mat cv::LDA::project(InputArray src)
```

Комментарий исходника

```
Projects samples into the LDA subspace.
src may be one or more row aligned samples.
```

<a id="sym-702607"></a>

## cv::LDA::reconstruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2642 · prototype

```
Mat cv::LDA::reconstruct(InputArray src)
```

Комментарий исходника

```
Reconstructs projections from the LDA subspace.
src may be one or more row aligned projections.
```

<a id="sym-702608"></a>

## cv::LDA::eigenvectors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2646 · function

```
Mat cv::LDA::eigenvectors() const
```

AST · строки 2646–2646

```
2646 Возвращает _eigenvectors
```

<a id="sym-702609"></a>

## cv::LDA::eigenvalues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2650 · function

```
Mat cv::LDA::eigenvalues() const
```

AST · строки 2650–2650

```
2650 Возвращает _eigenvalues
```

<a id="sym-702610"></a>

## cv::LDA::subspaceProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2652 · prototype

```
Mat cv::LDA::subspaceProject(InputArray W,InputArray mean,InputArray src)
```

Реализация для этой записи пока не установлена.

<a id="sym-702611"></a>

## cv::LDA::subspaceReconstruct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2653 · prototype

```
Mat cv::LDA::subspaceReconstruct(InputArray W,InputArray mean,InputArray src)
```

Реализация для этой записи пока не установлена.

<a id="sym-702612"></a>

## cv::LDA::lda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2659 · prototype

```
void cv::LDA::lda(InputArrayOfArrays src,InputArray labels)
```

Реализация для этой записи пока не установлена.

<a id="sym-702613"></a>

## cv::SVD::SVD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2696 · prototype

```
cv::SVD::SVD()
```

[Разбор связанной реализации](symbols-0710.md#sym-709984)

Комментарий исходника

```
@brief the default constructor

initializes an empty SVD structure
```

<a id="sym-702614"></a>

## cv::SVD::SVD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2703 · prototype

```
cv::SVD::SVD(InputArray src,int flags=0)
```

[Разбор связанной реализации](symbols-0710.md#sym-709985)

Комментарий исходника

```
@overload
initializes an empty SVD structure and then calls SVD::operator()
@param src decomposed matrix. The depth has to be CV_32F or CV_64F.
@param flags operation flags (SVD::Flags)
```

<a id="sym-702615"></a>

## cv::SVD::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2716 · prototype

```
SVD & cv::SVD::operator ()(InputArray src,int flags=0)
```

Комментарий исходника

```
@brief the operator that performs SVD. The previously allocated u, w and vt are released.

The operator performs the singular value decomposition of the supplied
matrix. The u,`vt` , and the vector of singular values w are stored in
the structure. The same SVD structure can be reused many times with
different matrices. Each time, if needed, the previous u,`vt` , and w
are reclaimed and the new matrices are created, which is all handled by
Mat::create.
@param src decomposed matrix. The depth has to be CV_32F or CV_64F.
@param flags operation flags (SVD::Flags)
```

<a id="sym-702616"></a>

## cv::SVD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2735 · prototype

```
void cv::SVD::compute(InputArray src,OutputArray w,OutputArray u,OutputArray vt,int flags=0)
```

Комментарий исходника

```
@brief decomposes matrix and stores the results to user-provided matrices

The methods/functions perform SVD of matrix. Unlike SVD::SVD constructor
and SVD::operator(), they store the results to the user-provided
matrices:

@code{.cpp}
Mat A, w, u, vt;
SVD::compute(A, w, u, vt);
@endcode

@param src decomposed matrix. The depth has to be CV_32F or CV_64F.
@param w calculated singular values
@param u calculated left singular vectors
@param vt transposed matrix of right singular vectors
@param flags operation flags - see SVD::Flags.
```

<a id="sym-702617"></a>

## cv::SVD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2744 · prototype

```
void cv::SVD::compute(InputArray src,OutputArray w,int flags=0)
```

Комментарий исходника

```
@overload
computes singular values of a matrix
@param src decomposed matrix. The depth has to be CV_32F or CV_64F.
@param w calculated singular values
@param flags operation flags - see SVD::Flags.
```

<a id="sym-702618"></a>

## cv::SVD::backSubst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2748 · prototype

```
void cv::SVD::backSubst(InputArray w,InputArray u,InputArray vt,InputArray rhs,OutputArray dst)
```

Комментарий исходника

```
@brief performs back substitution
```

<a id="sym-702619"></a>

## cv::SVD::solveZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2762 · prototype

```
void cv::SVD::solveZ(InputArray src,OutputArray dst)
```

[Разбор связанной реализации](symbols-0710.md#sym-709986)

Комментарий исходника

```
@brief solves an under-determined singular linear system

The method finds a unit-length solution x of a singular linear system
A\*x = 0. Depending on the rank of A, there can be no solutions, a
single solution or an infinite number of solutions. In general, the
algorithm solves the following problem:
\f[dst =  \arg \min _{x:  \| x \| =1}  \| src  \cdot x  \|\f]
@param src left-hand-side matrix.
@param dst found solution.
```

<a id="sym-702620"></a>

## cv::SVD::backSubst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2786 · prototype

```
void cv::SVD::backSubst(InputArray rhs,OutputArray dst) const
```

Комментарий исходника

```
@brief performs a singular value back substitution.

The method calculates a back substitution for the specified right-hand
side:

\f[\texttt{x} =  \texttt{vt} ^T  \cdot diag( \texttt{w} )^{-1}  \cdot \texttt{u} ^T  \cdot \texttt{rhs} \sim \texttt{A} ^{-1}  \cdot \texttt{rhs}\f]

Using this technique you can either get a very accurate solution of the
convenient linear system, or the best (in the least-squares terms)
pseudo-solution of an overdetermined linear system.

@param rhs right-hand side of a linear system (u\*w\*v')\*dst = rhs to
be solved, where A has been previously decomposed.

@param dst found solution of the system.

@note Explicit SVD with the further back substitution only makes sense
if you need to solve many linear systems with the same left-hand side
(for example, src ). If all you need is to solve a single system
(possibly with multiple rhs immediately available), simply call solve
add pass #DECOMP_SVD there. It does absolutely the same thing.
```

<a id="sym-702621"></a>

## cv::SVD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2790 · prototype

```
void cv::SVD::compute(const Matx<_Tp,m,n> & a,Matx<_Tp,nm,1> & w,Matx<_Tp,m,nm> & u,Matx<_Tp,n,nm> & vt)
```

[Разбор связанной реализации](symbols-0710.md#sym-709987)

Комментарий исходника

```
@todo document
```

<a id="sym-702622"></a>

## cv::SVD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2794 · prototype

```
void cv::SVD::compute(const Matx<_Tp,m,n> & a,Matx<_Tp,nm,1> & w)
```

[Разбор связанной реализации](symbols-0710.md#sym-709988)

Комментарий исходника

```
@todo document
```

<a id="sym-702623"></a>

## cv::SVD::backSubst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2798 · prototype

```
void cv::SVD::backSubst(const Matx<_Tp,nm,1> & w,const Matx<_Tp,m,nm> & u,const Matx<_Tp,n,nm> & vt,const Matx<_Tp,m,nb> & rhs,Matx<_Tp,n,nb> & dst)
```

[Разбор связанной реализации](symbols-0710.md#sym-709989)

Комментарий исходника

```
@todo document
```

<a id="sym-702624"></a>

## cv::RNG::RNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2830 · prototype

```
cv::RNG::RNG()
```

[Разбор связанной реализации](symbols-0710.md#sym-709990)

Комментарий исходника

```
@brief constructor

These are the RNG constructors. The first form sets the state to some
pre-defined value, equal to 2\*\*32-1 in the current implementation. The
second form sets the state to the specified value. If you passed state=0
, the constructor uses the above default value instead to avoid the
singular random number sequence, consisting of all zeros.
```

<a id="sym-702625"></a>

## cv::RNG::RNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2834 · prototype

```
cv::RNG::RNG(uint64 state)
```

[Разбор связанной реализации](symbols-0710.md#sym-709991)

Комментарий исходника

```
@overload
@param state 64-bit value used to initialize the RNG.
```

<a id="sym-702626"></a>

## cv::RNG::next

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2837 · prototype

```
unsigned cv::RNG::next()
```

[Разбор связанной реализации](symbols-0711.md#sym-710006)

Комментарий исходника

```
The method updates the state using the MWC algorithm and returns the
next 32-bit random number.
```

<a id="sym-702627"></a>

## cv::RNG::operator uchar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2845 · prototype

```
cv::RNG::operator uchar()
```

[Разбор связанной реализации](symbols-0710.md#sym-709992)

Комментарий исходника

```
Each of the methods updates the state using the MWC algorithm and
returns the next random number of the specified type. In case of integer
types, the returned number is from the available value range for the
specified type. In case of floating-point types, the returned value is
from [0,1) range.
```

<a id="sym-702628"></a>

## cv::RNG::operator schar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2847 · prototype

```
cv::RNG::operator schar()
```

[Разбор связанной реализации](symbols-0710.md#sym-709993)

Комментарий исходника

```
@overload
```

<a id="sym-702629"></a>

## cv::RNG::operator ushort

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2849 · prototype

```
cv::RNG::operator ushort()
```

[Разбор связанной реализации](symbols-0710.md#sym-709994)

Комментарий исходника

```
@overload
```

<a id="sym-702630"></a>

## cv::RNG::operator short

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2851 · prototype

```
cv::RNG::operator short()
```

[Разбор связанной реализации](symbols-0710.md#sym-709995)

Комментарий исходника

```
@overload
```

<a id="sym-702631"></a>

## cv::RNG::operator unsigned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2853 · prototype

```
cv::RNG::operator unsigned()
```

[Разбор связанной реализации](symbols-0710.md#sym-709997)

Комментарий исходника

```
@overload
```

<a id="sym-702632"></a>

## cv::RNG::operator int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2855 · prototype

```
cv::RNG::operator int()
```

[Разбор связанной реализации](symbols-0710.md#sym-709996)

Комментарий исходника

```
@overload
```

<a id="sym-702633"></a>

## cv::RNG::operator float

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2857 · prototype

```
cv::RNG::operator float()
```

[Разбор связанной реализации](symbols-0710.md#sym-709998)

Комментарий исходника

```
@overload
```

<a id="sym-702634"></a>

## cv::RNG::operator double

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2859 · prototype

```
cv::RNG::operator double()
```

[Разбор связанной реализации](symbols-0710.md#sym-709999)

Комментарий исходника

```
@overload
```

<a id="sym-702635"></a>

## cv::RNG::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2868 · prototype

```
unsigned cv::RNG::operator ()()
```

[Разбор связанной реализации](symbols-0711.md#sym-710001)

Комментарий исходника

```
@brief returns a random integer sampled uniformly from [0, N).

The methods transform the state using the MWC algorithm and return the
next random number. The first form is equivalent to RNG::next . The
second form returns the random number modulo N , which means that the
result is in the range [0, N) .
```

<a id="sym-702636"></a>

## cv::RNG::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2872 · prototype

```
unsigned cv::RNG::operator ()(unsigned N)
```

[Разбор связанной реализации](symbols-0710.md#sym-710000)

Комментарий исходника

```
@overload
@param N upper non-inclusive boundary of the returned random number.
```

<a id="sym-702637"></a>

## cv::RNG::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2910 · prototype

```
int cv::RNG::uniform(int a,int b)
```

[Разбор связанной реализации](symbols-0711.md#sym-710002)

Комментарий исходника

```
@brief returns uniformly distributed integer random number from [a,b) range

The methods transform the state using the MWC algorithm and return the
next uniformly-distributed random number of the specified type, deduced
from the input parameter type, from the range [a, b) . There is a nuance
illustrated by the following sample:

@code{.cpp}
RNG rng;

// always produces 0
double a = rng.uniform(0, 1);

// produces double from [0, 1)
double a1 = rng.uniform((double)0, (double)1);

// produces float from [0, 1)
float b = rng.uniform(0.f, 1.f);

// produces double from [0, 1)
double c = rng.uniform(0., 1.);

// may cause compiler error because of ambiguity:
//  RNG::uniform(0, (int)0.999999)? or RNG::uniform((double)0, 0.99999)?
double d = rng.uniform(0, 0.999999);
@endcode

The compiler does not take into account the type of the variable to
which you assign the result of RNG::uniform . The only thing that
matters to the compiler is the type of a and b parameters. So, if you
want a floating-point random number, but the range boundaries are
integer numbers, either put dots in the end, if they are constants, or
use explicit type cast operators, as in the a1 initialization above.
@param a lower inclusive boundary of the returned random number.
@param b upper non-inclusive boundary of the returned random number.
```

<a id="sym-702638"></a>

## cv::RNG::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2912 · prototype

```
float cv::RNG::uniform(float a,float b)
```

[Разбор связанной реализации](symbols-0711.md#sym-710003)

Комментарий исходника

```
@overload
```

<a id="sym-702639"></a>

## cv::RNG::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2914 · prototype

```
double cv::RNG::uniform(double a,double b)
```

[Разбор связанной реализации](symbols-0711.md#sym-710004)

Комментарий исходника

```
@overload
```

<a id="sym-702640"></a>

## cv::RNG::fill

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2950 · prototype

```
void cv::RNG::fill(InputOutputArray mat,int distType,InputArray a,InputArray b,bool saturateRange=false)
```

Комментарий исходника

```
@brief Fills arrays with random numbers.

@param mat 2D or N-dimensional matrix; currently matrices with more than
4 channels are not supported by the methods, use Mat::reshape as a
possible workaround.
@param distType distribution type, RNG::UNIFORM or RNG::NORMAL.
@param a first distribution parameter; in case of the uniform
distribution, this is an inclusive lower boundary, in case of the normal
distribution, this is a mean value.
@param b second distribution parameter; in case of the uniform
distribution, this is a non-inclusive upper boundary, in case of the
normal distribution, this is a standard deviation (diagonal of the
standard deviation matrix or the full standard deviation matrix).
@param saturateRange pre-saturation flag; for uniform distribution only;
if true, the method will first convert a and b to the acceptable value
range (according to the mat datatype) and then will generate uniformly
distributed random numbers within the range [saturate(a), saturate(b)),
if saturateRange=false, the method will generate uniformly distributed
random numbers in the original range [a, b) and then will saturate them,
it means, for example, that
<tt>theRNG().fill(mat_8u, RNG::UNIFORM, -DBL_MAX, DBL_MAX)</tt> will likely
produce array mostly filled with 0's and 255's, since the range (0, 255)
is significantly smaller than [-DBL_MAX, DBL_MAX).

Each of the methods fills the matrix with the random values from the
specified distribution. As the new numbers are generated, the RNG state
is updated accordingly. In case of multiple-channel images, every
channel is filled independently, which means that RNG cannot generate
samples from the multi-dimensional Gaussian distribution with
non-diagonal covariance matrix directly. To do that, the method
generates samples from multi-dimensional standard Gaussian distribution
with zero mean and identity covariation matrix, and then transforms them
using transform to get samples from the specified Gaussian distribution.
```

<a id="sym-702641"></a>

## cv::RNG::gaussian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2960 · prototype

```
double cv::RNG::gaussian(double sigma)
```

Комментарий исходника

```
@brief Returns the next random number sampled from the Gaussian distribution
@param sigma standard deviation of the distribution.

The method transforms the state using the MWC algorithm and returns the
next random number from the Gaussian distribution N(0,sigma) . That is,
the mean value of the returned random numbers is zero and the standard
deviation is the specified sigma .
```

<a id="sym-702642"></a>

## cv::RNG::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2964 · prototype

```
bool cv::RNG::operator ==(const RNG & other) const
```

[Разбор связанной реализации](symbols-0711.md#sym-710005)

<a id="sym-702643"></a>

## cv::RNG_MT19937::RNG_MT19937

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2975 · prototype

```
cv::RNG_MT19937::RNG_MT19937()
```

Вхождение вызова · строки 2975–2975

```
2975 В теле другой функции вызывается RNG_MT19937(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-702644"></a>

## cv::RNG_MT19937::RNG_MT19937

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2976 · prototype

```
cv::RNG_MT19937::RNG_MT19937(unsigned s)
```

Реализация для этой записи пока не установлена.

<a id="sym-702645"></a>

## cv::RNG_MT19937::seed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2977 · prototype

```
void cv::RNG_MT19937::seed(unsigned s)
```

Реализация для этой записи пока не установлена.

<a id="sym-702646"></a>

## cv::RNG_MT19937::next

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2979 · prototype

```
unsigned cv::RNG_MT19937::next()
```

Реализация для этой записи пока не установлена.

<a id="sym-702647"></a>

## cv::RNG_MT19937::operator int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2981 · prototype

```
cv::RNG_MT19937::operator int()
```

Реализация для этой записи пока не установлена.

<a id="sym-702648"></a>

## cv::RNG_MT19937::operator unsigned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2982 · prototype

```
cv::RNG_MT19937::operator unsigned()
```

Реализация для этой записи пока не установлена.

<a id="sym-702649"></a>

## cv::RNG_MT19937::operator float

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2983 · prototype

```
cv::RNG_MT19937::operator float()
```

Реализация для этой записи пока не установлена.

<a id="sym-702650"></a>

## cv::RNG_MT19937::operator double

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2984 · prototype

```
cv::RNG_MT19937::operator double()
```

Реализация для этой записи пока не установлена.

<a id="sym-702651"></a>

## cv::RNG_MT19937::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2986 · prototype

```
unsigned cv::RNG_MT19937::operator ()(unsigned N)
```

Реализация для этой записи пока не установлена.

<a id="sym-702652"></a>

## cv::RNG_MT19937::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2987 · prototype

```
unsigned cv::RNG_MT19937::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-702653"></a>

## cv::RNG_MT19937::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2990 · prototype

```
int cv::RNG_MT19937::uniform(int a,int b)
```

Комментарий исходника

```
@brief returns uniformly distributed integer random number from [a,b) range
```

<a id="sym-702654"></a>

## cv::RNG_MT19937::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2992 · prototype

```
float cv::RNG_MT19937::uniform(float a,float b)
```

Комментарий исходника

```
@brief returns uniformly distributed floating-point random number from [a,b) range
```

<a id="sym-702655"></a>

## cv::RNG_MT19937::uniform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 2994 · prototype

```
double cv::RNG_MT19937::uniform(double a,double b)
```

Комментарий исходника

```
@brief returns uniformly distributed double-precision floating-point random number from [a,b) range
```

<a id="sym-702656"></a>

## cv::kmeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3044 · prototype

```
CV_EXPORTS_W double cv::kmeans(InputArray data,int K,InputOutputArray bestLabels,TermCriteria criteria,int attempts,int flags,OutputArray centers=noArray ())
```

Комментарий исходника

```
@brief Finds centers of clusters and groups input samples around the clusters.

The function kmeans implements a k-means algorithm that finds the centers of cluster_count clusters
and groups the input samples around the clusters. As an output, \f$\texttt{bestLabels}_i\f$ contains a
0-based cluster index for the sample stored in the \f$i^{th}\f$ row of the samples matrix.

@note
-   (Python) An example on K-means clustering can be found at
opencv_source_code/samples/python/kmeans.py
@param data Data for clustering. An array of N-Dimensional points with float coordinates is needed.
Examples of this array can be:
-   Mat points(count, 2, CV_32F);
-   Mat points(count, 1, CV_32FC2);
-   Mat points(1, count, CV_32FC2);
-   std::vector\<cv::Point2f\> points(sampleCount);
@param K Number of clusters to split the set by.
@param bestLabels Input/output integer array that stores the cluster indices for every sample.
@param criteria The algorithm termination criteria, that is, the maximum number of iterations and/or
the desired accuracy. The accuracy is specified as criteria.epsilon. As soon as each of the cluster
centers moves by less than criteria.epsilon on some iteration, the algorithm stops.
@param attempts Flag to specify the number of times the algorithm is executed using different
initial labellings. The algorithm returns the labels that yield the best compactness (see the last
function parameter).
@param flags Flag that can take values of cv::KmeansFlags
@param centers Output matrix of the cluster centers, one row per each cluster center.
@return The function returns the compactness measure that is computed as
\f[\sum _i  \| \texttt{samples} _i -  \texttt{centers} _{ \texttt{labels} _i} \| ^2\f]
after every attempt. The best (minimum) value is chosen and the corresponding labels and the
compactness value are returned by the function. Basically, you can use only the core of the
function, set the number of attempts to 1, initialize labels each time using a custom algorithm,
pass them with the ( flags = #KMEANS_USE_INITIAL_LABELS ) flag, and then choose the best
(most-compact) clustering.
```

<a id="sym-702657"></a>

## cv::Formatted::next

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3059 · prototype

```
const char * cv::Formatted::next()
```

Явное объявление · строки 3059–3059

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702658"></a>

## cv::Formatted::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3060 · prototype

```
void cv::Formatted::reset()
```

Явное объявление · строки 3060–3060

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702659"></a>

## cv::Formatted::~Formatted

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3061 · prototype

```
cv::Formatted::~Formatted()
```

Реализация для этой записи пока не установлена.

<a id="sym-702660"></a>

## cv::Formatter::~Formatter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3077 · prototype

```
cv::Formatter::~Formatter()
```

Реализация для этой записи пока не установлена.

<a id="sym-702661"></a>

## cv::Formatter::format

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3079 · prototype

```
Ptr<Formatted> cv::Formatter::format(const Mat & mtx) const
```

Явное объявление · строки 3079–3079

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702662"></a>

## cv::Formatter::set16fPrecision

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3081 · prototype

```
void cv::Formatter::set16fPrecision(int p=4)
```

Явное объявление · строки 3081–3081

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702663"></a>

## cv::Formatter::set32fPrecision

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3082 · prototype

```
void cv::Formatter::set32fPrecision(int p=8)
```

Явное объявление · строки 3082–3082

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702664"></a>

## cv::Formatter::set64fPrecision

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3083 · prototype

```
void cv::Formatter::set64fPrecision(int p=16)
```

Явное объявление · строки 3083–3083

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702665"></a>

## cv::Formatter::setMultiline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3084 · prototype

```
void cv::Formatter::setMultiline(bool ml=true)
```

Явное объявление · строки 3084–3084

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702666"></a>

## cv::Formatter::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3086 · prototype

```
Ptr<Formatter> cv::Formatter::get(Formatter::FormatType fmt=FMT_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-702667"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3091 · function

```
String & cv::operator <<(String & out,Ptr<Formatted> fmtd)
```

Границы Ctags · строки 3091–3097

```
3093 Вызывает fmtd->reset()
3094 Цикл — for(const char* str = fmtd->next(); str; str = fmtd->next())
3095   Обновляет out операцией += с cv::String(str)
3096 Возвращает out
```

<a id="sym-702668"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3100 · function

```
String & cv::operator <<(String & out,const Mat & mtx)
```

Границы Ctags · строки 3100–3103

```
3102 Возвращает out << Formatter::get()->format(mtx)
```

<a id="sym-702669"></a>

## cv::Algorithm::Algorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3126 · prototype

```
cv::Algorithm::Algorithm()
```

Вхождение вызова · строки 3126–3126

```
3126 В теле другой функции вызывается Algorithm(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-702670"></a>

## cv::Algorithm::~Algorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3127 · prototype

```
cv::Algorithm::~Algorithm()
```

Реализация для этой записи пока не установлена.

<a id="sym-702671"></a>

## cv::Algorithm::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3131 · function

```
CV_WRAP void cv::Algorithm::clear()
```

AST · строки 3131–3131

```
3131 Пустое тело функции.
```

<a id="sym-702672"></a>

## cv::Algorithm::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3135 · function

```
void cv::Algorithm::write(FileStorage & fs) const
```

Передаёт управление CV_UNUSED с аргументами fs. Сам вызов записан как отдельная инструкция.

AST · строки 3135–3135

```
3135 Вызывает CV_UNUSED(fs)
```

<a id="sym-702673"></a>

## cv::Algorithm::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3140 · prototype

```
CV_WRAP void cv::Algorithm::write(const Ptr<FileStorage> & fs,const String & name=String ()) const
```

Комментарий исходника

```
@brief simplified API for language bindings
@overload
```

<a id="sym-702674"></a>

## cv::Algorithm::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3144 · function

```
CV_WRAP void cv::Algorithm::read(const FileNode & fn)
```

Передаёт управление CV_UNUSED с аргументами fn. Сам вызов записан как отдельная инструкция.

AST · строки 3144–3144

```
3144 Вызывает CV_UNUSED(fn)
```

<a id="sym-702675"></a>

## cv::Algorithm::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3148 · function

```
CV_WRAP bool cv::Algorithm::empty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3148–3148

```
3148 Возвращает false
```

<a id="sym-702676"></a>

## cv::Algorithm::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3161 · function

```
Ptr<_Tp> cv::Algorithm::read(const FileNode & fn)
```

AST · строки 3161–3166

```
3163 Объявляет — Ptr<_Tp> obj = _Tp::create();
3164 Вызывает obj->read(fn)
3165 Возвращает !obj->empty() ? obj : Ptr<_Tp>()
```

<a id="sym-702677"></a>

## cv::Algorithm::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3180 · function

```
Ptr<_Tp> cv::Algorithm::load(const String & filename,const String & objname=String ())
```

AST · строки 3180–3189

```
3182 Объявляет — FileStorage fs(filename, FileStorage::READ);
3183 Вызывает CV_Assert(fs.isOpened())
3184 Объявляет — FileNode fn = objname.empty() ? fs.getFirstTopLevelNode() : fs[objname];
3185 Если (fn.empty())
3185   Возвращает Ptr<_Tp>()
3186 Объявляет — Ptr<_Tp> obj = _Tp::create();
3187 Вызывает obj->read(fn)
3188 Возвращает !obj->empty() ? obj : Ptr<_Tp>()
```

<a id="sym-702678"></a>

## cv::Algorithm::loadFromString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3201 · function

```
Ptr<_Tp> cv::Algorithm::loadFromString(const String & strModel,const String & objname=String ())
```

AST · строки 3201–3208

```
3203 Объявляет — FileStorage fs(strModel, FileStorage::READ + FileStorage::MEMORY);
3204 Объявляет — FileNode fn = objname.empty() ? fs.getFirstTopLevelNode() : fs[objname];
3205 Объявляет — Ptr<_Tp> obj = _Tp::create();
3206 Вызывает obj->read(fn)
3207 Возвращает !obj->empty() ? obj : Ptr<_Tp>()
```

<a id="sym-702679"></a>

## cv::Algorithm::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3212 · prototype

```
CV_WRAP void cv::Algorithm::save(const String & filename) const
```

Комментарий исходника

```
Saves the algorithm to a file.
In order to make this method work, the derived class must implement Algorithm::write(FileStorage& fs).
```

<a id="sym-702680"></a>

## cv::Algorithm::getDefaultName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3216 · prototype

```
CV_WRAP String cv::Algorithm::getDefaultName() const
```

Комментарий исходника

```
Returns the algorithm string identifier.
This string is used as top level xml/yml node tag when the object is saved to a file or string.
```

<a id="sym-702681"></a>

## cv::Algorithm::writeFormat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core.hpp, строка 3219 · prototype

```
void cv::Algorithm::writeFormat(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-702682"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 135 · prototype

```
cv::Affine3::Affine3()
```

[Разбор связанной реализации](symbols-0703.md#sym-702713)

Комментарий исходника

```
! Default constructor. It represents a 4x4 identity matrix.
```

<a id="sym-702683"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 138 · prototype

```
cv::Affine3::Affine3(const Mat4 & affine)
```

[Разбор связанной реализации](symbols-0703.md#sym-702714)

Комментарий исходника

```
! Augmented affine matrix
```

<a id="sym-702684"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 153 · prototype

```
cv::Affine3::Affine3(const Mat3 & R,const Vec3 & t=Vec3::all (0))
```

[Разбор связанной реализации](symbols-0703.md#sym-702715)

Комментарий исходника

```
The resulting 4x4 matrix is

 \f[
 \begin{bmatrix}
 R & t\\
 0 & 1\\
 \end{bmatrix}
 \f]

@param R 3x3 rotation matrix.
@param t 3x1 translation vector.
```

<a id="sym-702685"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 164 · prototype

```
cv::Affine3::Affine3(const Vec3 & rvec,const Vec3 & t=Vec3::all (0))
```

[Разбор связанной реализации](symbols-0703.md#sym-702716)

Комментарий исходника

```
Rodrigues vector.

The last row of the current matrix is set to [0,0,0,1].

@param rvec 3x1 rotation vector. Its direction indicates the rotation axis and its length
            indicates the rotation angle in radian (using right hand rule).
@param t 3x1 translation vector.
```

<a id="sym-702686"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 179 · prototype

```
cv::Affine3::Affine3(const Mat & data,const Vec3 & t=Vec3::all (0))
```

Комментарий исходника

```
Combines all constructors above. Supports 4x4, 3x4, 3x3, 1x3, 3x1 sizes of data matrix.

The last row of the current matrix is set to [0,0,0,1] when data is not 4x4.

@param data 1-channel matrix.
            when it is 4x4, it is copied to the current matrix and t is not used.
            When it is 3x4, it is copied to the upper part 3x4 of the current matrix and t is not used.
            When it is 3x3, it is copied to the upper left 3x3 part of the current matrix.
            When it is 3x1 or 1x3, it is treated as a rotation vector and the Rodrigues formula is used
                            to compute a 3x3 rotation matrix.
@param t 3x1 translation vector. It is used only when data is neither 4x4 nor 3x4.
```

<a id="sym-702687"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 182 · prototype

```
cv::Affine3::Affine3(const float_type * vals)
```

[Разбор связанной реализации](symbols-0703.md#sym-702718)

Комментарий исходника

```
! From 16-element array
```

<a id="sym-702688"></a>

## cv::Affine3::Identity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 185 · prototype

```
Affine3 cv::Affine3::Identity()
```

Комментарий исходника

```
! Create an 4x4 identity transform
```

<a id="sym-702689"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 196 · prototype

```
void cv::Affine3::rotation(const Mat3 & R)
```

[Разбор связанной реализации](symbols-0703.md#sym-702720)

Комментарий исходника

```
Rotation matrix.

Copy the rotation matrix to the upper left 3x3 part of the current matrix.
The remaining elements of the current matrix are not changed.

@param R 3x3 rotation matrix.
```

<a id="sym-702690"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 206 · prototype

```
void cv::Affine3::rotation(const Vec3 & rvec)
```

[Разбор связанной реализации](symbols-0703.md#sym-702721)

Комментарий исходника

```
Rodrigues vector.

It sets the upper left 3x3 part of the matrix. The remaining part is unaffected.

@param rvec 3x1 rotation vector. The direction indicates the rotation axis and
            its length indicates the rotation angle in radian (using the right thumb convention).
```

<a id="sym-702691"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 218 · prototype

```
void cv::Affine3::rotation(const Mat & data)
```

Комментарий исходника

```
Combines rotation methods above. Supports 3x3, 1x3, 3x1 sizes of data matrix.

It sets the upper left 3x3 part of the matrix. The remaining part is unaffected.

@param data 1-channel matrix.
            When it is a 3x3 matrix, it sets the upper left 3x3 part of the current matrix.
            When it is a 1x3 or 3x1 matrix, it is used as a rotation vector. The Rodrigues formula
            is used to compute the rotation matrix and sets the upper left 3x3 part of the current matrix.
```

<a id="sym-702692"></a>

## cv::Affine3::linear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 227 · prototype

```
void cv::Affine3::linear(const Mat3 & L)
```

[Разбор связанной реализации](symbols-0703.md#sym-702723)

Комментарий исходника

```
Copy the 3x3 matrix L to the upper left part of the current matrix

It sets the upper left 3x3 part of the matrix. The remaining part is unaffected.

@param L 3x3 matrix.
```

<a id="sym-702693"></a>

## cv::Affine3::translation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 236 · prototype

```
void cv::Affine3::translation(const Vec3 & t)
```

[Разбор связанной реализации](symbols-0703.md#sym-702724)

Комментарий исходника

```
Copy t to the first three elements of the last column of the current matrix

It sets the upper right 3x1 part of the matrix. The remaining part is unaffected.

@param t 3x1 translation vector.
```

<a id="sym-702694"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 239 · prototype

```
Mat3 cv::Affine3::rotation() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702725)

Комментарий исходника

```
! @return the upper left 3x3 part
```

<a id="sym-702695"></a>

## cv::Affine3::linear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 242 · prototype

```
Mat3 cv::Affine3::linear() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702726)

Комментарий исходника

```
! @return the upper left 3x3 part
```

<a id="sym-702696"></a>

## cv::Affine3::translation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 245 · prototype

```
Vec3 cv::Affine3::translation() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702727)

Комментарий исходника

```
! @return the upper right 3x1 part
```

<a id="sym-702697"></a>

## cv::Affine3::rvec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 252 · prototype

```
Vec3 cv::Affine3::rvec() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702728)

Комментарий исходника

```
! Rodrigues vector.
! @return a vector representing the upper left 3x3 rotation matrix of the current matrix.
! @warning  Since the mapping between rotation vectors and rotation matrices is many to one,
!           this function returns only one rotation vector that represents the current rotation matrix,
!           which is not necessarily the same one set by `rotation(const Vec3& rvec)`.
```

<a id="sym-702698"></a>

## cv::Affine3::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 255 · prototype

```
Affine3 cv::Affine3::inv(int method=cv::DECOMP_SVD) const
```

Комментарий исходника

```
! @return the inverse of the current matrix.
```

<a id="sym-702699"></a>

## cv::Affine3::rotate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 258 · prototype

```
Affine3 cv::Affine3::rotate(const Mat3 & R) const
```

Комментарий исходника

```
! a.rotate(R) is equivalent to Affine(R, 0) * a;
```

<a id="sym-702700"></a>

## cv::Affine3::rotate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 261 · prototype

```
Affine3 cv::Affine3::rotate(const Vec3 & rvec) const
```

Комментарий исходника

```
! a.rotate(rvec) is equivalent to Affine(rvec, 0) * a;
```

<a id="sym-702701"></a>

## cv::Affine3::translate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 264 · prototype

```
Affine3 cv::Affine3::translate(const Vec3 & t) const
```

Комментарий исходника

```
! a.translate(t) is equivalent to Affine(E, t) * a, where E is an identity matrix
```

<a id="sym-702702"></a>

## cv::Affine3::concatenate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 267 · prototype

```
Affine3 cv::Affine3::concatenate(const Affine3 & affine) const
```

Комментарий исходника

```
! a.concatenate(affine) is equivalent to affine * a;
```

<a id="sym-702703"></a>

## cv::Affine3::operator Affine3<Y>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 269 · prototype

```
cv::Affine3::operator Affine3<Y>() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702734)

<a id="sym-702704"></a>

## cv::Affine3::cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 271 · prototype

```
Affine3<Y> cv::Affine3::cast() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702735)

<a id="sym-702705"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 276 · prototype

```
cv::Affine3::Affine3(const Eigen::Transform<T,3,Eigen::Affine,(Eigen::RowMajor)> & affine)
```

[Разбор связанной реализации](symbols-0703.md#sym-702740)

<a id="sym-702706"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 277 · prototype

```
cv::Affine3::Affine3(const Eigen::Transform<T,3,Eigen::Affine> & affine)
```

[Разбор связанной реализации](symbols-0703.md#sym-702741)

<a id="sym-702707"></a>

## cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine,(Eigen::RowMajor)>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 278 · prototype

```
cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine,(Eigen::RowMajor)>() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702742)

<a id="sym-702708"></a>

## cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 279 · prototype

```
cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine>() const
```

[Разбор связанной реализации](symbols-0703.md#sym-702743)

<a id="sym-702709"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 284 · prototype

```
Affine3<T> cv::operator *(const Affine3<T> & affine1,const Affine3<T> & affine2)
```

Реализация для этой записи пока не установлена.

<a id="sym-702710"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 288 · prototype

```
V cv::operator *(const Affine3<T> & affine,const V & vector)
```

Комментарий исходника

```
! V is a 3-element vector with member fields x, y and z
```

<a id="sym-702711"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 293 · prototype

```
Vec3f cv::operator *(const Affine3f & affine,const Vec3f & vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-702712"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 294 · prototype

```
Vec3d cv::operator *(const Affine3d & affine,const Vec3d & vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-702713"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 332 · function

```
cv::Affine3::Affine3()
```

Границы Ctags · строки 332–334

```
334 Пустое тело функции.
```

<a id="sym-702714"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 337 · function

```
cv::Affine3::Affine3(const Mat4 & affine)
```

Границы Ctags · строки 337–339

```
339 Пустое тело функции.
```

<a id="sym-702715"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 342 · function

```
cv::Affine3::Affine3(const Mat3 & R,const Vec3 & t)
```

Границы Ctags · строки 342–348

```
344 Вызывает rotation(R)
345 Вызывает translation(t)
346 Записывает в matrix.val[12] значение matrix.val[13] = matrix.val[14] = 0
347 Записывает в matrix.val[15] значение 1
```

<a id="sym-702716"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 351 · function

```
cv::Affine3::Affine3(const Vec3 & _rvec,const Vec3 & t)
```

Границы Ctags · строки 351–357

```
353 Вызывает rotation(_rvec)
354 Вызывает translation(t)
355 Записывает в matrix.val[12] значение matrix.val[13] = matrix.val[14] = 0
356 Записывает в matrix.val[15] значение 1
```

<a id="sym-702717"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 360 · function

```
cv::Affine3::Affine3(const cv::Mat & data,const Vec3 & t)
```

Границы Ctags · строки 360–383

```
362 Вызывает CV_Assert(data.type() == cv::traits::Type<T>::value)
363 Вызывает CV_Assert(data.channels() == 1)
365 Если (data.cols == 4 && data.rows == 4)
367   Вызывает data.copyTo(matrix)
368   Завершает вызов без значения
370 Иначе
370   Если (data.cols == 4 && data.rows == 3)
372     Вызывает rotation(data(Rect(0, 0, 3, 3)))
373     Вызывает translation(data(Rect(3, 0, 1, 3)))
375   Иначе
377     Вызывает rotation(data)
378     Вызывает translation(t)
381 Записывает в matrix.val[12] значение matrix.val[13] = matrix.val[14] = 0
382 Записывает в matrix.val[15] значение 1
```

<a id="sym-702718"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 386 · function

```
cv::Affine3::Affine3(const float_type * vals)
```

Границы Ctags · строки 386–387

```
387 Пустое тело функции.
```

<a id="sym-702719"></a>

## cv::Affine3::Identity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 390 · function

```
cv::Affine3<T> cv::Affine3::Identity()
```

Границы Ctags · строки 390–393

```
392 Возвращает Affine3<T>(cv::Affine3<T>::Mat4::eye())
```

<a id="sym-702720"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 396 · function

```
void cv::Affine3::rotation(const Mat3 & R)
```

Передаёт управление linear с аргументами R. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 396–399

```
398 Вызывает linear(R)
```

<a id="sym-702721"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 402 · function

```
void cv::Affine3::rotation(const Vec3 & _rvec)
```

Границы Ctags · строки 402–426

```
404 Объявляет — double theta = norm(_rvec);
406 Если (theta < DBL_EPSILON)
407   Вызывает rotation(Mat3::eye())
408 Иначе
410   Объявляет — double c = std::cos(theta);
411   Объявляет — double s = std::sin(theta);
412   Объявляет — double c1 = 1. - c;
413   Объявляет — double itheta = (theta != 0) ? 1./theta : 0.;
415   Объявляет — Point3_<T> r = _rvec*itheta;
417   Объявляет — Mat3 rrt( r.x*r.x, r.x*r.y, r.x*r.z, r.x*r.y, r.y*r.y, r.y*r.z, r.x*r.z, r.y*r.z, r.z*r.z );
418   Объявляет — Mat3 r_x( 0, -r.z, r.y, r.z, 0, -r.x, -r.y, r.x, 0 );
422   Объявляет — Mat3 R = c*Mat3::eye() + c1*rrt + s*r_x;
424   Вызывает rotation(R)
```

<a id="sym-702722"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 430 · function

```
void cv::Affine3::rotation(const cv::Mat & data)
```

Границы Ctags · строки 430–449

```
432 Вызывает CV_Assert(data.type() == cv::traits::Type<T>::value)
433 Вызывает CV_Assert(data.channels() == 1)
435 Если (data.cols == 3 && data.rows == 3)
437   Объявляет — Mat3 R;
438   Вызывает data.copyTo(R)
439   Вызывает rotation(R)
441 Иначе
441   Если ((data.cols == 3 && data.rows == 1) || (data.cols == 1 && data.rows == 3))
443     Объявляет — Vec3 _rvec;
444     Вызывает data.reshape(1, 3).copyTo(_rvec)
445     Вызывает rotation(_rvec)
447   Иначе
448     Вызывает CV_Error(Error::StsError, "Input matrix can only be 3x3, 1x3 or 3x1")
```

<a id="sym-702723"></a>

## cv::Affine3::linear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 452 · function

```
void cv::Affine3::linear(const Mat3 & L)
```

Границы Ctags · строки 452–457

```
454 Записывает в matrix.val[0] значение L.val[0]
454 Записывает в matrix.val[1] значение L.val[1]
454 Записывает в matrix.val[ 2] значение L.val[2]
455 Записывает в matrix.val[4] значение L.val[3]
455 Записывает в matrix.val[5] значение L.val[4]
455 Записывает в matrix.val[ 6] значение L.val[5]
456 Записывает в matrix.val[8] значение L.val[6]
456 Записывает в matrix.val[9] значение L.val[7]
456 Записывает в matrix.val[10] значение L.val[8]
```

<a id="sym-702724"></a>

## cv::Affine3::translation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 460 · function

```
void cv::Affine3::translation(const Vec3 & t)
```

Границы Ctags · строки 460–463

```
462 Записывает в matrix.val[3] значение t[0]
462 Записывает в matrix.val[7] значение t[1]
462 Записывает в matrix.val[11] значение t[2]
```

<a id="sym-702725"></a>

## cv::Affine3::rotation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 466 · function

```
cv::Affine3<T>::Mat3 cv::Affine3::rotation() const
```

Возвращает результат linear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 466–469

```
468 Возвращает linear()
```

<a id="sym-702726"></a>

## cv::Affine3::linear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 472 · function

```
cv::Affine3<T>::Mat3 cv::Affine3::linear() const
```

Границы Ctags · строки 472–479

```
474 Объявляет — typename cv::Affine3<T>::Mat3 R;
475 Записывает в R.val[0] значение matrix.val[0]
475 Записывает в R.val[1] значение matrix.val[1]
475 Записывает в R.val[2] значение matrix.val[ 2]
476 Записывает в R.val[3] значение matrix.val[4]
476 Записывает в R.val[4] значение matrix.val[5]
476 Записывает в R.val[5] значение matrix.val[ 6]
477 Записывает в R.val[6] значение matrix.val[8]
477 Записывает в R.val[7] значение matrix.val[9]
477 Записывает в R.val[8] значение matrix.val[10]
478 Возвращает R
```

<a id="sym-702727"></a>

## cv::Affine3::translation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 482 · function

```
cv::Affine3<T>::Vec3 cv::Affine3::translation() const
```

Возвращает результат Vec3 с аргументами matrix.val[3], matrix.val[7], matrix.val[11]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 482–485

```
484 Возвращает Vec3(matrix.val[3], matrix.val[7], matrix.val[11])
```

<a id="sym-702728"></a>

## cv::Affine3::rvec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 488 · function

```
cv::Affine3<T>::Vec3 cv::Affine3::rvec() const
```

Границы Ctags · строки 488–534

```
490 Объявляет — cv::Vec3d w;
491 Объявляет — cv::Matx33d u, vt, R = rotation();
492 Вызывает cv::SVD::compute(R, w, u, vt, cv::SVD::FULL_UV + cv::SVD::MODIFY_A)
493 Записывает в R значение u * vt
495 Объявляет — double rx = R.val[7] - R.val[5];
496 Объявляет — double ry = R.val[2] - R.val[6];
497 Объявляет — double rz = R.val[3] - R.val[1];
499 Объявляет — double s = std::sqrt((rx*rx + ry*ry + rz*rz)*0.25);
500 Объявляет — double c = (R.val[0] + R.val[4] + R.val[8] - 1) * 0.5;
501 Записывает в c значение c > 1.0 ? 1.0 : c < -1.0 ? -1.0 : c
502 Объявляет — double theta = std::acos(c);
504 Если ( s < 1e-5 )
506   Если ( c > 0 )
507     Записывает в rx значение ry = rz = 0
508   Иначе
510     Объявляет — double t;
511     Записывает в t значение (R.val[0] + 1) * 0.5
512     Записывает в rx значение std::sqrt(std::max(t, 0.0))
513     Записывает в t значение (R.val[4] + 1) * 0.5
514     Записывает в ry значение std::sqrt(std::max(t, 0.0)) * (R.val[1] < 0 ? -1.0 : 1.0)
515     Записывает в t значение (R.val[8] + 1) * 0.5
516     Записывает в rz значение std::sqrt(std::max(t, 0.0)) * (R.val[2] < 0 ? -1.0 : 1.0)
518     Если ( fabs(rx) < fabs(ry) && fabs(rx) < fabs(rz) && (R.val[5] > 0) != (ry*rz > 0) )
519       Записывает в rz значение -rz
520     Обновляет theta операцией /= с std::sqrt(rx*rx + ry*ry + rz*rz)
521     Обновляет rx операцией *= с theta
522     Обновляет ry операцией *= с theta
523     Обновляет rz операцией *= с theta
526 Иначе
528   Объявляет — double vth = 1/(2*s);
529   Обновляет vth операцией *= с theta
530   Обновляет rx операцией *= с vth
530   Обновляет ry операцией *= с vth
530   Обновляет rz операцией *= с vth
533 Возвращает cv::Vec3d(rx, ry, rz)
```

<a id="sym-702729"></a>

## cv::Affine3::inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 537 · function

```
cv::Affine3<T> cv::Affine3::inv(int method) const
```

Возвращает результат matrix.inv с аргументами method. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 537–540

```
539 Возвращает matrix.inv(method)
```

<a id="sym-702730"></a>

## cv::Affine3::rotate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 543 · function

```
cv::Affine3<T> cv::Affine3::rotate(const Mat3 & R) const
```

Границы Ctags · строки 543–564

```
545 Объявляет — Mat3 Lc = linear();
546 Объявляет — Vec3 tc = translation();
547 Объявляет — Mat4 result;
548 Записывает в result.val[12] значение result.val[13] = result.val[14] = 0
549 Записывает в result.val[15] значение 1
551 Цикл — for(int j = 0; j < 3; ++j)
553   Цикл — for(int i = 0; i < 3; ++i)
555     Объявляет — float_type value = 0;
556     Цикл — for(int k = 0; k < 3; ++k)
557       Обновляет value операцией += с R(j, k) * Lc(k, i)
558     Записывает в result(j, i) значение value
561   Записывает в result(j, 3) значение R.row(j).dot(tc.t())
563 Возвращает result
```

<a id="sym-702731"></a>

## cv::Affine3::rotate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 567 · function

```
cv::Affine3<T> cv::Affine3::rotate(const Vec3 & _rvec) const
```

Границы Ctags · строки 567–570

```
569 Возвращает rotate(Affine3f(_rvec).rotation())
```

<a id="sym-702732"></a>

## cv::Affine3::translate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 573 · function

```
cv::Affine3<T> cv::Affine3::translate(const Vec3 & t) const
```

Границы Ctags · строки 573–580

```
575 Объявляет — Mat4 m = matrix;
576 Обновляет m.val[ 3] операцией += с t[0]
577 Обновляет m.val[ 7] операцией += с t[1]
578 Обновляет m.val[11] операцией += с t[2]
579 Возвращает m
```

<a id="sym-702733"></a>

## cv::Affine3::concatenate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 583 · function

```
cv::Affine3<T> cv::Affine3::concatenate(const Affine3<T> & affine) const
```

Границы Ctags · строки 583–586

```
585 Возвращает (*this).rotate(affine.rotation()).translate(affine.translation())
```

<a id="sym-702734"></a>

## cv::Affine3::operator Affine3<Y>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 589 · function

```
cv::Affine3::operator Affine3<Y>() const
```

Границы Ctags · строки 589–592

```
591 Возвращает Affine3<Y>(matrix)
```

<a id="sym-702735"></a>

## cv::Affine3::cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 595 · function

```
cv::Affine3<Y> cv::Affine3::cast() const
```

Границы Ctags · строки 595–598

```
597 Возвращает Affine3<Y>(matrix)
```

<a id="sym-702736"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 601 · function

```
cv::Affine3<T> cv::operator *(const cv::Affine3<T> & affine1,const cv::Affine3<T> & affine2)
```

Возвращает результат affine2.concatenate с аргументами affine1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает affine2.concatenate(affine1)
```

<a id="sym-702737"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 607 · function

```
V cv::operator *(const cv::Affine3<T> & affine,const V & v)
```

AST · строки 607–616

```
609 Объявляет — const typename Affine3<T>::Mat4& m = affine.matrix;
611 Объявляет — V r;
612 Записывает в r.x значение m.val[0] * v.x + m.val[1] * v.y + m.val[ 2] * v.z + m.val[ 3]
613 Записывает в r.y значение m.val[4] * v.x + m.val[5] * v.y + m.val[ 6] * v.z + m.val[ 7]
614 Записывает в r.z значение m.val[8] * v.x + m.val[9] * v.y + m.val[10] * v.z + m.val[11]
615 Возвращает r
```

<a id="sym-702738"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 619 · function

```
cv::Vec3f cv::operator *(const cv::Affine3f & affine,const cv::Vec3f & v)
```

AST · строки 619–627

```
621 Объявляет — const cv::Matx44f& m = affine.matrix;
622 Объявляет — cv::Vec3f r;
623 Записывает в r.val[0] значение m.val[0] * v[0] + m.val[1] * v[1] + m.val[ 2] * v[2] + m.val[ 3]
624 Записывает в r.val[1] значение m.val[4] * v[0] + m.val[5] * v[1] + m.val[ 6] * v[2] + m.val[ 7]
625 Записывает в r.val[2] значение m.val[8] * v[0] + m.val[9] * v[1] + m.val[10] * v[2] + m.val[11]
626 Возвращает r
```

<a id="sym-702739"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 630 · function

```
cv::Vec3d cv::operator *(const cv::Affine3d & affine,const cv::Vec3d & v)
```

AST · строки 630–638

```
632 Объявляет — const cv::Matx44d& m = affine.matrix;
633 Объявляет — cv::Vec3d r;
634 Записывает в r.val[0] значение m.val[0] * v[0] + m.val[1] * v[1] + m.val[ 2] * v[2] + m.val[ 3]
635 Записывает в r.val[1] значение m.val[4] * v[0] + m.val[5] * v[1] + m.val[ 6] * v[2] + m.val[ 7]
636 Записывает в r.val[2] значение m.val[8] * v[0] + m.val[9] * v[1] + m.val[10] * v[2] + m.val[11]
637 Возвращает r
```

<a id="sym-702740"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 645 · function

```
cv::Affine3::Affine3(const Eigen::Transform<T,3,Eigen::Affine,(Eigen::RowMajor)> & affine)
```

Границы Ctags · строки 645–648

```
647 Вызывает cv::Mat(4, 4, cv::traits::Type<T>::value, affine.matrix().data()).copyTo(matrix)
```

<a id="sym-702741"></a>

## cv::Affine3::Affine3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 651 · function

```
cv::Affine3::Affine3(const Eigen::Transform<T,3,Eigen::Affine> & affine)
```

Границы Ctags · строки 651–655

```
653 Объявляет — Eigen::Transform<T, 3, Eigen::Affine, (Eigen::RowMajor)> a = affine;
654 Вызывает cv::Mat(4, 4, cv::traits::Type<T>::value, a.matrix().data()).copyTo(matrix)
```

<a id="sym-702742"></a>

## cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine,(Eigen::RowMajor)>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 658 · function

```
cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine,(Eigen::RowMajor)>() const
```

Границы Ctags · строки 658–664

```
660 Объявляет — Eigen::Transform<T, 3, Eigen::Affine, (Eigen::RowMajor)> r;
661 Объявляет — cv::Mat hdr(4, 4, cv::traits::Type<T>::value, r.matrix().data());
662 Вызывает cv::Mat(matrix, false).copyTo(hdr)
663 Возвращает r
```

<a id="sym-702743"></a>

## cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/affine.hpp, строка 667 · function

```
cv::Affine3::operator Eigen::Transform<T,3,Eigen::Affine>() const
```

Границы Ctags с фрагментами · строки 667–670

```
669 Возвращает this->operator Eigen::Transform<T, 3, Eigen::Affine, (Eigen::RowMajor)>()
```

<a id="sym-702744"></a>

## cv::AsyncArray::AsyncArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 35 · prototype

```
CV_WRAP cv::AsyncArray::AsyncArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-702745"></a>

## cv::AsyncArray::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 37 · prototype

```
AsyncArray & cv::AsyncArray::operator =(const AsyncArray & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-702746"></a>

## cv::AsyncArray::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 38 · prototype

```
CV_WRAP void cv::AsyncArray::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-702747"></a>

## cv::AsyncArray::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 50 · prototype

```
CV_WRAP void cv::AsyncArray::get(OutputArray dst) const
```

Комментарий исходника

```
Fetch the result.
@param[out] dst destination array

Waits for result until container has valid result.
Throws exception if exception was stored as a result.

Throws exception on invalid container state.

@note Result or stored exception can be fetched only once.
```

<a id="sym-702748"></a>

## cv::AsyncArray::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 60 · prototype

```
bool cv::AsyncArray::get(OutputArray dst,int64 timeoutNs) const
```

Комментарий исходника

```
Retrieving the result with timeout
@param[out] dst destination array
@param[in] timeoutNs timeout in nanoseconds, -1 for infinite wait

@returns true if result is ready, false if the timeout has expired

@note Result or stored exception can be fetched only once.
```

<a id="sym-702749"></a>

## cv::AsyncArray::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 63 · function

```
CV_WRAP bool cv::AsyncArray::get(OutputArray dst,double timeoutNs) const
```

AST · строки 63–63

```
63 Возвращает get(dst, (int64)timeoutNs)
```

<a id="sym-702750"></a>

## cv::AsyncArray::wait_for

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 65 · prototype

```
bool cv::AsyncArray::wait_for(int64 timeoutNs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-702751"></a>

## cv::AsyncArray::wait_for

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 68 · function

```
CV_WRAP bool cv::AsyncArray::wait_for(double timeoutNs) const
```

AST · строки 68–68

```
68 Возвращает wait_for((int64)timeoutNs)
```

<a id="sym-702752"></a>

## cv::AsyncArray::valid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 70 · prototype

```
CV_WRAP bool cv::AsyncArray::valid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-702753"></a>

## cv::AsyncArray::AsyncArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 73 · function

```
cv::AsyncArray::AsyncArray(AsyncArray && o)
```

AST · строки 73–73

```
73 Записывает в p значение o.p
73 Записывает в o.p значение NULL
```

<a id="sym-702754"></a>

## cv::AsyncArray::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 74 · function

```
AsyncArray & cv::AsyncArray::operator =(AsyncArray && o)
```

Границы Ctags · строки 74–74

```
74 Вызывает std::swap(p, o.p)
74 Возвращает *this
```

<a id="sym-702755"></a>

## cv::AsyncArray::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 77 · function

```
bool cv::AsyncArray::get(OutputArray dst,const std::chrono::duration<_Rep,_Period> & timeout)
```

AST · строки 77–80

```
79 Возвращает get(dst, (int64)(std::chrono::nanoseconds(timeout).count()))
```

<a id="sym-702756"></a>

## cv::AsyncArray::wait_for

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 83 · function

```
bool cv::AsyncArray::wait_for(const std::chrono::duration<_Rep,_Period> & timeout)
```

AST · строки 83–86

```
85 Возвращает wait_for((int64)(std::chrono::nanoseconds(timeout).count()))
```

<a id="sym-702757"></a>

## cv::AsyncArray::_getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/async.hpp, строка 97 · function

```
void * cv::AsyncArray::_getImpl() const
```

AST · строки 97–97

```
97 Возвращает p
```

<a id="sym-702758"></a>

## cv::error

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 298 · prototype

```
CV_EXPORTS CV_NORETURN void cv::error(int _code,const String & _err,const char * _func,const char * _file,int _line)
```

Комментарий исходника

```
! @brief Signals an error and raises the exception.

By default the function prints information about the error to stderr,
then it either stops if setBreakOnError() had been called before or raises the exception.
It is possible to alternate error processing by using redirectError().
@param _code - error code (Error::Code)
@param _err - error description
@param _func - function name. Available only when the compiler supports getting it
@param _file - source file name where the error has occurred
@param _line - line number in the source file where the error has occurred
@see CV_Error, CV_Error_, CV_Assert, CV_DbgAssert
```

<a id="sym-702759"></a>

## cv::Hamming::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 390 · prototype

```
ResultType cv::Hamming::operator ()(const unsigned char * a,const unsigned char * b,int size) const
```

Комментарий исходника

```
this will count the bits in a ^ b
```

<a id="sym-702760"></a>

## cv::cv_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 397 · function

```
_Tp cv::cv_abs(_Tp x)
```

Возвращает результат std::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает std::abs(x)
```

<a id="sym-702761"></a>

## cv::cv_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 398 · function

```
int cv::cv_abs(uchar x)
```

AST · строки 398–398

```
398 Возвращает x
```

<a id="sym-702762"></a>

## cv::cv_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 399 · function

```
int cv::cv_abs(schar x)
```

Возвращает результат std::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает std::abs(x)
```

<a id="sym-702763"></a>

## cv::cv_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 400 · function

```
int cv::cv_abs(ushort x)
```

AST · строки 400–400

```
400 Возвращает x
```

<a id="sym-702764"></a>

## cv::cv_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 401 · function

```
int cv::cv_abs(short x)
```

Возвращает результат std::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает std::abs(x)
```

<a id="sym-702765"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 404 · function

```
_AccTp cv::normL2Sqr(const _Tp * a,int n)
```

AST · строки 404–421

```
406 Объявляет — _AccTp s = 0;
407 Объявляет — int i=0;
408 Ветка препроцессора — #if CV_ENABLE_UNROLLED
409   Цикл — for( ; i <= n - 4; i += 4 )
411     Объявляет — _AccTp v0 = a[i], v1 = a[i+1], v2 = a[i+2], v3 = a[i+3];
412     Обновляет s операцией += с v0*v0 + v1*v1 + v2*v2 + v3*v3
415 Цикл — for( ; i < n; i++ )
417   Объявляет — _AccTp v = a[i];
418   Обновляет s операцией += с v*v
420 Возвращает s
```

<a id="sym-702766"></a>

## cv::normL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 424 · function

```
_AccTp cv::normL1(const _Tp * a,int n)
```

AST · строки 424–438

```
426 Объявляет — _AccTp s = 0;
427 Объявляет — int i = 0;
428 Ветка препроцессора — #if CV_ENABLE_UNROLLED
429   Цикл — for(; i <= n - 4; i += 4 )
431     Обновляет s операцией += с (_AccTp)cv_abs(a[i]) + (_AccTp)cv_abs(a[i+1]) + (_AccTp)cv_abs(a[i+2]) + (_AccTp)cv_abs(a[i+3])
435 Цикл — for( ; i < n; i++ )
436   Обновляет s операцией += с cv_abs(a[i])
437 Возвращает s
```

<a id="sym-702767"></a>

## cv::normInf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 441 · function

```
_AccTp cv::normInf(const _Tp * a,int n)
```

AST · строки 441–447

```
443 Объявляет — _AccTp s = 0;
444 Цикл — for( int i = 0; i < n; i++ )
445   Записывает в s значение std::max(s, (_AccTp)cv_abs(a[i]))
446 Возвращает s
```

<a id="sym-702768"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 450 · function

```
_AccTp cv::normL2Sqr(const _Tp * a,const _Tp * b,int n)
```

AST · строки 450–467

```
452 Объявляет — _AccTp s = 0;
453 Объявляет — int i= 0;
454 Ветка препроцессора — #if CV_ENABLE_UNROLLED
455   Цикл — for(; i <= n - 4; i += 4 )
457     Объявляет — _AccTp v0 = _AccTp(a[i] - b[i]), v1 = _AccTp(a[i+1] - b[i+1]), v2 = _AccTp(a[i+2] - b[i+2]), v3 = _AccTp(a[i+3] - b[i+3]);
458     Обновляет s операцией += с v0*v0 + v1*v1 + v2*v2 + v3*v3
461 Цикл — for( ; i < n; i++ )
463   Объявляет — _AccTp v = _AccTp(a[i] - b[i]);
464   Обновляет s операцией += с v*v
466 Возвращает s
```

<a id="sym-702769"></a>

## cv::normL2Sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 469 · function

```
float cv::normL2Sqr(const float * a,const float * b,int n)
```

AST · строки 469–478

```
471 Объявляет — float s = 0.f;
472 Цикл — for( int i = 0; i < n; i++ )
474   Объявляет — float v = a[i] - b[i];
475   Обновляет s операцией += с v*v
477 Возвращает s
```

<a id="sym-702770"></a>

## cv::normL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 481 · function

```
_AccTp cv::normL1(const _Tp * a,const _Tp * b,int n)
```

AST · строки 481–498

```
483 Объявляет — _AccTp s = 0;
484 Объявляет — int i= 0;
485 Ветка препроцессора — #if CV_ENABLE_UNROLLED
486   Цикл — for(; i <= n - 4; i += 4 )
488     Объявляет — _AccTp v0 = _AccTp(a[i] - b[i]), v1 = _AccTp(a[i+1] - b[i+1]), v2 = _AccTp(a[i+2] - b[i+2]), v3 = _AccTp(a[i+3] - b[i+3]);
489     Обновляет s операцией += с std::abs(v0) + std::abs(v1) + std::abs(v2) + std::abs(v3)
492 Цикл — for( ; i < n; i++ )
494   Объявляет — _AccTp v = _AccTp(a[i] - b[i]);
495   Обновляет s операцией += с std::abs(v)
497 Возвращает s
```

<a id="sym-702771"></a>

## cv::normL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 500 · function

```
float cv::normL1(const float * a,const float * b,int n)
```

AST · строки 500–508

```
502 Объявляет — float s = 0.f;
503 Цикл — for( int i = 0; i < n; i++ )
505   Обновляет s операцией += с std::abs(a[i] - b[i])
507 Возвращает s
```

<a id="sym-702772"></a>

## cv::normL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 510 · function

```
int cv::normL1(const uchar * a,const uchar * b,int n)
```

AST · строки 510–518

```
512 Объявляет — int s = 0;
513 Цикл — for( int i = 0; i < n; i++ )
515   Обновляет s операцией += с std::abs(a[i] - b[i])
517 Возвращает s
```

<a id="sym-702773"></a>

## cv::normInf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 521 · function

```
_AccTp cv::normInf(const _Tp * a,const _Tp * b,int n)
```

AST · строки 521–530

```
523 Объявляет — _AccTp s = 0;
524 Цикл — for( int i = 0; i < n; i++ )
526   Объявляет — _AccTp v0 = a[i] - b[i];
527   Записывает в s значение std::max(s, std::abs(v0))
529 Возвращает s
```

<a id="sym-702774"></a>

## cv::cubeRoot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 539 · prototype

```
CV_EXPORTS_W float cv::cubeRoot(float val)
```

Комментарий исходника

```
@brief Computes the cube root of an argument.

The function cubeRoot computes \f$\sqrt[3]{\texttt{val}}\f$. Negative arguments are handled correctly.
NaN and Inf are not handled. The accuracy approaches the maximum possible accuracy for
single-precision data.
@param val A function argument.
```

<a id="sym-702775"></a>

## cv::cubeRoot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 546 · function

```
double cv::cubeRoot(double val)
```

Возвращает результат std::cbrt с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает std::cbrt(val)
```

<a id="sym-702776"></a>

## cv::fastAtan2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 558 · prototype

```
CV_EXPORTS_W float cv::fastAtan2(float y,float x)
```

Комментарий исходника

```
@brief Calculates the angle of a 2D vector in degrees.

The function fastAtan2 calculates the full-range angle of an input 2D vector. The angle is measured
in degrees and varies from 0 to 360 degrees. The accuracy is about 0.3 degrees.
@param x x-coordinate of the vector.
@param y y-coordinate of the vector.
```

<a id="sym-702777"></a>

## cv::LU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 561 · prototype

```
CV_EXPORTS int cv::LU(float * A,size_t astep,int m,float * b,size_t bstep,int n)
```

Комментарий исходника

```
proxy for hal::LU
```

<a id="sym-702778"></a>

## cv::LU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 563 · prototype

```
CV_EXPORTS int cv::LU(double * A,size_t astep,int m,double * b,size_t bstep,int n)
```

Комментарий исходника

```
proxy for hal::LU
```

<a id="sym-702779"></a>

## cv::Cholesky

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 565 · prototype

```
CV_EXPORTS bool cv::Cholesky(float * A,size_t astep,int m,float * b,size_t bstep,int n)
```

Комментарий исходника

```
proxy for hal::Cholesky
```

<a id="sym-702780"></a>

## cv::Cholesky

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 567 · prototype

```
CV_EXPORTS bool cv::Cholesky(double * A,size_t astep,int m,double * b,size_t bstep,int n)
```

Комментарий исходника

```
proxy for hal::Cholesky
```

<a id="sym-702781"></a>

## cv::ipp::getIppFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 631 · prototype

```
CV_EXPORTS unsigned long long cv::ipp::getIppFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-702782"></a>

## cv::ipp::setIppStatus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 632 · prototype

```
CV_EXPORTS void cv::ipp::setIppStatus(int status,const char * const funcname=NULL,const char * const filename=NULL,int line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-702783"></a>

## cv::ipp::getIppStatus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 634 · prototype

```
CV_EXPORTS int cv::ipp::getIppStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-702784"></a>

## cv::ipp::getIppErrorLocation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 635 · prototype

```
CV_EXPORTS String cv::ipp::getIppErrorLocation()
```

Реализация для этой записи пока не установлена.

<a id="sym-702785"></a>

## cv::ipp::useIPP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 636 · prototype

```
CV_EXPORTS_W bool cv::ipp::useIPP()
```

Реализация для этой записи пока не установлена.

<a id="sym-702786"></a>

## cv::ipp::setUseIPP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 637 · prototype

```
CV_EXPORTS_W void cv::ipp::setUseIPP(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-702787"></a>

## cv::ipp::getIppVersion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 638 · prototype

```
CV_EXPORTS_W String cv::ipp::getIppVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-702788"></a>

## cv::ipp::useIPP_NotExact

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 642 · prototype

```
CV_EXPORTS_W bool cv::ipp::useIPP_NotExact()
```

Комментарий исходника

```
IPP Not-Exact mode. This function may force use of IPP then both IPP and OpenCV provide proper results
but have internal accuracy differences which have too much direct or indirect impact on accuracy tests.
```

<a id="sym-702789"></a>

## cv::ipp::setUseIPP_NotExact

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 643 · prototype

```
CV_EXPORTS_W void cv::ipp::setUseIPP_NotExact(bool flag)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 646](symbols-0703.md#sym-702791)

<a id="sym-702790"></a>

## cv::ipp::useIPP_NE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 645 · function

```
bool cv::ipp::useIPP_NE()
```

Возвращает результат useIPP_NotExact без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–645

```
645 Возвращает useIPP_NotExact()
```

<a id="sym-702791"></a>

## cv::ipp::setUseIPP_NE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/base.hpp, строка 646 · function

```
void cv::ipp::setUseIPP_NE(bool flag)
```

Передаёт управление setUseIPP_NotExact с аргументами flag. Сам вызов записан как отдельная инструкция.

AST · строки 646–646

```
646 Вызывает setUseIPP_NotExact(flag)
```

<a id="sym-702792"></a>

## cv::utils::dumpInputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 18 · prototype

```
CV_EXPORTS_W String cv::utils::dumpInputArray(InputArray argument)
```

Реализация для этой записи пока не установлена.

<a id="sym-702793"></a>

## cv::utils::dumpInputArrayOfArrays

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 20 · prototype

```
CV_EXPORTS_W String cv::utils::dumpInputArrayOfArrays(InputArrayOfArrays argument)
```

Реализация для этой записи пока не установлена.

<a id="sym-702794"></a>

## cv::utils::dumpInputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 22 · prototype

```
CV_EXPORTS_W String cv::utils::dumpInputOutputArray(InputOutputArray argument)
```

Реализация для этой записи пока не установлена.

<a id="sym-702795"></a>

## cv::utils::dumpInputOutputArrayOfArrays

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 24 · prototype

```
CV_EXPORTS_W String cv::utils::dumpInputOutputArrayOfArrays(InputOutputArrayOfArrays argument)
```

Реализация для этой записи пока не установлена.

<a id="sym-702796"></a>

## cv::utils::dumpBool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 27 · function

```
CV_WRAP String cv::utils::dumpBool(bool argument)
```

AST · строки 27–30

```
29 Возвращает (argument) ? String("Bool: True") : String("Bool: False")
```

<a id="sym-702797"></a>

## cv::utils::dumpInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 33 · function

```
CV_WRAP String cv::utils::dumpInt(int argument)
```

Возвращает результат cv::format с аргументами "Int: %d", argument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает cv::format("Int: %d", argument)
```

<a id="sym-702798"></a>

## cv::utils::dumpSizeT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 39 · function

```
CV_WRAP String cv::utils::dumpSizeT(size_t argument)
```

AST · строки 39–44

```
41 Объявляет — std::ostringstream oss("size_t: ", std::ios::ate);
42 Операция — oss << argument
43 Возвращает oss.str()
```

<a id="sym-702799"></a>

## cv::utils::dumpFloat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 47 · function

```
CV_WRAP String cv::utils::dumpFloat(float argument)
```

Возвращает результат cv::format с аргументами "Float: %.2f", argument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает cv::format("Float: %.2f", argument)
```

<a id="sym-702800"></a>

## cv::utils::dumpDouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 53 · function

```
CV_WRAP String cv::utils::dumpDouble(double argument)
```

Возвращает результат cv::format с аргументами "Double: %.2f", argument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает cv::format("Double: %.2f", argument)
```

<a id="sym-702801"></a>

## cv::utils::dumpCString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 59 · function

```
CV_WRAP String cv::utils::dumpCString(const char * argument)
```

Возвращает результат cv::format с аргументами "String: %s", argument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает cv::format("String: %s", argument)
```

<a id="sym-702802"></a>

## cv::utils::dumpString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 65 · function

```
CV_WRAP String cv::utils::dumpString(const String & argument)
```

AST · строки 65–68

```
67 Возвращает cv::format("String: %s", argument.c_str())
```

<a id="sym-702803"></a>

## cv::utils::testOverloadResolution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 71 · function

```
CV_WRAP String cv::utils::testOverloadResolution(int value,const Point & point=Point (42,24))
```

AST · строки 71–75

```
73 Возвращает format("overload (int=%d, point=(x=%d, y=%d))", value, point.x, point.y)
```

<a id="sym-702804"></a>

## cv::utils::testOverloadResolution

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 78 · function

```
CV_WRAP String cv::utils::testOverloadResolution(const Rect & rect)
```

AST · строки 78–82

```
80 Возвращает format("overload (rect=(x=%d, y=%d, w=%d, h=%d))", rect.x, rect.y, rect.width, rect.height)
```

<a id="sym-702805"></a>

## cv::utils::dumpRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 85 · function

```
CV_WRAP String cv::utils::dumpRect(const Rect & argument)
```

AST · строки 85–89

```
87 Возвращает format("rect: (x=%d, y=%d, w=%d, h=%d)", argument.x, argument.y, argument.width, argument.height)
```

<a id="sym-702806"></a>

## cv::utils::dumpTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 92 · function

```
CV_WRAP String cv::utils::dumpTermCriteria(const TermCriteria & argument)
```

AST · строки 92–96

```
94 Возвращает format("term_criteria: (type=%d, max_count=%d, epsilon=%lf", argument.type, argument.maxCount, argument.epsilon)
```

<a id="sym-702807"></a>

## cv::utils::dumpRotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 99 · function

```
CV_WRAP String cv::utils::dumpRotatedRect(const RotatedRect & argument)
```

AST · строки 99–104

```
101 Возвращает format("rotated_rect: (c_x=%f, c_y=%f, w=%f, h=%f, a=%f)", argument.center.x, argument.center.y, argument.size.width, argument.size.height, argument.angle)
```

<a id="sym-702808"></a>

## cv::utils::testRotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 107 · function

```
CV_WRAP RotatedRect cv::utils::testRotatedRect(float x,float y,float w,float h,float angle)
```

AST · строки 107–110

```
109 Возвращает RotatedRect(Point2f(x, y), Size2f(w, h), angle)
```

<a id="sym-702809"></a>

## cv::utils::testRotatedRectVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 113 · function

```
CV_WRAP std::vector<RotatedRect> cv::utils::testRotatedRectVector(float x,float y,float w,float h,float angle)
```

AST · строки 113–119

```
115 Объявляет — std::vector<RotatedRect> result;
116 Цикл — for (int i = 0; i < 10; i++)
117   Вызывает result.push_back(RotatedRect(Point2f(x + i, y + 2 * i), Size2f(w, h), angle + 10 * i))
118 Возвращает result
```

<a id="sym-702810"></a>

## cv::utils::dumpRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 122 · function

```
CV_WRAP String cv::utils::dumpRange(const Range & argument)
```

AST · строки 122–132

```
124 Если (argument == Range::all())
126   Возвращает "range: all"
128 Иначе
130   Возвращает format("range: (s=%d, e=%d)", argument.start, argument.end)
```

<a id="sym-702811"></a>

## cv::utils::testOverwriteNativeMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 135 · function

```
CV_WRAP int cv::utils::testOverwriteNativeMethod(int argument)
```

AST · строки 135–138

```
137 Возвращает argument
```

<a id="sym-702812"></a>

## cv::utils::testReservedKeywordConversion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 141 · function

```
CV_WRAP String cv::utils::testReservedKeywordConversion(int positional_argument,int lambda=2,int from=3)
```

Возвращает результат format с аргументами "arg=%d, lambda=%d, from=%d", positional_argument, lambda, from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает format("arg=%d, lambda=%d, from=%d", positional_argument, lambda, from)
```

<a id="sym-702813"></a>

## cv::utils::dumpVectorOfInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 146 · prototype

```
CV_EXPORTS_W String cv::utils::dumpVectorOfInt(const std::vector<int> & vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-702814"></a>

## cv::utils::dumpVectorOfDouble

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 148 · prototype

```
CV_EXPORTS_W String cv::utils::dumpVectorOfDouble(const std::vector<double> & vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-702815"></a>

## cv::utils::dumpVectorOfRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 150 · prototype

```
CV_EXPORTS_W String cv::utils::dumpVectorOfRect(const std::vector<Rect> & vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-702816"></a>

## cv::utils::generateVectorOfRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 153 · function

```
CV_WRAP void cv::utils::generateVectorOfRect(size_t len,CV_OUT std::vector<Rect> & vec)
```

AST · строки 153–163

```
155 Вызывает vec.resize(len)
156 Если (len > 0)
158   Объявляет — RNG rng(12345);
159   Объявляет — Mat tmp(static_cast<int>(len), 1, CV_32SC4);
160   Вызывает rng.fill(tmp, RNG::UNIFORM, 10, 20)
161   Вызывает tmp.copyTo(vec)
```

<a id="sym-702817"></a>

## cv::utils::generateVectorOfInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 166 · function

```
CV_WRAP void cv::utils::generateVectorOfInt(size_t len,CV_OUT std::vector<int> & vec)
```

AST · строки 166–176

```
168 Вызывает vec.resize(len)
169 Если (len > 0)
171   Объявляет — RNG rng(554433);
172   Объявляет — Mat tmp(static_cast<int>(len), 1, CV_32SC1);
173   Вызывает rng.fill(tmp, RNG::UNIFORM, -10, 10)
174   Вызывает tmp.copyTo(vec)
```

<a id="sym-702818"></a>

## cv::utils::generateVectorOfMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 179 · function

```
CV_WRAP void cv::utils::generateVectorOfMat(size_t len,int rows,int cols,int dtype,CV_OUT std::vector<Mat> & vec)
```

AST · строки 179–191

```
181 Вызывает vec.resize(len)
182 Если (len > 0)
184   Объявляет — RNG rng(65431);
185   Цикл — for (size_t i = 0; i < len; ++i)
187     Вызывает vec[i].create(rows, cols, dtype)
188     Вызывает rng.fill(vec[i], RNG::UNIFORM, 0, 10)
```

<a id="sym-702819"></a>

## cv::utils::testRaiseGeneralException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 194 · function

```
CV_WRAP void cv::utils::testRaiseGeneralException()
```

AST · строки 194–197

```
196 Выбрасывает исключение — throw std::runtime_error("exception text");
```

<a id="sym-702820"></a>

## cv::utils::testAsyncArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 200 · function

```
CV_WRAP AsyncArray cv::utils::testAsyncArray(InputArray argument)
```

AST · строки 200–205

```
202 Объявляет — AsyncPromise p;
203 Вызывает p.setValue(argument)
204 Возвращает p.getArrayResult()
```

<a id="sym-702821"></a>

## cv::utils::testAsyncException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 208 · function

```
CV_WRAP AsyncArray cv::utils::testAsyncException()
```

AST · строки 208–220

```
210 Объявляет — AsyncPromise p;
211 Защищённый блок — try
213   Вызывает CV_Error(Error::StsOk, "Test: Generated async error")
215   Обработчик исключения — catch (const cv::Exception& e)
217     Вызывает p.setException(e)
219 Возвращает p.getArrayResult()
```

<a id="sym-702822"></a>

## cv::utils::fs::getCacheDirectoryForDownloads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 223 · prototype

```
CV_EXPORTS_W cv::String cv::utils::fs::getCacheDirectoryForDownloads()
```

Реализация для этой записи пока не установлена.

<a id="sym-702823"></a>

## cv::setLogLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 232 · function

```
CV_WRAP int cv::setLogLevel(int level)
```

AST · строки 232–236

```
235 Возвращает cv::utils::logging::setLogLevel((cv::utils::logging::LogLevel)level)
```

<a id="sym-702824"></a>

## cv::getLogLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bindings_utils.hpp, строка 239 · function

```
CV_WRAP int cv::getLogLevel()
```

Возвращает результат cv::utils::logging::getLogLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает cv::utils::logging::getLogLevel()
```

<a id="sym-702825"></a>

## cv::BufferPoolController::~BufferPoolController

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bufferpool.hpp, строка 24 · function

```
cv::BufferPoolController::~BufferPoolController()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-702826"></a>

## cv::BufferPoolController::getReservedSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bufferpool.hpp, строка 26 · prototype

```
size_t cv::BufferPoolController::getReservedSize() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702827"></a>

## cv::BufferPoolController::getMaxReservedSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bufferpool.hpp, строка 27 · prototype

```
size_t cv::BufferPoolController::getMaxReservedSize() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702828"></a>

## cv::BufferPoolController::setMaxReservedSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bufferpool.hpp, строка 28 · prototype

```
void cv::BufferPoolController::setMaxReservedSize(size_t size)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702829"></a>

## cv::BufferPoolController::freeAllReservedBuffers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/bufferpool.hpp, строка 29 · prototype

```
void cv::BufferPoolController::freeAllReservedBuffers()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-702830"></a>

## cv::depthToString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 13 · prototype

```
CV_EXPORTS const char * cv::depthToString(int depth)
```

Комментарий исходника

```
Returns string of cv::Mat depth value: CV_8U -> "CV_8U" or "<invalid depth>"
```

<a id="sym-702831"></a>

## cv::typeToString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 16 · prototype

```
CV_EXPORTS const String cv::typeToString(int type)
```

Комментарий исходника

```
Returns string of cv::Mat depth value: CV_8UC3 -> "CV_8UC3" or "<invalid type>"
```

<a id="sym-702832"></a>

## cv::detail::depthToString_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 23 · prototype

```
CV_EXPORTS const char * cv::detail::depthToString_(int depth)
```

Комментарий исходника

```
Returns string of cv::Mat depth value: CV_8U -> "CV_8U" or NULL
```

<a id="sym-702833"></a>

## cv::detail::typeToString_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 26 · prototype

```
CV_EXPORTS const cv::String cv::detail::typeToString_(int type)
```

Комментарий исходника

```
Returns string of cv::Mat depth value: CV_8UC3 -> "CV_8UC3" or cv::String()
```

<a id="sym-702834"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 68 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const int v1,const int v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702835"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 69 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const size_t v1,const size_t v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702836"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 70 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const float v1,const float v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702837"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 71 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const double v1,const double v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702838"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 72 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const Size_<int> v1,const Size_<int> v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702839"></a>

## cv::detail::check_failed_MatDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 73 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_MatDepth(const int v1,const int v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702840"></a>

## cv::detail::check_failed_MatType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 74 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_MatType(const int v1,const int v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702841"></a>

## cv::detail::check_failed_MatChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 75 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_MatChannels(const int v1,const int v2,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702842"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 77 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const int v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702843"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 78 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const size_t v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702844"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 79 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const float v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702845"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 80 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const double v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702846"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 81 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const Size_<int> v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702847"></a>

## cv::detail::check_failed_auto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 82 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_auto(const std::string & v1,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702848"></a>

## cv::detail::check_failed_MatDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 83 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_MatDepth(const int v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702849"></a>

## cv::detail::check_failed_MatType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 84 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_MatType(const int v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702850"></a>

## cv::detail::check_failed_MatChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/check.hpp, строка 85 · prototype

```
CV_EXPORTS void CV_NORETURN cv::detail::check_failed_MatChannels(const int v,const CheckContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-702851"></a>

## cvAlloc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 80 · prototype

```
void * cvAlloc(size_t size)
```

Комментарий исходника

```
`malloc` wrapper.
If there is no enough memory, the function
(as well as other OpenCV functions that call cvAlloc)
raises an error.
```

<a id="sym-702852"></a>

## cvFree_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 88 · prototype

```
void cvFree_(void * ptr)
```

Комментарий исходника

```
`free` wrapper.
Here and further all the memory releasing functions
(that all call cvFree) take double pointer in order to
to clear pointer to the data after releasing it.
Passing pointer to NULL pointer is Ok: nothing happens in this case
```

<a id="sym-702853"></a>

## cvCreateImageHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 97 · prototype

```
IplImage * cvCreateImageHeader(CvSize size,int depth,int channels)
```

Комментарий исходника

```
@brief Creates an image header but does not allocate the image data.

@param size Image width and height
@param depth Image depth (see cvCreateImage )
@param channels Number of channels (see cvCreateImage )
```

<a id="sym-702854"></a>

## cvCreateImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 125 · prototype

```
IplImage * cvCreateImage(CvSize size,int depth,int channels)
```

Комментарий исходника

```
@brief Creates an image header and allocates the image data.

This function call is equivalent to the following code:
@code
header = cvCreateImageHeader(size, depth, channels);
cvCreateData(header);
@endcode
@param size Image width and height
@param depth Bit depth of image elements. See IplImage for valid depths.
@param channels Number of channels per pixel. See IplImage for details. This function only creates
images with interleaved channels.
```

<a id="sym-702855"></a>

## cvReleaseImageHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 140 · prototype

```
void cvReleaseImageHeader(IplImage ** image)
```

Комментарий исходника

```
@brief Deallocates an image header.

This call is an analogue of :
@code
if(image )
{
iplDeallocate(*image, IPL_IMAGE_HEADER | IPL_IMAGE_ROI);
image = 0;
}
@endcode
but it does not use IPL functions by default (see the CV_TURN_ON_IPL_COMPATIBILITY macro).
@param image Double pointer to the image header
```

<a id="sym-702856"></a>

## cvReleaseImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 154 · prototype

```
void cvReleaseImage(IplImage ** image)
```

Комментарий исходника

```
@brief Deallocates the image header and the image data.

This call is a shortened form of :
@code
if(*image )
{
cvReleaseData(*image);
cvReleaseImageHeader(image);
}
@endcode
@param image Double pointer to the image header
```

<a id="sym-702857"></a>

## cvCloneImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 157 · prototype

```
IplImage * cvCloneImage(const IplImage * image)
```

Комментарий исходника

```
Creates a copy of IPL image (widthStep may differ)
```

<a id="sym-702858"></a>

## cvSetImageCOI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 169 · prototype

```
void cvSetImageCOI(IplImage * image,int coi)
```

Комментарий исходника

```
@brief Sets the channel of interest in an IplImage.

If the ROI is set to NULL and the coi is *not* 0, the ROI is allocated. Most OpenCV functions do
not* support the COI setting, so to process an individual image/matrix channel one may copy (via
cvCopy or cvSplit) the channel to a separate image/matrix, process it and then copy the result
back (via cvCopy or cvMerge) if needed.
@param image A pointer to the image header
@param coi The channel of interest. 0 - all channels are selected, 1 - first channel is selected,
etc. Note that the channel indices become 1-based.
```

<a id="sym-702859"></a>

## cvGetImageCOI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 177 · prototype

```
int cvGetImageCOI(const IplImage * image)
```

Комментарий исходника

```
@brief Returns the index of the channel of interest.

Returns the channel of interest of in an IplImage. Returned values correspond to the coi in
cvSetImageCOI.
@param image A pointer to the image header
```

<a id="sym-702860"></a>

## cvSetImageROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 190 · prototype

```
void cvSetImageROI(IplImage * image,CvRect rect)
```

Комментарий исходника

```
@brief Sets an image Region Of Interest (ROI) for a given rectangle.

If the original image ROI was NULL and the rect is not the whole image, the ROI structure is
allocated.

Most OpenCV functions support the use of ROI and treat the image rectangle as a separate image. For
example, all of the pixel coordinates are counted from the top-left (or bottom-left) corner of the
ROI, not the original image.
@param image A pointer to the image header
@param rect The ROI rectangle
```

<a id="sym-702861"></a>

## cvResetImageROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 201 · prototype

```
void cvResetImageROI(IplImage * image)
```

Комментарий исходника

```
@brief Resets the image ROI to include the entire image and releases the ROI structure.

This produces a similar result to the following, but in addition it releases the ROI structure. :
@code
cvSetImageROI(image, cvRect(0, 0, image->width, image->height ));
cvSetImageCOI(image, 0);
@endcode
@param image A pointer to the image header
```

<a id="sym-702862"></a>

## cvGetImageROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 208 · prototype

```
CvRect cvGetImageROI(const IplImage * image)
```

Комментарий исходника

```
@brief Returns the image ROI.

If there is no ROI set, cvRect(0,0,image-\>width,image-\>height) is returned.
@param image A pointer to the image header
```

<a id="sym-702863"></a>

## cvCreateMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 218 · prototype

```
CvMat * cvCreateMatHeader(int rows,int cols,int type)
```

Комментарий исходника

```
@brief Creates a matrix header but does not allocate the matrix data.

The function allocates a new matrix header and returns a pointer to it. The matrix data can then be
allocated using cvCreateData or set explicitly to user-allocated data via cvSetData.
@param rows Number of rows in the matrix
@param cols Number of columns in the matrix
@param type Type of the matrix elements, see cvCreateMat
```

<a id="sym-702864"></a>

## cvInitMatHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 254 · prototype

```
CvMat * cvInitMatHeader(CvMat * mat,int rows,int cols,int type,void * data CV_DEFAULT (NULL),int step CV_DEFAULT (CV_AUTOSTEP))
```

Комментарий исходника

```
@brief Initializes a pre-allocated matrix header.

This function is often used to process raw data with OpenCV matrix functions. For example, the
following code computes the matrix product of two matrices, stored as ordinary arrays:
@code
double a[] = { 1, 2, 3, 4,
5, 6, 7, 8,
9, 10, 11, 12 };

double b[] = { 1, 5, 9,
2, 6, 10,
3, 7, 11,
4, 8, 12 };

double c[9];
CvMat Ma, Mb, Mc ;

cvInitMatHeader(&Ma, 3, 4, CV_64FC1, a);
cvInitMatHeader(&Mb, 4, 3, CV_64FC1, b);
cvInitMatHeader(&Mc, 3, 3, CV_64FC1, c);

cvMatMulAdd(&Ma, &Mb, 0, &Mc);
// the c array now contains the product of a (3x4) and b (4x3)
@endcode
@param mat A pointer to the matrix header to be initialized
@param rows Number of rows in the matrix
@param cols Number of columns in the matrix
@param type Type of the matrix elements, see cvCreateMat .
@param data Optional: data pointer assigned to the matrix header
@param step Optional: full row width in bytes of the assigned data. By default, the minimal
possible step is used which assumes there are no gaps between subsequent rows of the matrix.
```

<a id="sym-702865"></a>

## cvCreateMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 272 · prototype

```
CvMat * cvCreateMat(int rows,int cols,int type)
```

Комментарий исходника

```
@brief Creates a matrix header and allocates the matrix data.

The function call is equivalent to the following code:
@code
CvMat* mat = cvCreateMatHeader(rows, cols, type);
cvCreateData(mat);
@endcode
@param rows Number of rows in the matrix
@param cols Number of columns in the matrix
@param type The type of the matrix elements in the form
CV_\<bit depth\>\<S|U|F\>C\<number of channels\> , where S=signed, U=unsigned, F=float. For
example, CV _ 8UC1 means the elements are 8-bit unsigned and the there is 1 channel, and CV _
32SC2 means the elements are 32-bit signed and there are 2 channels.
```

<a id="sym-702866"></a>

## cvReleaseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 285 · prototype

```
void cvReleaseMat(CvMat ** mat)
```

Комментарий исходника

```
@brief Deallocates a matrix.

The function decrements the matrix data reference counter and deallocates matrix header. If the data
reference counter is 0, it also deallocates the data. :
@code
if(*mat )
cvDecRefData(*mat);
cvFree((void**)mat);
@endcode
@param mat Double pointer to the matrix
```

<a id="sym-702867"></a>

## cvDecRefData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 298 · function

```
CV_INLINE void cvDecRefData(CvArr * arr)
```

AST · строки 298–316

```
300 Если ( CV_IS_MAT( arr ))
302   Объявляет — CvMat* mat = (CvMat*)arr;
303   Записывает в mat->data.ptr значение NULL
304   Если ( mat->refcount != NULL && --*mat->refcount == 0 )
305     Вызывает cvFree( &mat->refcount )
306   Записывает в mat->refcount значение NULL
308 Иначе
308   Если ( CV_IS_MATND( arr ))
310     Объявляет — CvMatND* mat = (CvMatND*)arr;
311     Записывает в mat->data.ptr значение NULL
312     Если ( mat->refcount != NULL && --*mat->refcount == 0 )
313       Вызывает cvFree( &mat->refcount )
314     Записывает в mat->refcount значение NULL
```

<a id="sym-702868"></a>

## cvIncRefData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 324 · function

```
CV_INLINE int cvIncRefData(CvArr * arr)
```

AST · строки 324–340

```
326 Объявляет — int refcount = 0;
327 Если ( CV_IS_MAT( arr ))
329   Объявляет — CvMat* mat = (CvMat*)arr;
330   Если ( mat->refcount != NULL )
331     Записывает в refcount значение ++*mat->refcount
333 Иначе
333   Если ( CV_IS_MATND( arr ))
335     Объявляет — CvMatND* mat = (CvMatND*)arr;
336     Если ( mat->refcount != NULL )
337       Записывает в refcount значение ++*mat->refcount
339 Возвращает refcount
```

<a id="sym-702869"></a>

## cvCloneMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 344 · prototype

```
CvMat * cvCloneMat(const CvMat * mat)
```

Комментарий исходника

```
Creates an exact copy of the input matrix (except, may be, step value)
```

<a id="sym-702870"></a>

## cvGetSubRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 357 · prototype

```
CvMat * cvGetSubRect(const CvArr * arr,CvMat * submat,CvRect rect)
```

Комментарий исходника

```
@brief Returns matrix header corresponding to the rectangular sub-array of input image or matrix.

The function returns header, corresponding to a specified rectangle of the input array. In other

words, it allows the user to treat a rectangular part of input array as a stand-alone array. ROI is
taken into account by the function so the sub-array of ROI is actually extracted.
@param arr Input array
@param submat Pointer to the resultant sub-array header
@param rect Zero-based coordinates of the rectangle of interest
```

<a id="sym-702871"></a>

## cvGetRow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 380 · function

```
CV_INLINE CvMat * cvGetRow(const CvArr * arr,CvMat * submat,int row)
```

Возвращает результат cvGetRows с аргументами  arr, submat, row, row + 1, 1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает cvGetRows( arr, submat, row, row + 1, 1 )
```

<a id="sym-702872"></a>

## cvGetCols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 398 · prototype

```
CvMat * cvGetCols(const CvArr * arr,CvMat * submat,int start_col,int end_col)
```

Комментарий исходника

```
@brief Returns one of more array columns.

The function returns the header, corresponding to a specified column span of the input array. That

is, no data is copied. Therefore, any modifications of the submatrix will affect the original array.
If you need to copy the columns, use cvCloneMat. cvGetCol(arr, submat, col) is a shortcut for
cvGetCols(arr, submat, col, col+1).
@param arr Input array
@param submat Pointer to the resulting sub-array header
@param start_col Zero-based index of the starting column (inclusive) of the span
@param end_col Zero-based index of the ending column (exclusive) of the span
```

<a id="sym-702873"></a>

## cvGetCol

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 406 · function

```
CV_INLINE CvMat * cvGetCol(const CvArr * arr,CvMat * submat,int col)
```

Возвращает результат cvGetCols с аргументами  arr, submat, col, col + 1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает cvGetCols( arr, submat, col, col + 1 )
```

<a id="sym-702874"></a>

## cvRawDataToScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 427 · prototype

```
void cvRawDataToScalar(const void * data,int type,CvScalar * scalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-702875"></a>

## cvCreateMatNDHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 437 · prototype

```
CvMatND * cvCreateMatNDHeader(int dims,const int * sizes,int type)
```

Комментарий исходника

```
@brief Creates a new matrix header but does not allocate the matrix data.

The function allocates a header for a multi-dimensional dense array. The array data can further be
allocated using cvCreateData or set explicitly to user-allocated data via cvSetData.
@param dims Number of array dimensions
@param sizes Array of dimension sizes
@param type Type of array elements, see cvCreateMat
```

<a id="sym-702876"></a>

## cvCreateMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 451 · prototype

```
CvMatND * cvCreateMatND(int dims,const int * sizes,int type)
```

Комментарий исходника

```
@brief Creates the header and allocates the data for a multi-dimensional dense array.

This function call is equivalent to the following code:
@code
CvMatND* mat = cvCreateMatNDHeader(dims, sizes, type);
cvCreateData(mat);
@endcode
@param dims Number of array dimensions. This must not exceed CV_MAX_DIM (32 by default, but can be
changed at build time).
@param sizes Array of dimension sizes.
@param type Type of array elements, see cvCreateMat .
```

<a id="sym-702877"></a>

## cvInitMatNDHeader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 461 · prototype

```
CvMatND * cvInitMatNDHeader(CvMatND * mat,int dims,const int * sizes,int type,void * data CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Initializes a pre-allocated multi-dimensional array header.

@param mat A pointer to the array header to be initialized
@param dims The number of array dimensions
@param sizes An array of dimension sizes
@param type Type of array elements, see cvCreateMat
@param data Optional data pointer assigned to the matrix header
```

<a id="sym-702878"></a>

## cvReleaseMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 475 · function

```
CV_INLINE void cvReleaseMatND(CvMatND ** mat)
```

AST · строки 475–478

```
477 Вызывает cvReleaseMat( (CvMat**)mat )
```

<a id="sym-702879"></a>

## cvCloneMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 481 · prototype

```
CvMatND * cvCloneMatND(const CvMatND * mat)
```

Комментарий исходника

```
Creates a copy of CvMatND (except, may be, steps)
```

<a id="sym-702880"></a>

## cvCreateSparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 492 · prototype

```
CvSparseMat * cvCreateSparseMat(int dims,const int * sizes,int type)
```

Комментарий исходника

```
@brief Creates sparse array.

The function allocates a multi-dimensional sparse array. Initially the array contain no elements,
that is PtrND and other related functions will return 0 for every index.
@param dims Number of array dimensions. In contrast to the dense matrix, the number of dimensions is
practically unlimited (up to \f$2^{16}\f$ ).
@param sizes Array of dimension sizes
@param type Type of array elements. The same as for CvMat
```

<a id="sym-702881"></a>

## cvReleaseSparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 499 · prototype

```
void cvReleaseSparseMat(CvSparseMat ** mat)
```

Комментарий исходника

```
@brief Deallocates sparse array.

The function releases the sparse array and clears the array pointer upon exit.
@param mat Double pointer to the array
```

<a id="sym-702882"></a>

## cvCloneSparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 502 · prototype

```
CvSparseMat * cvCloneSparseMat(const CvSparseMat * mat)
```

Комментарий исходника

```
Creates a copy of CvSparseMat (except, may be, zero items)
```

<a id="sym-702883"></a>

## cvInitSparseMatIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 511 · prototype

```
CvSparseNode * cvInitSparseMatIterator(const CvSparseMat * mat,CvSparseMatIterator * mat_iterator)
```

Комментарий исходника

```
@brief Initializes sparse array elements iterator.

The function initializes iterator of sparse array elements and returns pointer to the first element,
or NULL if the array is empty.
@param mat Input array
@param mat_iterator Initialized iterator
```

<a id="sym-702884"></a>

## cvGetNextSparseNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 542 · function

```
CV_INLINE CvSparseNode * cvGetNextSparseNode(CvSparseMatIterator * mat_iterator)
```

Границы Ctags · строки 542–560

```
544 Если ( mat_iterator->node->next )
545   Возвращает mat_iterator->node = mat_iterator->node->next
546 Иначе
548   Объявляет — int idx;
549   Цикл — for( idx = ++mat_iterator->curidx; idx < mat_iterator->mat->hashsize; idx++ )
551     Объявляет — CvSparseNode* node = (CvSparseNode*)mat_iterator->mat->hashtable[idx];
552     Если ( node )
554       Записывает в mat_iterator->curidx значение idx
555       Возвращает mat_iterator->node = node
558   Возвращает NULL
```

<a id="sym-702885"></a>

## cvNextNArraySlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 591 · prototype

```
int cvNextNArraySlice(CvNArrayIterator * array_iterator)
```

Комментарий исходника

```
returns zero value if iteration is finished, non-zero (slice length) otherwise
```

<a id="sym-702886"></a>

## cvGetElemType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 604 · prototype

```
int cvGetElemType(const CvArr * arr)
```

Комментарий исходника

```
@brief Returns type of array elements.

The function returns type of the array elements. In the case of IplImage the type is converted to
CvMat-like representation. For example, if the image has been created as:
@code
IplImage* img = cvCreateImage(cvSize(640, 480), IPL_DEPTH_8U, 3);
@endcode
The code cvGetElemType(img) will return CV_8UC3.
@param arr Input array
```

<a id="sym-702887"></a>

## cvGetDims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 622 · prototype

```
int cvGetDims(const CvArr * arr,int * sizes CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Return number of array dimensions

The function returns the array dimensionality and the array of dimension sizes. In the case of
IplImage or CvMat it always returns 2 regardless of number of image/matrix rows. For example, the
following code calculates total number of array elements:
@code
int sizes[CV_MAX_DIM];
int i, total = 1;
int dims = cvGetDims(arr, size);
for(i = 0; i < dims; i++ )
total *= sizes[i];
@endcode
@param arr Input array
@param sizes Optional output vector of the array dimension sizes. For 2d arrays the number of rows
(height) goes first, number of columns (width) next.
```

<a id="sym-702888"></a>

## cvGetDimSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 631 · prototype

```
int cvGetDimSize(const CvArr * arr,int index)
```

Комментарий исходника

```
@brief Returns array size along the specified dimension.

@param arr Input array
@param index Zero-based dimension index (for matrices 0 means number of rows, 1 means number of
columns; for images 0 means height, 1 means width)
```

<a id="sym-702889"></a>

## cvPtr1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 649 · prototype

```
uchar * cvPtr1D(const CvArr * arr,int idx0,int * type CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Return pointer to a particular array element.

The functions return a pointer to a specific array element. Number of array dimension should match
to the number of indices passed to the function except for cvPtr1D function that can be used for
sequential access to 1D, 2D or nD dense arrays.

The functions can be used for sparse arrays as well - if the requested node does not exist they
create it and set it to zero.

All these as well as other functions accessing array elements ( cvGetND , cvGetRealND , cvSet
, cvSetND , cvSetRealND ) raise an error in case if the element index is out of range.
@param arr Input array
@param idx0 The first zero-based component of the element index
@param type Optional output parameter: type of matrix elements
```

<a id="sym-702890"></a>

## cvPtr2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 651 · prototype

```
uchar * cvPtr2D(const CvArr * arr,int idx0,int idx1,int * type CV_DEFAULT (NULL))
```

Комментарий исходника

```
@overload
```

<a id="sym-702891"></a>

## cvPtr3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 653 · prototype

```
uchar * cvPtr3D(const CvArr * arr,int idx0,int idx1,int idx2,int * type CV_DEFAULT (NULL))
```

Комментарий исходника

```
@overload
```

<a id="sym-702892"></a>

## cvGet1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 676 · prototype

```
CvScalar cvGet1D(const CvArr * arr,int idx0)
```

Комментарий исходника

```
@brief Return a specific array element.

The functions return a specific array element. In the case of a sparse array the functions return 0
if the requested node does not exist (no new node is created by the functions).
@param arr Input array
@param idx0 The first zero-based component of the element index
```

<a id="sym-702893"></a>

## cvGet2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 678 · prototype

```
CvScalar cvGet2D(const CvArr * arr,int idx0,int idx1)
```

Комментарий исходника

```
@overload
```

<a id="sym-702894"></a>

## cvGet3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 680 · prototype

```
CvScalar cvGet3D(const CvArr * arr,int idx0,int idx1,int idx2)
```

Комментарий исходника

```
@overload
```

<a id="sym-702895"></a>

## cvGetND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 685 · prototype

```
CvScalar cvGetND(const CvArr * arr,const int * idx)
```

Комментарий исходника

```
@overload
@param arr Input array
@param idx Array of the element indices
```

<a id="sym-702896"></a>

## cvGetReal1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 698 · prototype

```
double cvGetReal1D(const CvArr * arr,int idx0)
```

Комментарий исходника

```
@brief Return a specific element of single-channel 1D, 2D, 3D or nD array.

Returns a specific element of a single-channel array. If the array has multiple channels, a runtime
error is raised. Note that Get?D functions can be used safely for both single-channel and
multiple-channel arrays though they are a bit slower.

In the case of a sparse array the functions return 0 if the requested node does not exist (no new
node is created by the functions).
@param arr Input array. Must have a single channel.
@param idx0 The first zero-based component of the element index
```

<a id="sym-702897"></a>

## cvGetReal2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 700 · prototype

```
double cvGetReal2D(const CvArr * arr,int idx0,int idx1)
```

Комментарий исходника

```
@overload
```

<a id="sym-702898"></a>

## cvGetReal3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 702 · prototype

```
double cvGetReal3D(const CvArr * arr,int idx0,int idx1,int idx2)
```

Комментарий исходника

```
@overload
```

<a id="sym-702899"></a>

## cvGetRealND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 707 · prototype

```
double cvGetRealND(const CvArr * arr,const int * idx)
```

Комментарий исходника

```
@overload
@param arr Input array. Must have a single channel.
@param idx Array of the element indices
```

<a id="sym-702900"></a>

## cvSet1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 717 · prototype

```
void cvSet1D(CvArr * arr,int idx0,CvScalar value)
```

Комментарий исходника

```
@brief Change the particular array element.

The functions assign the new value to a particular array element. In the case of a sparse array the
functions create the node if it does not exist yet.
@param arr Input array
@param idx0 The first zero-based component of the element index
@param value The assigned value
```

<a id="sym-702901"></a>

## cvSet2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 719 · prototype

```
void cvSet2D(CvArr * arr,int idx0,int idx1,CvScalar value)
```

Комментарий исходника

```
@overload
```

<a id="sym-702902"></a>

## cvSet3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 721 · prototype

```
void cvSet3D(CvArr * arr,int idx0,int idx1,int idx2,CvScalar value)
```

Комментарий исходника

```
@overload
```

<a id="sym-702903"></a>

## cvSetND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 727 · prototype

```
void cvSetND(CvArr * arr,const int * idx,CvScalar value)
```

Комментарий исходника

```
@overload
@param arr Input array
@param idx Array of the element indices
@param value The assigned value
```

<a id="sym-702904"></a>

## cvSetReal1D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 740 · prototype

```
void cvSetReal1D(CvArr * arr,int idx0,double value)
```

Комментарий исходника

```
@brief Change a specific array element.

The functions assign a new value to a specific element of a single-channel array. If the array has
multiple channels, a runtime error is raised. Note that the Set\*D function can be used safely for
both single-channel and multiple-channel arrays, though they are a bit slower.

In the case of a sparse array the functions create the node if it does not yet exist.
@param arr Input array
@param idx0 The first zero-based component of the element index
@param value The assigned value
```

<a id="sym-702905"></a>

## cvSetReal2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 742 · prototype

```
void cvSetReal2D(CvArr * arr,int idx0,int idx1,double value)
```

Комментарий исходника

```
@overload
```

<a id="sym-702906"></a>

## cvSetReal3D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 744 · prototype

```
void cvSetReal3D(CvArr * arr,int idx0,int idx1,int idx2,double value)
```

Комментарий исходника

```
@overload
```

<a id="sym-702907"></a>

## cvSetRealND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 751 · prototype

```
void cvSetRealND(CvArr * arr,const int * idx,double value)
```

Комментарий исходника

```
@overload
@param arr Input array
@param idx Array of the element indices
@param value The assigned value
```

<a id="sym-702908"></a>

## cvClearND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 755 · prototype

```
void cvClearND(CvArr * arr,const int * idx)
```

Комментарий исходника

```
clears element of ND dense array,
in case of sparse arrays it deletes the specified node
```

<a id="sym-702909"></a>

## cvGetImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 793 · prototype

```
IplImage * cvGetImage(const CvArr * arr,IplImage * image_header)
```

Комментарий исходника

```
@brief Returns image header for arbitrary array.

The function returns the image header for the input array that can be a matrix (CvMat) or image
(IplImage). In the case of an image the function simply returns the input pointer. In the case of
CvMat it initializes an image_header structure with the parameters of the input matrix. Note that
if we transform IplImage to CvMat using cvGetMat and then transform CvMat back to IplImage using
this function, we will get different headers if the ROI is set in the original image.
@param arr Input array
@param image_header Pointer to IplImage structure used as a temporary buffer
```

<a id="sym-702910"></a>

## cvReshapeMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 832 · prototype

```
CvArr * cvReshapeMatND(const CvArr * arr,int sizeof_header,CvArr * header,int new_cn,int new_dims,int * new_sizes)
```

Комментарий исходника

```
@brief Changes the shape of a multi-dimensional array without copying the data.

The function is an advanced version of cvReshape that can work with multi-dimensional arrays as
well (though it can work with ordinary images and matrices) and change the number of dimensions.

Below are the two samples from the cvReshape description rewritten using cvReshapeMatND:
@code
IplImage* color_img = cvCreateImage(cvSize(320,240), IPL_DEPTH_8U, 3);
IplImage gray_img_hdr, *gray_img;
gray_img = (IplImage*)cvReshapeMatND(color_img, sizeof(gray_img_hdr), &gray_img_hdr, 1, 0, 0);
...
int size[] = { 2, 2, 2 };
CvMatND* mat = cvCreateMatND(3, size, CV_32F);
CvMat row_header, *row;
row = (CvMat*)cvReshapeMatND(mat, sizeof(row_header), &row_header, 0, 1, 0);
@endcode
In C, the header file for this function includes a convenient macro cvReshapeND that does away with
the sizeof_header parameter. So, the lines containing the call to cvReshapeMatND in the examples
may be replaced as follow:
@code
gray_img = (IplImage*)cvReshapeND(color_img, &gray_img_hdr, 1, 0, 0);
...
row = (CvMat*)cvReshapeND(mat, &row_header, 0, 1, 0);
@endcode
@param arr Input array
@param sizeof_header Size of output header to distinguish between IplImage, CvMat and CvMatND
output headers
@param header Output header to be filled
@param new_cn New number of channels. new_cn = 0 means that the number of channels remains
unchanged.
@param new_dims New number of dimensions. new_dims = 0 means that the number of dimensions
remains the same.
@param new_sizes Array of new dimension sizes. Only new_dims-1 values are used, because the
total number of elements must remain the same. Thus, if new_dims = 1, new_sizes array is not
used.
```

<a id="sym-702911"></a>

## cvRepeat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 872 · prototype

```
void cvRepeat(const CvArr * src,CvArr * dst)
```

Комментарий исходника

```
Repeats source 2d array several times in both horizontal and
vertical direction to fill destination array
```

<a id="sym-702912"></a>

## cvCreateData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 882 · prototype

```
void cvCreateData(CvArr * arr)
```

Комментарий исходника

```
@brief Allocates array data

The function allocates image, matrix or multi-dimensional dense array data. Note that in the case of
matrix types OpenCV allocation functions are used. In the case of IplImage they are used unless
CV_TURN_ON_IPL_COMPATIBILITY() has been called before. In the latter case IPL functions are used
to allocate the data.
@param arr Array header
```

<a id="sym-702913"></a>

## cvReleaseData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 891 · prototype

```
void cvReleaseData(CvArr * arr)
```

Комментарий исходника

```
@brief Releases array data.

The function releases the array data. In the case of CvMat or CvMatND it simply calls
cvDecRefData(), that is the function can not deallocate external data. See also the note to
cvCreateData .
@param arr Array header
```

<a id="sym-702914"></a>

## cvSetData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 902 · prototype

```
void cvSetData(CvArr * arr,void * data,int step)
```

Комментарий исходника

```
@brief Assigns user data to the array header.

The function assigns user data to the array header. Header should be initialized before using
cvCreateMatHeader, cvCreateImageHeader, cvCreateMatNDHeader, cvInitMatHeader,
cvInitImageHeader or cvInitMatNDHeader.
@param arr Array header
@param data User data
@param step Full row length in bytes
```

<a id="sym-702915"></a>

## cvGetRawData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 930 · prototype

```
void cvGetRawData(const CvArr * arr,uchar ** data,int * step CV_DEFAULT (NULL),CvSize * roi_size CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Retrieves low-level information about the array.

The function fills output variables with low-level information about the array data. All output

parameters are optional, so some of the pointers may be set to NULL. If the array is IplImage with
ROI set, the parameters of ROI are returned.

The following example shows how to get access to array elements. It computes absolute values of the
array elements :
@code
float* data;
int step;
CvSize size;

cvGetRawData(array, (uchar**)&data, &step, &size);
step /= sizeof(data[0]);

for(int y = 0; y < size.height; y++, data += step )
for(int x = 0; x < size.width; x++ )
data[x] = (float)fabs(data[x]);
@endcode
@param arr Array header
@param data Output pointer to the whole image origin or ROI origin if ROI is set
@param step Output full row length in bytes
@param roi_size Output ROI size
```

<a id="sym-702916"></a>

## cvGetSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 940 · prototype

```
CvSize cvGetSize(const CvArr * arr)
```

Комментарий исходника

```
@brief Returns size of matrix or image ROI.

The function returns number of rows (CvSize::height) and number of columns (CvSize::width) of the
input matrix or image. In the case of image the size of ROI is returned.
@param arr array header
```

<a id="sym-702917"></a>

## cvCopy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 956 · prototype

```
void cvCopy(const CvArr * src,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Copies one array to another.

The function copies selected elements from an input array to an output array:

\f[\texttt{dst} (I)= \texttt{src} (I)  \quad \text{if} \quad \texttt{mask} (I)  \ne 0.\f]

If any of the passed arrays is of IplImage type, then its ROI and COI fields are used. Both arrays
must have the same type, the same number of dimensions, and the same size. The function can also
copy sparse arrays (mask is not supported in this case).
@param src The source array
@param dst The destination array
@param mask Operation mask, 8-bit single channel array; specifies elements of the destination array
to be changed
```

<a id="sym-702918"></a>

## cvSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 969 · prototype

```
void cvSet(CvArr * arr,CvScalar value,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Sets every element of an array to a given value.

The function copies the scalar value to every selected element of the destination array:
\f[\texttt{arr} (I)= \texttt{value} \quad \text{if} \quad \texttt{mask} (I)  \ne 0\f]
If array arr is of IplImage type, then is ROI used, but COI must not be set.
@param arr The destination array
@param value Fill value
@param mask Operation mask, 8-bit single channel array; specifies elements of the destination
array to be changed
```

<a id="sym-702919"></a>

## cvSetZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 979 · prototype

```
void cvSetZero(CvArr * arr)
```

Комментарий исходника

```
@brief Clears the array.

The function clears the array. In the case of dense arrays (CvMat, CvMatND or IplImage),
cvZero(array) is equivalent to cvSet(array,cvScalarAll(0),0). In the case of sparse arrays all the
elements are removed.
@param arr Array to be cleared
```

<a id="sym-702920"></a>

## cvSplit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 985 · prototype

```
void cvSplit(const CvArr * src,CvArr * dst0,CvArr * dst1,CvArr * dst2,CvArr * dst3)
```

Комментарий исходника

```
Splits a multi-channel array into the set of single-channel arrays or
extracts particular [color] plane
```

<a id="sym-702921"></a>

## cvMerge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 990 · prototype

```
void cvMerge(const CvArr * src0,const CvArr * src1,const CvArr * src2,const CvArr * src3,CvArr * dst)
```

Комментарий исходника

```
Merges a set of single-channel arrays into the single multi-channel array
or inserts one particular [color] plane to the array
```

<a id="sym-702922"></a>

## cvMixChannels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 996 · prototype

```
void cvMixChannels(const CvArr ** src,int src_count,CvArr ** dst,int dst_count,const int * from_to,int pair_count)
```

Комментарий исходника

```
Copies several channels from input arrays to
certain channels of output arrays
```

<a id="sym-702923"></a>

## cvCheckTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1041 · prototype

```
CvTermCriteria cvCheckTermCriteria(CvTermCriteria criteria,double default_eps,int default_max_iters)
```

Комментарий исходника

```
checks termination criteria validity and
sets eps to default_eps (if it is not set),
max_iter to default_max_iters (if it is not set)
```

<a id="sym-702924"></a>

## cvAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1050 · prototype

```
void cvAdd(const CvArr * src1,const CvArr * src2,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(mask) = src1(mask) + src2(mask)
```

<a id="sym-702925"></a>

## cvAddS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1054 · prototype

```
void cvAddS(const CvArr * src,CvScalar value,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(mask) = src(mask) + value
```

<a id="sym-702926"></a>

## cvSub

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1058 · prototype

```
void cvSub(const CvArr * src1,const CvArr * src2,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(mask) = src1(mask) - src2(mask)
```

<a id="sym-702927"></a>

## cvSubS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1062 · function

```
CV_INLINE void cvSubS(const CvArr * src,CvScalar value,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

AST · строки 1062–1067

```
1065 Вызывает cvAddS( src, cvScalar( -value.val[0], -value.val[1], -value.val[2], -value.val[3]), dst, mask )
```

<a id="sym-702928"></a>

## cvSubRS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1070 · prototype

```
void cvSubRS(const CvArr * src,CvScalar value,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(mask) = value - src(mask)
```

<a id="sym-702929"></a>

## cvScaleAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1085 · prototype

```
void cvScaleAdd(const CvArr * src1,CvScalar scale,const CvArr * src2,CvArr * dst)
```

Комментарий исходника

```
dst = src1 * scale + src2
```

<a id="sym-702930"></a>

## cvAddWeighted

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1090 · prototype

```
void cvAddWeighted(const CvArr * src1,double alpha,const CvArr * src2,double beta,double gamma,CvArr * dst)
```

Комментарий исходника

```
dst = src1 * alpha + src2 * beta + gamma
```

<a id="sym-702931"></a>

## cvDotProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1106 · prototype

```
double cvDotProduct(const CvArr * src1,const CvArr * src2)
```

Комментарий исходника

```
@brief Calculates the dot product of two arrays in Euclidean metrics.

The function calculates and returns the Euclidean dot product of two arrays.

\f[src1  \bullet src2 =  \sum _I ( \texttt{src1} (I)  \texttt{src2} (I))\f]

In the case of multiple channel arrays, the results for all channels are accumulated. In particular,
cvDotProduct(a,a) where a is a complex vector, will return \f$||\texttt{a}||^2\f$. The function can
process multi-dimensional arrays, row by row, layer by layer, and so on.
@param src1 The first source array
@param src2 The second source array
```

<a id="sym-702932"></a>

## cvAnd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1109 · prototype

```
void cvAnd(const CvArr * src1,const CvArr * src2,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(idx) = src1(idx) & src2(idx)
```

<a id="sym-702933"></a>

## cvAndS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1113 · prototype

```
void cvAndS(const CvArr * src,CvScalar value,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(idx) = src(idx) & value
```

<a id="sym-702934"></a>

## cvOr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1117 · prototype

```
void cvOr(const CvArr * src1,const CvArr * src2,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(idx) = src1(idx) | src2(idx)
```

<a id="sym-702935"></a>

## cvOrS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1121 · prototype

```
void cvOrS(const CvArr * src,CvScalar value,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(idx) = src(idx) | value
```

<a id="sym-702936"></a>

## cvXor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1125 · prototype

```
void cvXor(const CvArr * src1,const CvArr * src2,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(idx) = src1(idx) ^ src2(idx)
```

<a id="sym-702937"></a>

## cvXorS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1129 · prototype

```
void cvXorS(const CvArr * src,CvScalar value,CvArr * dst,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
dst(idx) = src(idx) ^ value
```

<a id="sym-702938"></a>

## cvNot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1133 · prototype

```
void cvNot(const CvArr * src,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = ~src(idx)
```

<a id="sym-702939"></a>

## cvInRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1136 · prototype

```
void cvInRange(const CvArr * src,const CvArr * lower,const CvArr * upper,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = lower(idx) <= src(idx) < upper(idx)
```

<a id="sym-702940"></a>

## cvInRangeS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1140 · prototype

```
void cvInRangeS(const CvArr * src,CvScalar lower,CvScalar upper,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = lower <= src(idx) < upper
```

<a id="sym-702941"></a>

## cvCmp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1154 · prototype

```
void cvCmp(const CvArr * src1,const CvArr * src2,CvArr * dst,int cmp_op)
```

Комментарий исходника

```
dst(idx) = src1(idx) _cmp_op_ src2(idx)
```

<a id="sym-702942"></a>

## cvCmpS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1157 · prototype

```
void cvCmpS(const CvArr * src,double value,CvArr * dst,int cmp_op)
```

Комментарий исходника

```
dst(idx) = src1(idx) _cmp_op_ value
```

<a id="sym-702943"></a>

## cvMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1160 · prototype

```
void cvMin(const CvArr * src1,const CvArr * src2,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = min(src1(idx),src2(idx))
```

<a id="sym-702944"></a>

## cvMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1163 · prototype

```
void cvMax(const CvArr * src1,const CvArr * src2,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = max(src1(idx),src2(idx))
```

<a id="sym-702945"></a>

## cvMinS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1166 · prototype

```
void cvMinS(const CvArr * src,double value,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = min(src(idx),value)
```

<a id="sym-702946"></a>

## cvMaxS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1169 · prototype

```
void cvMaxS(const CvArr * src,double value,CvArr * dst)
```

Комментарий исходника

```
dst(idx) = max(src(idx),value)
```

<a id="sym-702947"></a>

## cvAbsDiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1172 · prototype

```
void cvAbsDiff(const CvArr * src1,const CvArr * src2,CvArr * dst)
```

Комментарий исходника

```
dst(x,y,c) = abs(src1(x,y,c) - src2(x,y,c))
```

<a id="sym-702948"></a>

## cvAbsDiffS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1175 · prototype

```
void cvAbsDiffS(const CvArr * src,CvArr * dst,CvScalar value)
```

Комментарий исходника

```
dst(x,y,c) = abs(src(x,y,c) - value(c))
```

<a id="sym-702949"></a>

## cvPow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1196 · prototype

```
void cvPow(const CvArr * src,CvArr * dst,double power)
```

Комментарий исходника

```
Does powering: dst(idx) = src(idx)^power
```

<a id="sym-702950"></a>

## cvExp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1201 · prototype

```
void cvExp(const CvArr * src,CvArr * dst)
```

Комментарий исходника

```
Does exponention: dst(idx) = exp(src(idx)).
Overflow is not handled yet. Underflow is handled.
Maximal relative error is ~7e-6 for single-precision input
```

<a id="sym-702951"></a>

## cvLog

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1207 · prototype

```
void cvLog(const CvArr * src,CvArr * dst)
```

Комментарий исходника

```
Calculates natural logarithms: dst(idx) = log(abs(src(idx))).
Logarithm of 0 gives large negative number(~-700)
Maximal relative error is ~3e-7 for single-precision output
```

<a id="sym-702952"></a>

## cvFastArctan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1210 · prototype

```
float cvFastArctan(float y,float x)
```

Комментарий исходника

```
Fast arctangent calculation
```

<a id="sym-702953"></a>

## cvCbrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1213 · prototype

```
float cvCbrt(float value)
```

Комментарий исходника

```
Fast cubic root calculation
```

<a id="sym-702954"></a>

## cvRandArr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1244 · prototype

```
void cvRandArr(CvRNG * rng,CvArr * arr,int dist_type,CvScalar param1,CvScalar param2)
```

Комментарий исходника

```
@brief Fills an array with random numbers and updates the RNG state.

The function fills the destination array with uniformly or normally distributed random numbers.
@param rng CvRNG state initialized by cvRNG
@param arr The destination array
@param dist_type Distribution type
> -   **CV_RAND_UNI** uniform distribution
> -   **CV_RAND_NORMAL** normal or Gaussian distribution
@param param1 The first parameter of the distribution. In the case of a uniform distribution it is
the inclusive lower boundary of the random numbers range. In the case of a normal distribution it
is the mean value of the random numbers.
@param param2 The second parameter of the distribution. In the case of a uniform distribution it
is the exclusive upper boundary of the random numbers range. In the case of a normal distribution
it is the standard deviation of the random numbers.
@sa randu, randn, RNG::fill.
```

<a id="sym-702955"></a>

## cvSolveCubic

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1260 · prototype

```
int cvSolveCubic(const CvMat * coeffs,CvMat * roots)
```

Комментарий исходника

```
Finds real roots of a cubic equation
```

<a id="sym-702956"></a>

## cvCrossProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1280 · prototype

```
void cvCrossProduct(const CvArr * src1,const CvArr * src2,CvArr * dst)
```

Комментарий исходника

```
@brief Calculates the cross product of two 3D vectors.

The function calculates the cross product of two 3D vectors:
\f[\texttt{dst} =  \texttt{src1} \times \texttt{src2}\f]
or:
\f[\begin{array}{l} \texttt{dst} _1 =  \texttt{src1} _2  \texttt{src2} _3 -  \texttt{src1} _3  \texttt{src2} _2 \\ \texttt{dst} _2 =  \texttt{src1} _3  \texttt{src2} _1 -  \texttt{src1} _1  \texttt{src2} _3 \\ \texttt{dst} _3 =  \texttt{src1} _1  \texttt{src2} _2 -  \texttt{src1} _2  \texttt{src2} _1 \end{array}\f]
@param src1 The first source vector
@param src2 The second source vector
@param dst The destination vector
```

<a id="sym-702957"></a>

## cvTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1298 · prototype

```
void cvTransform(const CvArr * src,CvArr * dst,const CvMat * transmat,const CvMat * shiftvec CV_DEFAULT (NULL))
```

Комментарий исходника

```
Transforms each element of source array and stores
resultant vectors in destination array
```

<a id="sym-702958"></a>

## cvPerspectiveTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1304 · prototype

```
void cvPerspectiveTransform(const CvArr * src,CvArr * dst,const CvMat * mat)
```

Комментарий исходника

```
Does perspective transform on every element of input array
```

<a id="sym-702959"></a>

## cvTranspose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1313 · prototype

```
void cvTranspose(const CvArr * src,CvArr * dst)
```

Комментарий исходника

```
Transposes matrix. Square matrices can be transposed in-place
```

<a id="sym-702960"></a>

## cvSVBkSb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1337 · prototype

```
void cvSVBkSb(const CvArr * W,const CvArr * U,const CvArr * V,const CvArr * B,CvArr * X,int flags)
```

Комментарий исходника

```
Performs Singular Value Back Substitution (solves A*X = B):
flags must be the same as in cvSVD
```

<a id="sym-702961"></a>

## cvInvert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1349 · prototype

```
double cvInvert(const CvArr * src,CvArr * dst,int method CV_DEFAULT (CV_LU))
```

Комментарий исходника

```
Inverts matrix
```

<a id="sym-702962"></a>

## cvSolve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1355 · prototype

```
int cvSolve(const CvArr * src1,const CvArr * src2,CvArr * dst,int method CV_DEFAULT (CV_LU))
```

Комментарий исходника

```
Solves linear system (src1)*(dst) = (src2)
(returns 0 if src1 is a singular and CV_LU method is used)
```

<a id="sym-702963"></a>

## cvDet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1359 · prototype

```
double cvDet(const CvArr * mat)
```

Комментарий исходника

```
Calculates determinant of input matrix
```

<a id="sym-702964"></a>

## cvTrace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1362 · prototype

```
CvScalar cvTrace(const CvArr * mat)
```

Комментарий исходника

```
Calculates trace of the matrix (sum of elements on the main diagonal)
```

<a id="sym-702965"></a>

## cvRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1378 · prototype

```
CvArr * cvRange(CvArr * mat,double start,double end)
```

Комментарий исходника

```
Fills matrix with given range of numbers
```

<a id="sym-702966"></a>

## cvCalcCovarMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1410 · prototype

```
void cvCalcCovarMatrix(const CvArr ** vects,int count,CvArr * cov_mat,CvArr * avg,int flags)
```

Комментарий исходника

```
Calculates covariation matrix for a set of vectors
@see @ref core_c_CovarFlags "flags"
```

<a id="sym-702967"></a>

## cvCalcPCA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1416 · prototype

```
void cvCalcPCA(const CvArr * data,CvArr * mean,CvArr * eigenvals,CvArr * eigenvects,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-702968"></a>

## cvProjectPCA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1419 · prototype

```
void cvProjectPCA(const CvArr * data,const CvArr * mean,const CvArr * eigenvects,CvArr * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-702969"></a>

## cvBackProjectPCA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1422 · prototype

```
void cvBackProjectPCA(const CvArr * proj,const CvArr * mean,const CvArr * eigenvects,CvArr * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-702970"></a>

## cvMahalanobis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1426 · prototype

```
double cvMahalanobis(const CvArr * vec1,const CvArr * vec2,const CvArr * mat)
```

Комментарий исходника

```
Calculates Mahalanobis(weighted) distance
```

<a id="sym-702971"></a>

## cvSum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1434 · prototype

```
CvScalar cvSum(const CvArr * arr)
```

Комментарий исходника

```
Finds sum of array elements
```

<a id="sym-702972"></a>

## cvCountNonZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1437 · prototype

```
int cvCountNonZero(const CvArr * arr)
```

Комментарий исходника

```
Calculates number of non-zero pixels
```

<a id="sym-702973"></a>

## cvAvg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1440 · prototype

```
CvScalar cvAvg(const CvArr * arr,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
Calculates mean value of array elements
```

<a id="sym-702974"></a>

## cvAvgSdv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1443 · prototype

```
void cvAvgSdv(const CvArr * arr,CvScalar * mean,CvScalar * std_dev,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
Calculates mean and standard deviation of pixel values
```

<a id="sym-702975"></a>

## cvMinMaxLoc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1447 · prototype

```
void cvMinMaxLoc(const CvArr * arr,double * min_val,double * max_val,CvPoint * min_loc CV_DEFAULT (NULL),CvPoint * max_loc CV_DEFAULT (NULL),const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
Finds global minimum, maximum and their positions
```

<a id="sym-702976"></a>

## cvNorm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1475 · prototype

```
double cvNorm(const CvArr * arr1,const CvArr * arr2 CV_DEFAULT (NULL),int norm_type CV_DEFAULT (CV_L2),const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
Finds norm, difference norm or relative difference norm for an array (or two arrays)
@see ref core_c_NormFlags "flags"
```

<a id="sym-702977"></a>

## cvMulSpectrums

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1529 · prototype

```
void cvMulSpectrums(const CvArr * src1,const CvArr * src2,CvArr * dst,int flags)
```

Комментарий исходника

```
Multiply results of DFTs: DFT(X)*DFT(Y) or DFT(X)*conj(DFT(Y))
@see core_c_DftFlags "flags"
```

<a id="sym-702978"></a>

## cvGetOptimalDFTSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1533 · prototype

```
int cvGetOptimalDFTSize(int size0)
```

Комментарий исходника

```
Finds optimal DFT vector size >= size0
```

<a id="sym-702979"></a>

## cvDCT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1538 · prototype

```
void cvDCT(const CvArr * src,CvArr * dst,int flags)
```

Комментарий исходника

```
Discrete Cosine Transform
@see core_c_DftFlags "flags"
```

<a id="sym-702980"></a>

## cvSliceLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1545 · prototype

```
int cvSliceLength(CvSlice slice,const CvSeq * seq)
```

Комментарий исходника

```
Calculates length of sequence slice (with support of negative indices).
```

<a id="sym-702981"></a>

## cvCreateChildMemStorage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1555 · prototype

```
CvMemStorage * cvCreateChildMemStorage(CvMemStorage * parent)
```

Комментарий исходника

```
Creates a memory storage that will borrow memory blocks from parent storage
```

<a id="sym-702982"></a>

## cvReleaseMemStorage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1560 · prototype

```
void cvReleaseMemStorage(CvMemStorage ** storage)
```

Комментарий исходника

```
Releases memory storage. All the children of a parent must be released before
the parent. A child storage returns all the blocks to parent when it is released
```

<a id="sym-702983"></a>

## cvClearMemStorage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1567 · prototype

```
void cvClearMemStorage(CvMemStorage * storage)
```

Комментарий исходника

```
Clears memory storage. This is the only way(!!!) (besides cvRestoreMemStoragePos)
to reuse memory allocated for the storage - cvClearSeq,cvClearSet ...
do not free any memory.
A child storage returns all the blocks to the parent when it is cleared
```

<a id="sym-702984"></a>

## cvSaveMemStoragePos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1570 · prototype

```
void cvSaveMemStoragePos(const CvMemStorage * storage,CvMemStoragePos * pos)
```

Комментарий исходника

```
Remember a storage "free memory" position
```

<a id="sym-702985"></a>

## cvRestoreMemStoragePos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1573 · prototype

```
void cvRestoreMemStoragePos(CvMemStorage * storage,CvMemStoragePos * pos)
```

Комментарий исходника

```
Restore a storage "free memory" position
```

<a id="sym-702986"></a>

## cvMemStorageAlloc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1576 · prototype

```
void * cvMemStorageAlloc(CvMemStorage * storage,size_t size)
```

Комментарий исходника

```
Allocates continuous buffer of the specified size in the storage
```

<a id="sym-702987"></a>

## cvCreateSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1583 · prototype

```
CvSeq * cvCreateSeq(int seq_flags,size_t header_size,size_t elem_size,CvMemStorage * storage)
```

Комментарий исходника

```
Creates new empty sequence that will reside in the specified storage
```

<a id="sym-702988"></a>

## cvSetSeqBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1588 · prototype

```
void cvSetSeqBlockSize(CvSeq * seq,int delta_elems)
```

Комментарий исходника

```
Changes default size (granularity) of sequence blocks.
The default size is ~1Kbyte
```

<a id="sym-702989"></a>

## cvSeqPush

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1592 · prototype

```
schar * cvSeqPush(CvSeq * seq,const void * element CV_DEFAULT (NULL))
```

Комментарий исходника

```
Adds new element to the end of sequence. Returns pointer to the element
```

<a id="sym-702990"></a>

## cvSeqPushFront

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1596 · prototype

```
schar * cvSeqPushFront(CvSeq * seq,const void * element CV_DEFAULT (NULL))
```

Комментарий исходника

```
Adds new element to the beginning of sequence. Returns pointer to it
```

<a id="sym-702991"></a>

## cvSeqPop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1600 · prototype

```
void cvSeqPop(CvSeq * seq,void * element CV_DEFAULT (NULL))
```

Комментарий исходника

```
Removes the last element from sequence and optionally saves it
```

<a id="sym-702992"></a>

## cvSeqPopFront

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1604 · prototype

```
void cvSeqPopFront(CvSeq * seq,void * element CV_DEFAULT (NULL))
```

Комментарий исходника

```
Removes the first element from sequence and optioanally saves it
```

<a id="sym-702993"></a>

## cvSeqInsert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1619 · prototype

```
schar * cvSeqInsert(CvSeq * seq,int before_index,const void * element CV_DEFAULT (NULL))
```

Комментарий исходника

```
Inserts a new element in the middle of sequence.
cvSeqInsert(seq,0,elem) == cvSeqPushFront(seq,elem)
```

<a id="sym-702994"></a>

## cvSeqRemove

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1623 · prototype

```
void cvSeqRemove(CvSeq * seq,int index)
```

Комментарий исходника

```
Removes specified sequence element
```

<a id="sym-702995"></a>

## cvClearSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1629 · prototype

```
void cvClearSeq(CvSeq * seq)
```

Комментарий исходника

```
Removes all the elements from the sequence. The freed memory
can be reused later only by the same sequence unless cvClearMemStorage
or cvRestoreMemStoragePos is called
```

<a id="sym-702996"></a>

## cvGetSeqElem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1635 · prototype

```
schar * cvGetSeqElem(const CvSeq * seq,int index)
```

Комментарий исходника

```
Retrieves pointer to specified sequence element.
Negative indices are supported and mean counting from the end
(e.g -1 means the last sequence element)
```

<a id="sym-702997"></a>

## cvSeqElemIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1639 · prototype

```
int cvSeqElemIdx(const CvSeq * seq,const void * element,CvSeqBlock ** block CV_DEFAULT (NULL))
```

Комментарий исходника

```
Calculates index of the specified sequence element.
Returns -1 if element does not belong to the sequence
```

<a id="sym-702998"></a>

## cvStartAppendToSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1643 · prototype

```
void cvStartAppendToSeq(CvSeq * seq,CvSeqWriter * writer)
```

Комментарий исходника

```
Initializes sequence writer. The new elements will be added to the end of sequence
```

<a id="sym-702999"></a>

## cvStartWriteSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1647 · prototype

```
void cvStartWriteSeq(int seq_flags,int header_size,int elem_size,CvMemStorage * storage,CvSeqWriter * writer)
```

Комментарий исходника

```
Combination of cvCreateSeq and cvStartAppendToSeq
```

<a id="sym-703000"></a>

## cvEndWriteSeq

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/core_c.h, строка 1655 · prototype

```
CvSeq * cvEndWriteSeq(CvSeqWriter * writer)
```

Комментарий исходника

```
Closes sequence writer, updates sequence header and returns pointer
to the resultant sequence
(which may be useful if the sequence was created using cvStartWriteSeq))
```

