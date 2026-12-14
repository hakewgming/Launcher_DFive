import { useEffect, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  CheckCircle2,
  Database,
  FileCode2,
  FolderOpen,
  Globe,
  KeyRound,
  Loader2,
  Play,
  RefreshCw,
  Rocket,
  Sparkles,
  Star,
} from "lucide-react";
import {
  deployRecipe,
  fetchPopularRecipes,
  fetchRecipeYaml,
  generateDeploymentLocation,
  parseRecipeYaml,
  pickFolderDialog,
  useExistingServerData,
} from "@/services/tauriBridge";
import type {
  AdminConfig,
  ParsedRecipeSummary,
  PopularRecipe,
  RecipeDeployResult,
  RecipeProgressPayload,
} from "@/types/launcher";

type DeployType = "popular" | "existing" | "remote" | "custom";

interface RecipeDeployerWizardProps {
  config: AdminConfig;
  onDeployed: (result: RecipeDeployResult) => void;
  onToast: (msg: string) => void;
}

export function RecipeDeployerWizard({
  config,
  onDeployed,
  onToast,
}: RecipeDeployerWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3 | 4 | 5>(1);
  const [serverName, setServerName] = useState(
    config.serverName || "Dual Fate Roleplay"
  );
  const [deployType, setDeployType] = useState<DeployType>("popular");

  // Step 3 state
  const [popularList, setPopularList] = useState<PopularRecipe[]>([]);
  const [loadingRecipes, setLoadingRecipes] = useState(false);
  const [selectedRecipeName, setSelectedRecipeName] = useState("");
  const [remoteUrl, setRemoteUrl] = useState("");
  const [rawYaml, setRawYaml] = useState("");
  const [existingFolder, setExistingFolder] = useState("");
  const [existingOnesync, setExistingOnesync] = useState("on");

  // Step 4 state
  const [deploymentId, setDeploymentId] = useState("");
  const [basePath, setBasePath] = useState("");

  // Step 5 state
  const [parsed, setParsed] = useState<ParsedRecipeSummary | null>(null);
  const [svLicense, setSvLicense] = useState(config.serverLicenseKey || "");
  const [maxClients, setMaxClients] = useState(48);
  const [port, setPort] = useState(config.serverPort || 30120);
  const [githubToken, setGithubToken] = useState(config.githubToken || "");

  // Database config (auto-shown when recipe uses connect_database / query_database)
  const [dbHost, setDbHost] = useState("localhost");
  const [dbPort, setDbPort] = useState(3306);
  const [dbUsername, setDbUsername] = useState("root");
  const [dbPassword, setDbPassword] = useState("");
  const [dbName, setDbName] = useState("");
  const [dbDelete, setDbDelete] = useState(false);

  // Deployment execution state
  const [deploying, setDeploying] = useState(false);
  const [progress, setProgress] = useState<RecipeProgressPayload | null>(null);
  const [deployLogs, setDeployLogs] = useState<string[]>([]);
  const [deployError, setDeployError] = useState<string | null>(null);
  const [deployResult, setDeployResult] = useState<RecipeDeployResult | null>(
    null
  );

  const loadPopular = async () => {
    setLoadingRecipes(true);
    try {
      const list = await fetchPopularRecipes();
      setPopularList(list);
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    } finally {
      setLoadingRecipes(false);
    }
  };

  useEffect(() => {
    if (step === 3 && deployType === "popular" && popularList.length === 0) {
      void loadPopular();
    }
  }, [step, deployType, popularList.length]);

  const prepareStep4And5 = async (templateName: string, yamlText: string) => {
    try {
      const summary = await parseRecipeYaml(yamlText);
      const loc = await generateDeploymentLocation(
        config.fxServerPath,
        templateName || summary.name
      );
      setRawYaml(yamlText);
      setParsed(summary);
      setSelectedRecipeName(templateName || summary.name);
      setDeploymentId(loc.deploymentId);
      setBasePath(loc.basePath);
      setDbName(loc.deploymentId);
      setStep(4);
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSelectPopular = async (recipe: PopularRecipe) => {
    setLoadingRecipes(true);
    try {
      const yamlText = await fetchRecipeYaml(recipe.url);
      await prepareStep4And5(recipe.name, yamlText);
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    } finally {
      setLoadingRecipes(false);
    }
  };

  const handleFetchRemoteYaml = async () => {
    if (!remoteUrl.trim()) return;
    setLoadingRecipes(true);
    try {
      const yamlText = await fetchRecipeYaml(remoteUrl.trim());
      await prepareStep4And5("RemoteRecipe", yamlText);
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    } finally {
      setLoadingRecipes(false);
    }
  };

  const handleUseCustomYaml = async () => {
    if (!rawYaml.trim()) return;
    await prepareStep4And5("CustomRecipe", rawYaml);
  };

  const handleConfirmExisting = async () => {
    if (!existingFolder.trim()) {
      onToast("Vui lòng chọn thư mục đã có sẵn server.cfg và resources/.");
      return;
    }
    try {
      const res = await useExistingServerData({
        basePath: existingFolder.trim(),
        serverName: serverName.trim() || "Dual Fate Roleplay",
        port,
        onesync: existingOnesync,
      });
      onToast(res.message);
      onDeployed(res);
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    }
  };

  const handleRegenerateLocation = async () => {
    const loc = await generateDeploymentLocation(
      config.fxServerPath,
      selectedRecipeName || parsed?.name || "DFive"
    );
    setDeploymentId(loc.deploymentId);
    setBasePath(loc.basePath);
    setDbName(loc.deploymentId);
  };

  const handleBrowseBasePath = async () => {
    const picked = await pickFolderDialog("Chọn thư mục đích cài đặt Server (*.base)");
    if (picked) setBasePath(picked);
  };

  const handleStartDeploy = async () => {
    if (!svLicense.trim()) {
      onToast("Vui lòng nhập CFX License Key (svLicense) trước khi chạy Recipe.");
      return;
    }
    setDeploying(true);
    setDeployError(null);
    setDeployResult(null);
    setDeployLogs([
      `[DFive RecipeDeployer] Bắt đầu triển khai ${parsed?.name} (${parsed?.taskCount} tasks)...`,
    ]);

    try {
      const res = await deployRecipe(
        {
          rawYaml,
          serverName: serverName.trim() || "Dual Fate Roleplay",
          deploymentId,
          basePath,
          svLicense: svLicense.trim(),
          maxClients,
          port,
          githubToken: githubToken.trim() || undefined,
          dbHost,
          dbPort,
          dbUsername,
          dbPassword,
          dbName: dbName.trim() || deploymentId,
          dbDelete,
        },
        (p) => {
          setProgress(p);
          setDeployLogs((prev) => [...prev.slice(-160), p.detail]);
        }
      );
      setDeployResult(res);
      onToast(res.message);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setDeployError(msg);
      setDeployLogs((prev) => [...prev.slice(-160), `[ERROR] ${msg}`]);
      onToast(msg);
    } finally {
      setDeploying(false);
    }
  };

  const stepLabels = [
    "1. Tên Server",
    "2. Kiểu cài đặt",
    "3. Chọn Template",
    "4. Thư mục đích",
    "5. Cấu hình & Cài",
  ];

  return (
    <div className="recipe-wizard">
      {/* 5-step progress indicator */}
      <div className="wizard-stepper">
        {stepLabels.map((label, idx) => {
          const s = (idx + 1) as 1 | 2 | 3 | 4 | 5;
          const isCurrent = step === s;
          const isDone = step > s;
          return (
            <div
              key={label}
              className={`wizard-step-pill ${isCurrent ? "active" : ""} ${isDone ? "done" : ""}`}
            >
              {isDone && <CheckCircle2 size={13} />}
              <span>{label}</span>
            </div>
          );
        })}
      </div>

      {/* STEP 1: Server Name */}
      {step === 1 && (
        <div className="wizard-card">
          <h3 className="wizard-heading">Bước 1: Đặt tên Server</h3>
          <p className="wizard-desc">
            Nhập tên ngắn của máy chủ dùng trong giao diện DFive Admin, bảng tin và file <code>server.cfg</code>.
          </p>
          <div className="field-group" style={{ maxWidth: 460 }}>
            <div className="field-label-row">
              <span>Tên Server (serverName)</span>
            </div>
            <input
              type="text"
              className="glass-input"
              value={serverName}
              onChange={(e) => setServerName(e.target.value)}
              placeholder="Ví dụ: Dual Fate Roleplay"
            />
          </div>
          <div className="wizard-footer-row">
            <button
              type="button"
              className="glass-btn primary"
              disabled={!serverName.trim()}
              onClick={() => setStep(2)}
            >
              <span>Tiếp tục</span>
              <ArrowRight size={15} />
            </button>
          </div>
        </div>
      )}

      {/* STEP 2: Deployment Type */}
      {step === 2 && (
        <div className="wizard-card">
          <h3 className="wizard-heading">Bước 2: Chọn kiểu triển khai (Deployment Type)</h3>
          <div className="deploy-type-grid">
            <button
              type="button"
              className={`deploy-type-card ${deployType === "popular" ? "selected" : ""}`}
              onClick={() => {
                setDeployType("popular");
                setStep(3);
              }}
            >
              <div className="deploy-type-top">
                <Star size={17} color="#ffb347" />
                <strong>Popular Recipes</strong>
                <span className="feed-badge update">KHUYÊN DÙNG</span>
              </div>
              <p>
                Tải danh sách công thức chuẩn từ txAdmin (CFX Default, ESX Legacy, Qbox, vMenu) kèm <strong>QBCore Framework đầy đủ (~90 tasks)</strong>.
              </p>
            </button>

            <button
              type="button"
              className={`deploy-type-card ${deployType === "existing" ? "selected" : ""}`}
              onClick={() => {
                setDeployType("existing");
                setStep(3);
              }}
            >
              <div className="deploy-type-top">
                <FolderOpen size={17} color="#7dd3fc" />
                <strong>Existing Server Data</strong>
              </div>
              <p>
                Chọn thư mục có sẵn trên máy đã chứa sẵn <code>server.cfg</code> và thư mục <code>resources/</code>.
              </p>
            </button>

            <button
              type="button"
              className={`deploy-type-card ${deployType === "remote" ? "selected" : ""}`}
              onClick={() => {
                setDeployType("remote");
                setStep(3);
              }}
            >
              <div className="deploy-type-top">
                <Globe size={17} color="#86efac" />
                <strong>Remote URL Template</strong>
              </div>
              <p>
                Nhập đường dẫn trực tiếp tới bất kỳ file Recipe <code>.yaml</code> nào từ GitHub / CDN.
              </p>
            </button>

            <button
              type="button"
              className={`deploy-type-card ${deployType === "custom" ? "selected" : ""}`}
              onClick={() => {
                setDeployType("custom");
                setStep(3);
              }}
            >
              <div className="deploy-type-top">
                <FileCode2 size={17} color="#c4b5fd" />
                <strong>Custom Template</strong>
              </div>
              <p>
                Dán trực tiếp nội dung YAML Recipe tùy chỉnh của riêng bạn để triển khai.
              </p>
            </button>
          </div>

          <div className="wizard-footer-row">
            <button type="button" className="glass-btn" onClick={() => setStep(1)}>
              <ArrowLeft size={14} />
              <span>Quay lại</span>
            </button>
          </div>
        </div>
      )}

      {/* STEP 3: Select Template / Source */}
      {step === 3 && (
        <div className="wizard-card">
          {deployType === "popular" && (
            <>
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                <div>
                  <h3 className="wizard-heading">Bước 3: Chọn Template (Popular Recipes)</h3>
                  <p className="wizard-desc">
                    Tải trực tiếp từ danh sách chính thức txAdmin + QBCore Framework đầy đủ script.
                  </p>
                </div>
                <button
                  type="button"
                  className="glass-btn"
                  disabled={loadingRecipes}
                  onClick={() => void loadPopular()}
                >
                  {loadingRecipes ? (
                    <Loader2 size={14} className="spin" />
                  ) : (
                    <RefreshCw size={14} />
                  )}
                  <span>Tải lại danh sách</span>
                </button>
              </div>

              {loadingRecipes ? (
                <div style={{ padding: 28, textAlign: "center", color: "var(--text-secondary)" }}>
                  <Loader2 size={20} className="spin" /> Đang tải Recipe YAML...
                </div>
              ) : (
                <div className="recipe-template-list">
                  {popularList.map((r) => (
                    <button
                      key={`${r.name}-${r.url}`}
                      type="button"
                      className="recipe-template-item"
                      onClick={() => void handleSelectPopular(r)}
                    >
                      <div className="recipe-template-top">
                        <strong>{r.name}</strong>
                        <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                          {r.tags.map((tg) => (
                            <span key={tg} className="feed-badge update">
                              {tg}
                            </span>
                          ))}
                        </div>
                      </div>
                      <p className="recipe-template-desc">{r.description}</p>
                    </button>
                  ))}
                </div>
              )}
            </>
          )}

          {deployType === "existing" && (
            <>
              <h3 className="wizard-heading">Bước 3: Chọn thư mục Existing Server Data</h3>
              <p className="wizard-desc">
                Chọn thư mục đã chứa sẵn <code>server.cfg</code> và <code>resources/</code>.
              </p>
              <div className="field-row">
                <input
                  type="text"
                  className="glass-input"
                  value={existingFolder}
                  onChange={(e) => setExistingFolder(e.target.value)}
                  placeholder="C:\DFive\txData\MyServer.base"
                />
                <button
                  type="button"
                  className="glass-btn"
                  onClick={async () => {
                    const p = await pickFolderDialog("Chọn thư mục Server Data");
                    if (p) setExistingFolder(p);
                  }}
                >
                  <FolderOpen size={14} />
                  <span>Chọn thư mục</span>
                </button>
              </div>
              <div className="settings-grid">
                <div className="field-group">
                  <div className="field-label-row">
                    <span>Cổng Server (Port)</span>
                  </div>
                  <input
                    type="number"
                    className="glass-input"
                    value={port}
                    onChange={(e) => setPort(Number(e.target.value) || 30120)}
                  />
                </div>
                <div className="field-group">
                  <div className="field-label-row">
                    <span>Chế độ OneSync</span>
                  </div>
                  <div className="segmented-control">
                    {["on", "legacy", "off"].map((m) => (
                      <button
                        key={m}
                        type="button"
                        className={`segmented-btn ${existingOnesync === m ? "active" : ""}`}
                        onClick={() => setExistingOnesync(m)}
                      >
                        {m.toUpperCase()}
                      </button>
                    ))}
                  </div>
                </div>
              </div>
              <div className="wizard-footer-row">
                <button type="button" className="glass-btn" onClick={() => setStep(2)}>
                  <ArrowLeft size={14} /> Quay lại
                </button>
                <button
                  type="button"
                  className="glass-btn primary"
                  onClick={() => void handleConfirmExisting()}
                >
                  <CheckCircle2 size={15} /> Kích hoạt Server Data
                </button>
              </div>
            </>
          )}

          {deployType === "remote" && (
            <>
              <h3 className="wizard-heading">Bước 3: Nhập link Remote URL Template (.yaml)</h3>
              <div className="field-row">
                <input
                  type="text"
                  className="glass-input"
                  value={remoteUrl}
                  onChange={(e) => setRemoteUrl(e.target.value)}
                  placeholder="https://raw.githubusercontent.com/.../recipe.yaml"
                />
                <button
                  type="button"
                  className="glass-btn primary"
                  disabled={loadingRecipes || !remoteUrl.trim()}
                  onClick={() => void handleFetchRemoteYaml()}
                >
                  {loadingRecipes ? <Loader2 size={14} className="spin" /> : <ArrowRight size={14} />}
                  <span>Tải & Phân tích</span>
                </button>
              </div>
            </>
          )}

          {deployType === "custom" && (
            <>
              <h3 className="wizard-heading">Bước 3: Dán nội dung Custom YAML Template</h3>
              <textarea
                className="cfg-editor"
                style={{ minHeight: 240 }}
                value={rawYaml}
                onChange={(e) => setRawYaml(e.target.value)}
                placeholder={"$engine: 3\n$onesync: on\nname: My Custom Server\ntasks:\n  - action: ..."}
              />
              <div className="wizard-footer-row">
                <button type="button" className="glass-btn" onClick={() => setStep(2)}>
                  <ArrowLeft size={14} /> Quay lại
                </button>
                <button
                  type="button"
                  className="glass-btn primary"
                  disabled={!rawYaml.trim()}
                  onClick={() => void handleUseCustomYaml()}
                >
                  <span>Phân tích YAML</span>
                  <ArrowRight size={14} />
                </button>
              </div>
            </>
          )}

          {deployType !== "existing" && deployType !== "custom" && (
            <div className="wizard-footer-row">
              <button type="button" className="glass-btn" onClick={() => setStep(2)}>
                <ArrowLeft size={14} />
                <span>Quay lại</span>
              </button>
            </div>
          )}
        </div>
      )}

      {/* STEP 4: Data Location (*.base) */}
      {step === 4 && (
        <div className="wizard-card">
          <h3 className="wizard-heading">Bước 4: Thư mục lưu Server Data (Data Location)</h3>
          <p className="wizard-desc">
            Tự động tạo <code>deploymentID</code> và đường dẫn chuẩn <code>&lt;txData&gt;/&lt;shortName&gt;_&lt;HEX6&gt;.base</code>. Bạn có thể giữ mặc định hoặc chỉnh lại nếu muốn.
          </p>

          <div className="fx-status-strip">
            <span>
              Template: <strong style={{ color: "#ffb347" }}>{parsed?.name}</strong>
            </span>
            <span>
              Deployment ID: <code>{deploymentId}</code>
            </span>
            <span>
              OneSync: <strong>{parsed?.onesync?.toUpperCase()}</strong> • {parsed?.taskCount} tasks
            </span>
          </div>

          <div className="field-group">
            <div className="field-label-row">
              <span>Đường dẫn thư mục *.base</span>
            </div>
            <div className="field-row">
              <input
                type="text"
                className="glass-input"
                value={basePath}
                onChange={(e) => setBasePath(e.target.value)}
              />
              <button
                type="button"
                className="glass-btn"
                onClick={() => void handleRegenerateLocation()}
                title="Tạo lại HEX6 mới"
              >
                <RefreshCw size={14} />
              </button>
              <button
                type="button"
                className="glass-btn"
                onClick={() => void handleBrowseBasePath()}
              >
                <FolderOpen size={14} />
                <span>Chọn thư mục</span>
              </button>
            </div>
          </div>

          <div className="wizard-footer-row">
            <button type="button" className="glass-btn" onClick={() => setStep(3)}>
              <ArrowLeft size={14} /> Quay lại
            </button>
            <button
              type="button"
              className="glass-btn primary"
              disabled={!basePath.trim()}
              onClick={() => setStep(5)}
            >
              <span>Tiếp tục cấu hình Recipe</span>
              <ArrowRight size={15} />
            </button>
          </div>
        </div>
      )}

      {/* STEP 5: Configure Variables, MySQL & Run Recipe Deployer */}
      {step === 5 && parsed && (
        <div className="wizard-card">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
            <div>
              <h3 className="wizard-heading">
                Bước 5: Cấu hình & Thực thi Recipe ({parsed.name})
              </h3>
              <p className="wizard-desc">
                $engine: {parsed.engine} • $onesync: {parsed.onesync} • Tổng cộng {parsed.taskCount} tasks
                {parsed.needsDatabase ? " • Có cài đặt MySQL/MariaDB" : ""}
              </p>
            </div>
            {!deploying && !deployResult && (
              <button type="button" className="glass-btn" onClick={() => setStep(4)}>
                <ArrowLeft size={14} /> Đổi thư mục
              </button>
            )}
          </div>

          {!deploying && !deployResult && (
            <>
              <div className="settings-grid">
                <div className="field-group">
                  <div className="field-label-row">
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 5 }}>
                      <KeyRound size={13} /> CFX License Key (bắt buộc)
                    </span>
                  </div>
                  <input
                    type="password"
                    className="glass-input"
                    value={svLicense}
                    onChange={(e) => setSvLicense(e.target.value)}
                    placeholder="cfxk_..."
                  />
                </div>
                <div className="field-group">
                  <div className="field-label-row">
                    <span>GitHub Token (khuyên dùng cho QBCore/Qbox tránh lỗi 403)</span>
                  </div>
                  <input
                    type="password"
                    className="glass-input"
                    value={githubToken}
                    onChange={(e) => setGithubToken(e.target.value)}
                    placeholder="ghp_... (tùy chọn)"
                  />
                </div>
              </div>

              <div className="settings-grid">
                <div className="field-group">
                  <div className="field-label-row">
                    <span>Số người chơi tối đa (maxClients)</span>
                  </div>
                  <input
                    type="number"
                    className="glass-input"
                    value={maxClients}
                    onChange={(e) => setMaxClients(Number(e.target.value) || 48)}
                  />
                </div>
                <div className="field-group">
                  <div className="field-label-row">
                    <span>Cổng Server (Port)</span>
                  </div>
                  <input
                    type="number"
                    className="glass-input"
                    value={port}
                    onChange={(e) => setPort(Number(e.target.value) || 30120)}
                  />
                </div>
              </div>

              {parsed.needsDatabase && (
                <div className="db-form-box">
                  <div style={{ display: "flex", alignItems: "center", gap: 7, fontWeight: 700, fontSize: 13, marginBottom: 10 }}>
                    <Database size={15} color="#ffb347" />
                    <span>Cấu hình MySQL / MariaDB (Recipe có yêu cầu Database)</span>
                  </div>
                  <div className="settings-grid">
                    <div className="field-group">
                      <div className="field-label-row"><span>DB Host</span></div>
                      <input
                        type="text"
                        className="glass-input"
                        value={dbHost}
                        onChange={(e) => setDbHost(e.target.value)}
                      />
                    </div>
                    <div className="field-group">
                      <div className="field-label-row"><span>DB Port</span></div>
                      <input
                        type="number"
                        className="glass-input"
                        value={dbPort}
                        onChange={(e) => setDbPort(Number(e.target.value) || 3306)}
                      />
                    </div>
                    <div className="field-group">
                      <div className="field-label-row"><span>DB Username</span></div>
                      <input
                        type="text"
                        className="glass-input"
                        value={dbUsername}
                        onChange={(e) => setDbUsername(e.target.value)}
                      />
                    </div>
                    <div className="field-group">
                      <div className="field-label-row"><span>DB Password (để trống nếu XAMPP mặc định)</span></div>
                      <input
                        type="password"
                        className="glass-input"
                        value={dbPassword}
                        onChange={(e) => setDbPassword(e.target.value)}
                      />
                    </div>
                  </div>
                  <div className="settings-grid" style={{ marginTop: 10, alignItems: "end" }}>
                    <div className="field-group">
                      <div className="field-label-row"><span>Tên Database (dbName)</span></div>
                      <input
                        type="text"
                        className="glass-input"
                        value={dbName}
                        onChange={(e) => setDbName(e.target.value)}
                      />
                    </div>
                    <label style={{ display: "inline-flex", alignItems: "center", gap: 8, fontSize: 12.5, height: 42, cursor: "pointer" }}>
                      <input
                        type="checkbox"
                        checked={dbDelete}
                        onChange={(e) => setDbDelete(e.target.checked)}
                      />
                      <span>Xóa database cũ nếu trùng tên (dbDelete)</span>
                    </label>
                  </div>
                </div>
              )}

              <div className="wizard-footer-row">
                <button
                  type="button"
                  className="glass-btn primary"
                  onClick={() => void handleStartDeploy()}
                >
                  <Rocket size={15} />
                  <span>Chạy Recipe Deployer ({parsed.taskCount} tasks)</span>
                </button>
              </div>
            </>
          )}

          {/* Live progress & logs */}
          {(deploying || deployLogs.length > 0) && (
            <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
              {progress && (
                <div className="fx-progress-bar-wrap">
                  <div className="fx-progress-meta">
                    <span>{progress.detail}</span>
                    <span>
                      {progress.step}/{progress.total} ({Math.round(progress.percent)}%)
                    </span>
                  </div>
                  <div className="fx-progress-track">
                    <div
                      className="fx-progress-fill"
                      style={{ width: `${Math.round(progress.percent)}%` }}
                    />
                  </div>
                </div>
              )}

              {deployError && (
                <div
                  style={{
                    padding: "10px 14px",
                    borderRadius: 12,
                    background: "rgba(239,68,68,0.16)",
                    border: "1px solid rgba(239,68,68,0.45)",
                    color: "#fecaca",
                    fontSize: 12.5,
                  }}
                >
                  <strong>Triển khai dừng do lỗi:</strong> {deployError}
                </div>
              )}

              <div className="fx-console-box" style={{ height: 170 }}>
                {deployLogs.map((l, i) => (
                  <div key={i}>{l}</div>
                ))}
              </div>

              {deployResult && (
                <div className="txadmin-banner">
                  <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                    <Sparkles size={18} color="#86efac" />
                    <div>
                      <div style={{ fontWeight: 700, fontSize: 13 }}>
                        Triển khai thành công ({deployResult.resourcesCount} scripts)!
                      </div>
                      <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                        Thư mục: {deployResult.basePath} • OneSync: {deployResult.onesync}
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="glass-btn primary"
                    onClick={() => onDeployed(deployResult)}
                  >
                    <Play size={14} />
                    <span>Vào Bảng Điều Khiển & Chạy Server</span>
                  </button>
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
