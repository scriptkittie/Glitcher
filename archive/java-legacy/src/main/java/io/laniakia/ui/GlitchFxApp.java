package io.laniakia.ui;

import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.File;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.Future;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

import javax.imageio.ImageIO;

import io.laniakia.algo.BitSort;
import io.laniakia.algo.DataAsSound;
import io.laniakia.algo.FractalPixelSort;
import io.laniakia.algo.GlitchAlgorithm;
import io.laniakia.algo.GlitchController;
import io.laniakia.algo.HorizontalPixelSort;
import io.laniakia.algo.OffsetPixelSort;
import io.laniakia.algo.PixelSlice;
import io.laniakia.algo.PixelSort;
import io.laniakia.algo.VerticalPixelGlitch;
import io.laniakia.filter.BrightnessFilter;
import io.laniakia.filter.RGBShiftFilter;
import io.laniakia.util.AnimatedGifEncoder;
import io.laniakia.util.GifDecoder;
import io.laniakia.util.GlitchTypes;
import io.laniakia.util.ImageUtil;
import io.laniakia.util.RecipeIO;
import javafx.application.Application;
import javafx.application.Platform;
import javafx.beans.value.ChangeListener;
import javafx.collections.FXCollections;
import javafx.geometry.Insets;
import javafx.geometry.Pos;
import javafx.scene.Scene;
import javafx.scene.control.Alert;
import javafx.scene.control.Button;
import javafx.scene.control.ComboBox;
import javafx.scene.control.Label;
import javafx.scene.control.ListView;
import javafx.scene.control.Menu;
import javafx.scene.control.MenuBar;
import javafx.scene.control.MenuItem;
import javafx.scene.control.ScrollPane;
import javafx.scene.control.Separator;
import javafx.scene.control.SeparatorMenuItem;
import javafx.scene.control.Slider;
import javafx.scene.control.TextField;
import javafx.scene.control.ToolBar;
import javafx.scene.image.Image;
import javafx.scene.image.ImageView;
import javafx.scene.layout.BorderPane;
import javafx.scene.layout.HBox;
import javafx.scene.layout.Priority;
import javafx.scene.layout.StackPane;
import javafx.scene.layout.VBox;
import javafx.stage.FileChooser;
import javafx.stage.Stage;
import javafx.util.Duration;
import javafx.animation.PauseTransition;

/** JavaFX desktop UI. The image algorithms remain independent of the UI toolkit. */
public final class GlitchFxApp extends Application {
	private final GlitchController controller = new GlitchController();
	private final ThreadPoolExecutor renderer = new ThreadPoolExecutor(1, 1, 0L, TimeUnit.MILLISECONDS,
			new LinkedBlockingQueue<Runnable>(), r -> { Thread t = new Thread(r, "glitch-renderer"); t.setDaemon(true); return t; });
	private final PauseTransition renderDebounce = new PauseTransition(Duration.millis(140));
	private final List<byte[]> sourceFrames = new ArrayList<>();
	private List<byte[]> renderedFrames = new ArrayList<>();
	private List<Integer> frameDelays = new ArrayList<>();
	private boolean animated;
	private int generation;
	private Future<?> renderTask;
	private Stage stage;
	private ImageView preview;
	private Label status;
	private ListView<GlitchAlgorithm> effectList;
	private ComboBox<GlitchTypes> effectPicker;
	private VBox parameters;
	private Slider frameSlider;
	private Label frameLabel;
	private TextField iterationsField;
	private TextField seedField;

	@Override public void start(Stage stage) {
		this.stage = stage;
		BorderPane root = new BorderPane();
		root.setTop(new VBox(buildMenu(), buildToolbar()));
		root.setLeft(buildEffectPanel());
		root.setCenter(buildPreviewPanel());
		root.setRight(buildParametersPanel());
		root.setStyle("-fx-background-color: #171a20; -fx-text-fill: #e8eaf0;");
		Scene scene = new Scene(root, 1280, 800);
		scene.getStylesheets().add(getClass().getResource("/glitch.css").toExternalForm());
		stage.setTitle("Glitch Kernel");
		stage.setMinWidth(920); stage.setMinHeight(620);
		stage.setScene(scene); stage.show();
		effectList.getSelectionModel().selectedItemProperty().addListener((obs, old, selected) -> showParameters(selected));
		renderDebounce.setOnFinished(event -> render());
	}

	private MenuBar buildMenu() {
		Menu file = new Menu("File");
		MenuItem open = new MenuItem("Open Image…"); open.setOnAction(e -> openImage());
		MenuItem export = new MenuItem("Export Result…"); export.setOnAction(e -> exportImage());
		MenuItem loadRecipe = new MenuItem("Load Effect Recipe…"); loadRecipe.setOnAction(e -> loadRecipe());
		MenuItem saveRecipe = new MenuItem("Save Effect Recipe…"); saveRecipe.setOnAction(e -> saveRecipe());
		MenuItem regenerate = new MenuItem("Regenerate Random Effects"); regenerate.setOnAction(e -> { controller.randomizeSeeds(); showParameters(effectList.getSelectionModel().getSelectedItem()); render(); });
		file.getItems().addAll(open, export, new SeparatorMenuItem(), loadRecipe, saveRecipe, new SeparatorMenuItem(), regenerate);
		return new MenuBar(file);
	}

	private ToolBar buildToolbar() {
		Button open = new Button("Open image"); open.setOnAction(e -> openImage());
		Button export = new Button("Export"); export.setOnAction(e -> exportImage());
		Button reroll = new Button("Regenerate"); reroll.setOnAction(e -> { controller.randomizeSeeds(); showParameters(effectList.getSelectionModel().getSelectedItem()); render(); });
		status = new Label("Open an image to begin"); status.setMaxWidth(Double.MAX_VALUE); HBox.setHgrow(status, Priority.ALWAYS);
		ToolBar bar = new ToolBar(open, export, new Separator(), reroll, new Separator(), status);
		return bar;
	}

	private VBox buildEffectPanel() {
		VBox panel = new VBox(8); panel.setPadding(new Insets(12)); panel.setPrefWidth(270);
		Label title = new Label("Effect chain"); title.setStyle("-fx-font-size: 17px; -fx-font-weight: bold;");
		effectPicker = new ComboBox<>(FXCollections.observableArrayList(GlitchTypes.values())); effectPicker.setMaxWidth(Double.MAX_VALUE);
		Button add = new Button("Add effect"); add.setMaxWidth(Double.MAX_VALUE); add.setOnAction(e -> addEffect());
		effectList = new ListView<>(); VBox.setVgrow(effectList, Priority.ALWAYS);
		Button remove = new Button("Remove"); remove.setOnAction(e -> removeEffect());
		Button up = new Button("↑"); up.setOnAction(e -> moveEffect(-1));
		Button down = new Button("↓"); down.setOnAction(e -> moveEffect(1));
		HBox movement = new HBox(6, remove, up, down);
		panel.getChildren().addAll(title, effectPicker, add, effectList, movement);
		return panel;
	}

	private StackPane buildPreviewPanel() {
		preview = new ImageView(); preview.setPreserveRatio(true); preview.setSmooth(false);
		preview.fitWidthProperty().bind(stageWidthProperty());
		preview.fitHeightProperty().bind(stageHeightProperty());
		StackPane canvas = new StackPane(preview); canvas.setPadding(new Insets(20));
		canvas.setStyle("-fx-background-color: #101216;");
		frameSlider = new Slider(0, 0, 0); frameSlider.setMajorTickUnit(1); frameSlider.setBlockIncrement(1); frameSlider.setSnapToTicks(true); frameSlider.setDisable(true);
		frameSlider.valueProperty().addListener((obs, old, value) -> showFrame(value.intValue()));
		frameLabel = new Label("Frame 0 / 0");
		HBox frameBar = new HBox(10, frameLabel, frameSlider); frameBar.setAlignment(Pos.CENTER); frameBar.setPadding(new Insets(8)); HBox.setHgrow(frameSlider, Priority.ALWAYS);
		BorderPane panel = new BorderPane(canvas); panel.setBottom(frameBar);
		return new StackPane(panel);
	}

	private javafx.beans.binding.DoubleBinding stageWidthProperty() {
		return javafx.beans.binding.Bindings.createDoubleBinding(() -> Math.max(300, stage.getWidth() - 600), stage.widthProperty());
	}
	private javafx.beans.binding.DoubleBinding stageHeightProperty() {
		return javafx.beans.binding.Bindings.createDoubleBinding(() -> Math.max(250, stage.getHeight() - 170), stage.heightProperty());
	}

	private VBox buildParametersPanel() {
		parameters = new VBox(10); parameters.setPadding(new Insets(14)); parameters.setPrefWidth(280);
		parameters.getChildren().add(new Label("Select an effect to edit its settings."));
		ScrollPane scroll = new ScrollPane(parameters); scroll.setFitToWidth(true); scroll.setPrefWidth(300);
		return new VBox(scroll);
	}

	private void addEffect() {
		GlitchTypes type = effectPicker.getValue(); if (type == null) return;
		try {
			GlitchAlgorithm algorithm = controller.addAlgorithm(type, defaults(type));
			effectList.getItems().setAll(controller.getGlitchAlgorithmChainList());
			effectList.getSelectionModel().select(algorithm);
			render();
		} catch (Exception ex) { showError("Could not add effect", ex); }
	}

	private Map<String, Object> defaults(GlitchTypes type) {
		Map<String,Object> p = new HashMap<>();
		switch (type) {
		case GENERIC_PIXEL_SORT_V1: p.put("brightness", 20); p.put("distortionLength", 5.0); break;
		case FRACTAL_PIXEL_DISPERSE: p.put("distortionAmount", 6); break;
		case BIT_SORT: p.put("bitSortVerticalInterval", 0); p.put("bitSortHorizontalInterval", 0); p.put("bitSortDistortion", 300); break;
		case VERTICAL_PIXEL_GLITCH: p.put("distortionAmount", 1); break;
		case OFFSET_PIXEL_SORT: p.put("distortionAmount", 6); p.put("renderBrightness", 5); p.put("scanlines", false); break;
		case HORIZONTAL_PIXEL_SORT: p.put("interval", 75); break;
		case PIXEL_SLICE: p.put("distortionAmount", 6); break;
		case RGB_SHIFT_FILTER: p.put("rgbShiftcolor", 0); p.put("rgbShiftAmount", 5); break;
		case BRIGHTNESS_FILTER: p.put("renderBrightness", 0); break;
		case DATA_AS_SOUND: p.put("bitRateBlend", 5); break;
		default: break;
		}
		return p;
	}

	private void removeEffect() {
		int i = effectList.getSelectionModel().getSelectedIndex(); if (i < 0) return;
		controller.removeAlgorithm(i); effectList.getItems().setAll(controller.getGlitchAlgorithmChainList());
		if (!effectList.getItems().isEmpty()) effectList.getSelectionModel().select(Math.min(i, effectList.getItems().size() - 1));
		render();
	}

	private void moveEffect(int direction) {
		int i = effectList.getSelectionModel().getSelectedIndex(), target = i + direction;
		if (i < 0 || target < 0 || target >= controller.getAlgorithmList().size()) return;
		controller.moveAlgorithmAtIndex(i, target); effectList.getItems().setAll(controller.getGlitchAlgorithmChainList());
		effectList.getSelectionModel().select(target); render();
	}

	private void showParameters(GlitchAlgorithm algorithm) {
		parameters.getChildren().clear(); if (algorithm == null) return;
		Label heading = new Label(algorithm.getName().toString()); heading.setStyle("-fx-font-size: 17px; -fx-font-weight: bold;");
		parameters.getChildren().add(heading);
		iterationsField = new TextField(Integer.toString(algorithm.getIterations()));
		iterationsField.setPromptText("Iterations");
		iterationsField.setOnAction(e -> updateIterations());
		iterationsField.focusedProperty().addListener((o, was, focused) -> { if (!focused) updateIterations(); });
		seedField = new TextField(Long.toString(algorithm.getSeed()));
		seedField.setOnAction(e -> updateSeed()); seedField.focusedProperty().addListener((o, was, focused) -> { if (!focused) updateSeed(); });
		parameters.getChildren().addAll(new Label("Iterations"), iterationsField);
		for (Map.Entry<String,Object> entry : algorithm.getPixelGlitchParameters().entrySet()) addParameterControl(algorithm, entry.getKey(), entry.getValue());
		parameters.getChildren().addAll(new Separator(), new Label("Random seed"), seedField);
	}

	private void addParameterControl(GlitchAlgorithm algorithm, String key, Object value) {
		if (value instanceof Boolean) {
			javafx.scene.control.CheckBox box = new javafx.scene.control.CheckBox(pretty(key)); box.setSelected((Boolean)value);
			box.selectedProperty().addListener((obs, old, selected) -> { algorithm.getPixelGlitchParameters().put(key, selected); scheduleRender(); });
			parameters.getChildren().add(box); return;
		}
		if (key.equals("rgbShiftcolor")) {
			ComboBox<String> colors = new ComboBox<>(FXCollections.observableArrayList("Red", "Green", "Blue", "Vibrance"));
			colors.getSelectionModel().select(((Number)value).intValue());
			colors.valueProperty().addListener((obs, old, selected) -> { if (selected != null) { algorithm.getPixelGlitchParameters().put(key, colors.getSelectionModel().getSelectedIndex()); scheduleRender(); } });
			parameters.getChildren().addAll(new Label("Channel"), colors); return;
		}
		if (value instanceof Number) {
			int min = 0, max = 100;
			if (key.equals("distortionLength")) { min = 1; max = 10; }
			else if (key.equals("interval")) { min = 1; max = 150; }
			else if (key.equals("distortionAmount") && algorithm instanceof PixelSlice) { min = 1; max = 9; }
			else if (key.equals("distortionAmount") && algorithm instanceof OffsetPixelSort) { min = 1; max = 10; }
			else if (key.equals("distortionAmount") && algorithm instanceof FractalPixelSort) { min = 2; max = 12; }
			else if (key.equals("distortionAmount") && algorithm instanceof VerticalPixelGlitch) { min = 1; max = 100; }
			else if (key.equals("renderBrightness") && algorithm instanceof BrightnessFilter) { min = -10; max = 10; }
			else if (key.equals("renderBrightness") && algorithm instanceof OffsetPixelSort) { min = 1; max = 10; }
			else if (key.equals("bitRateBlend")) { min = 1; max = 9; }
			else if (key.equals("rgbShiftAmount")) { min = 1; max = 100; }
			else if (key.equals("bitSortVerticalInterval") || key.equals("bitSortHorizontalInterval")) { min = -100; max = 100; }
			else if (key.equals("bitSortDistortion")) { min = 0; max = 600; }
			Slider slider = new Slider(min, max, ((Number)value).doubleValue()); slider.setShowTickLabels(false); slider.setBlockIncrement(1); slider.setMajorTickUnit(Math.max(1, (max-min)/5));
			Label valueLabel = new Label(formatValue(value));
			ChangeListener<Number> listener = (obs, old, n) -> {
				Object next = value instanceof Double || value instanceof Float ? Double.valueOf(n.doubleValue()) : Integer.valueOf((int)Math.round(n.doubleValue()));
				algorithm.getPixelGlitchParameters().put(key, next); valueLabel.setText(formatValue(next)); scheduleRender();
			};
			slider.valueProperty().addListener(listener);
			parameters.getChildren().addAll(new Label(pretty(key)), slider, valueLabel);
		}
	}

	private static String formatValue(Object value) { return value instanceof Double ? String.format(java.util.Locale.ROOT, "%.1f", value) : value.toString(); }
	private static String pretty(String key) { return key.replaceAll("([A-Z])", " $1").replaceAll("([a-z])([A-Z])", "$1 $2"); }
	private void updateIterations() { try { int n = Integer.parseInt(iterationsField.getText()); if (n < 1 || n > 10000) throw new NumberFormatException(); selected().setIterations(n); scheduleRender(); } catch (Exception e) { alert("Iterations must be from 1 to 10000."); } }
	private void updateSeed() { try { selected().setSeed(Long.parseLong(seedField.getText())); scheduleRender(); } catch (Exception e) { alert("Seed must be a whole number."); } }
	private GlitchAlgorithm selected() { return effectList.getSelectionModel().getSelectedItem(); }
	private void scheduleRender() { renderDebounce.playFromStart(); }

	private void openImage() {
		FileChooser chooser = new FileChooser(); chooser.setTitle("Open image"); chooser.getExtensionFilters().add(new FileChooser.ExtensionFilter("Images", "*.png", "*.jpg", "*.jpeg", "*.gif"));
		File file = chooser.showOpenDialog(stage); if (file == null) return;
		cancelRender(); final int id = generation; status.setText("Opening " + file.getName() + "…");
		renderTask = renderer.submit(() -> {
			try {
				byte[] bytes = Files.readAllBytes(file.toPath());
				boolean isGif = "image/gif".equalsIgnoreCase(ImageUtil.getImageType(bytes));
				List<byte[]> frames = new ArrayList<>(); List<Integer> delays = new ArrayList<>();
				if (isGif) {
					GifDecoder decoder = new GifDecoder(); decoder.read(new ByteArrayInputStream(bytes));
					for (int i = 0; i < decoder.getFrameCount(); i++) { frames.add(ImageUtil.getImageBytes(decoder.getFrame(i))); delays.add(decoder.getDelay(i)); }
				} else {
					if (ImageUtil.getImageFromBytes(bytes) == null) throw new IllegalArgumentException("This file is not a supported image.");
					frames.add(bytes); delays.add(100);
				}
				if (frames.isEmpty()) throw new IllegalArgumentException("No frames could be read from the image.");
				Platform.runLater(() -> {
					if (id != generation) return;
					sourceFrames.clear(); sourceFrames.addAll(frames); frameDelays.clear(); frameDelays.addAll(delays); animated = isGif;
					renderedFrames = new ArrayList<>();
					frameSlider.setMin(0); frameSlider.setMax(Math.max(0, sourceFrames.size() - 1)); frameSlider.setValue(0); frameSlider.setDisable(!animated || sourceFrames.size() < 2);
					showFrame(0); stage.setTitle("Glitch Kernel — " + file.getName());
					status.setText(sourceFrames.size() + (animated ? " GIF frames" : " image loaded")); render();
				});
			} catch (Exception e) { Platform.runLater(() -> { if (id == generation) { status.setText("Could not open image"); showError("Could not open image", e); } }); }
		});
	}

	private void render() {
		if (sourceFrames.isEmpty()) return;
		cancelRender(); final int id = generation; final List<byte[]> frames = new ArrayList<>(sourceFrames);
		final GlitchController snapshot;
		try { snapshot = snapshotController(); } catch (Exception e) { showError("Could not prepare effect chain", e); return; }
		status.setText("Rendering…");
		renderTask = renderer.submit(() -> {
			try {
				List<byte[]> outputs = new ArrayList<>(frames.size());
				for (byte[] frame : frames) {
					if (Thread.currentThread().isInterrupted()) return;
					BufferedImage out = snapshot.getGlitchChain(new ByteArrayInputStream(frame)); outputs.add(ImageUtil.getImageBytes(out));
				}
				Platform.runLater(() -> { if (id != generation) return; renderedFrames = outputs; status.setText("Ready"); showFrame((int)frameSlider.getValue()); });
			} catch (Exception e) { Platform.runLater(() -> { if (id == generation) { status.setText("Render failed"); showError("Render failed", e); } }); }
		});
	}

	private GlitchController snapshotController() throws Exception {
		List<GlitchAlgorithm> copies = new ArrayList<>();
		for (GlitchAlgorithm source : controller.getAlgorithmList()) {
			GlitchAlgorithm target = source.getClass().getDeclaredConstructor().newInstance();
			target.setPixelGlitchParameters(source.getPixelGlitchParameters()); target.setSeed(source.getSeed()); target.setIterations(source.getIterations());
			target.setSelectionPoint(source.getSelectionPoint()); copies.add(target);
		}
		return new GlitchController(copies);
	}

	private void showFrame(int index) {
		List<byte[]> frames = renderedFrames.isEmpty() ? sourceFrames : renderedFrames;
		if (index < 0 || index >= frames.size()) return;
		try { preview.setImage(new Image(new ByteArrayInputStream(frames.get(index)))); }
		catch (Exception e) { status.setText("Image display failed"); }
		frameLabel.setText("Frame " + (index + 1) + " / " + sourceFrames.size());
	}

	private void exportImage() {
		if (renderedFrames.isEmpty()) { alert("Open an image and wait for the preview to finish first."); return; }
		FileChooser chooser = new FileChooser(); chooser.setTitle("Export result");
		chooser.getExtensionFilters().addAll(new FileChooser.ExtensionFilter("PNG image", "*.png"), new FileChooser.ExtensionFilter("GIF animation", "*.gif"));
		File file = chooser.showSaveDialog(stage); if (file == null) return;
		try {
			boolean gif = animated || file.getName().toLowerCase(java.util.Locale.ROOT).endsWith(".gif");
			if (gif) {
				if (!file.getName().toLowerCase(java.util.Locale.ROOT).endsWith(".gif")) file = new File(file.getParentFile(), file.getName() + ".gif");
				AnimatedGifEncoder encoder = new AnimatedGifEncoder(); encoder.start(file.getAbsolutePath()); encoder.setRepeat(0);
				for (int i = 0; i < renderedFrames.size(); i++) { encoder.setDelay(i < frameDelays.size() ? frameDelays.get(i) : 100); encoder.addFrame(ImageUtil.getImageFromBytes(renderedFrames.get(i))); }
				encoder.finish();
			} else {
				if (!file.getName().toLowerCase(java.util.Locale.ROOT).endsWith(".png")) file = new File(file.getParentFile(), file.getName() + ".png");
				Files.write(file.toPath(), renderedFrames.get(Math.min((int)frameSlider.getValue(), renderedFrames.size() - 1)));
			}
			status.setText("Saved " + file.getName());
		} catch (Exception e) { showError("Export failed", e); }
	}

	private void saveRecipe() {
		FileChooser chooser = new FileChooser(); chooser.setTitle("Save effect recipe"); chooser.getExtensionFilters().add(new FileChooser.ExtensionFilter("Glitch Kernel recipe", "*.gkrecipe"));
		File file = chooser.showSaveDialog(stage); if (file == null) return;
		try { if (!file.getName().toLowerCase(java.util.Locale.ROOT).endsWith(".gkrecipe")) file = new File(file.getParentFile(), file.getName() + ".gkrecipe"); RecipeIO.save(file.toPath(), controller); status.setText("Saved recipe " + file.getName()); }
		catch (Exception e) { showError("Could not save recipe", e); }
	}

	private void loadRecipe() {
		FileChooser chooser = new FileChooser(); chooser.setTitle("Load effect recipe"); chooser.getExtensionFilters().add(new FileChooser.ExtensionFilter("Glitch Kernel recipe", "*.gkrecipe"));
		File file = chooser.showOpenDialog(stage); if (file == null) return;
		try { cancelRender(); GlitchController loaded = RecipeIO.load(file.toPath()); controller.getAlgorithmList().clear(); controller.getAlgorithmList().addAll(loaded.getAlgorithmList()); effectList.getItems().setAll(controller.getGlitchAlgorithmChainList()); if (!effectList.getItems().isEmpty()) effectList.getSelectionModel().select(0); render(); }
		catch (Exception e) { showError("Could not load recipe", e); }
	}

	private void cancelRender() { generation++; if (renderTask != null) renderTask.cancel(true); renderer.purge(); }
	private void alert(String message) { Alert a = new Alert(Alert.AlertType.INFORMATION, message); a.initOwner(stage); a.showAndWait(); }
	private void showError(String title, Exception error) { Alert a = new Alert(Alert.AlertType.ERROR, error.getMessage() == null ? error.toString() : error.getMessage()); a.initOwner(stage); a.setHeaderText(title); a.showAndWait(); }

	@Override public void stop() { renderDebounce.stop(); cancelRender(); renderer.shutdownNow(); }
	public static void main(String[] args) { launch(args); }

}
