// ApexCharts initializer for Leptos SPA
// Problem: In SPAs, external <script src="..."> tags don't re-execute on route changes.
// Solution: Use polling to detect new/changed charts and reinitialize them.
(() => {
  // Track active ApexCharts instances to enable cleanup
  const chartInstances = new Map();

  // Track metadata (type, data, labels) to detect when canvas data changes during SPA navigation
  const chartMetadata = new Map();

  // Track current theme to detect theme changes
  let currentTheme = document.documentElement.classList.contains("dark")
    ? "dark"
    : "light";

  function initChart(container) {
    const containerId = container.id;
    const chartName = container.dataset.name;
    const chartValues = container.dataset.chartValues;
    const chartLabels = container.dataset.chartLabels;

    // Convert PascalCase chart name to lowercase type (e.g., "AreaChart" -> "area")
    const chartType = chartName ? chartName.replace(/Chart$/, '').toLowerCase() : null;

    // Destroy existing chart before creating new one
    if (chartInstances.has(containerId)) {
      chartInstances.get(containerId).destroy();
      chartInstances.delete(containerId);
    }

    const CHART_DATA = JSON.parse(chartValues || "[]");
    const CHART_LABELS = JSON.parse(chartLabels || "[]");

    // Get CSS colors from design system
    const styles = getComputedStyle(document.documentElement);
    const colors = {
      chartPrimary: styles.getPropertyValue("--color-chart-primary").trim() || "#6495ed",
      chartMuted: styles.getPropertyValue("--color-chart-muted").trim() || "#add8ff",
      foregroundColor: styles.getPropertyValue("--color-foreground").trim() || "#09090b",
      mutedForegroundColor: styles.getPropertyValue("--color-muted-foreground").trim() || "#71717a",
      gridColor: styles.getPropertyValue("--color-chart-grid").trim() || "#e4e4e7",
    };

    // Build options using appropriate builder function
    const chartBuilders = {
      area: () => buildAreaChartOptions(CHART_DATA, CHART_LABELS, colors, container, currentTheme),
      line: () => buildLineChartOptions(CHART_DATA, CHART_LABELS, colors, container, currentTheme),
      bar: () => buildBarChartOptions(CHART_DATA, CHART_LABELS, colors, container, currentTheme),
    };

    const options = chartBuilders[chartType]?.();

    if (options && typeof ApexCharts !== "undefined") {
      const chart = new ApexCharts(container, options);
      chart.render();

      // Store instance for cleanup and metadata for change detection
      chartInstances.set(containerId, chart);
      const chartSeriesNames = container.dataset.chartSeriesNames;
      chartMetadata.set(containerId, {
        chartName,
        chartValues,
        chartLabels,
        chartSeriesNames,
      });
      container.dataset.chartInitialized = "true";
    }
  }

  function checkAndInitCharts() {
    // Wait for CSS to be fully loaded before initializing
    if (document.readyState !== "complete") {
      return;
    }

    // Check if theme has changed
    const newTheme = document.documentElement.classList.contains("dark")
      ? "dark"
      : "light";
    const themeChanged = currentTheme !== newTheme;

    if (themeChanged) {
      currentTheme = newTheme;
      for (const chart of chartInstances.values()) {
        chart.destroy();
      }
      chartInstances.clear();
      chartMetadata.clear();
    }

    // Clean up charts for removed containers
    for (const [containerId, chart] of chartInstances) {
      if (!document.getElementById(containerId)) {
        chart.destroy();
        chartInstances.delete(containerId);
        chartMetadata.delete(containerId);
      }
    }

    // Find all chart containers with chart data
    const containers = document.querySelectorAll("div[data-chart-values]");
    containers.forEach((container) => {
      if (container.dataset.name && typeof ApexCharts !== "undefined") {
        const containerId = container.id;
        const currentMeta = chartMetadata.get(containerId);
        const chartName = container.dataset.name;
        const chartValues = container.dataset.chartValues;
        const chartLabels = container.dataset.chartLabels;
        const chartSeriesNames = container.dataset.chartSeriesNames;

        // Reinitialize if container is new or data/name changed
        const needsInit =
          !container.dataset.chartInitialized ||
          !currentMeta ||
          currentMeta.chartName !== chartName ||
          currentMeta.chartValues !== chartValues ||
          currentMeta.chartLabels !== chartLabels ||
          currentMeta.chartSeriesNames !== chartSeriesNames;

        if (needsInit) {
          initChart(container);
        }
      }
    });
  }

  // Poll every 100ms to detect DOM changes from Leptos SPA navigation
  // This ensures charts are initialized/reinitialized when navigating between routes
  setInterval(checkAndInitCharts, 100);

  // Run immediately on script load for initial page render
  checkAndInitCharts();

  // Also run when document is fully loaded to ensure CSS is ready
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", checkAndInitCharts);
  }
  window.addEventListener("load", checkAndInitCharts);

  // Handle window resize to update charts with new responsive tick amounts
  let resizeTimeout;
  window.addEventListener("resize", () => {
    clearTimeout(resizeTimeout);
    resizeTimeout = setTimeout(() => {
      // Clear metadata to force chart reinitialization with new dimensions
      chartMetadata.clear();
      checkAndInitCharts();
    }, 250);
  });
})();


/* ========================================================== */
/*                     AREA CHART                             */
/* ========================================================== */

function buildAreaChartOptions(data, labels, colors, container, theme) {
  const styles = getComputedStyle(document.documentElement);
  const chart1RGB = styles.getPropertyValue("--chart-1-rgb").trim();
  const chart2RGB = styles.getPropertyValue("--chart-2-rgb").trim();
  const chart3RGB = styles.getPropertyValue("--chart-3-rgb").trim();
  const chart1Color = chart1RGB ? `rgb(${chart1RGB})` : "#6495ed";
  const chart2Color = chart2RGB ? `rgb(${chart2RGB})` : "#add8ff";
  const chart3Color = chart3RGB ? `rgb(${chart3RGB})` : "#93c5fd";
  const isMultiDataset = Array.isArray(data[0]);
  const seriesNamesAttr = container.dataset.chartSeriesNames;
  const seriesNames = seriesNamesAttr ? JSON.parse(seriesNamesAttr) : null;
  const curveType = container.dataset.chartCurve?.toLowerCase() || "smooth";
  const stackType = container.dataset.chartStackType || "normal";
  const gradientEnabled = container.dataset.chartGradient === "true";
  const showYAxis = container.dataset.chartShowYaxis !== "false";
  const showGrid = container.dataset.chartShowGrid === "true";
  const series = isMultiDataset ? data.map((d, index) => ({ name: seriesNames?.[index] || `Series ${index + 1}`, data: d })) : [{ name: "Revenue", data }];
  const containerHeight = container.offsetHeight || 400;
  const containerWidth = container.offsetWidth || 400;

  // Responsive tick amount based on container width
  const tickAmount = containerWidth < 640 ? 4 : containerWidth < 768 ? 6 : 12;

  return {
    series,
    chart: { type: "area", height: containerHeight, toolbar: { show: false }, animations: { enabled: true, speed: 800, animateGradually: { enabled: true, delay: 150 } }, stacked: true, stackType: stackType === "100%" ? "100%" : undefined },
    plotOptions: { area: { stacked: true } },
    colors: isMultiDataset ? [chart1Color, chart2Color, chart3Color] : [colors.chartPrimary],
    dataLabels: { enabled: false },
    stroke: { curve: curveType, width: 2 },
    fill: gradientEnabled ? { type: "gradient", gradient: { shadeIntensity: 0.1, opacityFrom: 0.5, opacityTo: 0.2, stops: [0, 90, 100] } } : { type: "solid", opacity: 0.4 },
    legend: { show: seriesNames !== null, position: "bottom", horizontalAlign: "center", fontSize: "12px", fontFamily: "inherit", fontWeight: 500, offsetY: 5, markers: { width: 8, height: 8, radius: 2 }, itemMargin: { horizontal: 12, vertical: 0 }, labels: { colors: colors.foregroundColor } },
    xaxis: {
      categories: labels,
      labels: {
        style: { colors: colors.mutedForegroundColor }, rotate: 0,
        formatter: (value) => {
          if (value?.match?.(/^\d{4}-\d{2}-\d{2}$/)) {
            return new Date(value).toLocaleDateString("en-US", { month: "short", day: "numeric" });
          }
          return value;
        },
        showDuplicates: false, hideOverlappingLabels: true,
      },
      tickAmount, axisBorder: { color: colors.gridColor }, axisTicks: { show: false }, crosshairs: { show: false }, tooltip: { enabled: false },
    },
    yaxis: showYAxis ? { labels: { style: { colors: colors.mutedForegroundColor }, formatter: (value) => `${value}` } } : { show: false },
    grid: showGrid ? { borderColor: colors.gridColor, padding: { top: -5, bottom: 0 } } : { show: false, padding: { top: -5, bottom: 0 } },
    markers: { size: 0, hover: { size: 6, sizeOffset: 3 } },
    tooltip: { theme, y: { formatter: (value) => `${value.toLocaleString()}` }, followCursor: true, intersect: false },
  };
}


/* ========================================================== */
/*                     LINE CHART                             */
/* ========================================================== */

function buildLineChartOptions(data, labels, colors, container, theme) {
  const styles = getComputedStyle(document.documentElement);
  const chart1RGB = styles.getPropertyValue("--chart-1-rgb").trim();
  const chart2RGB = styles.getPropertyValue("--chart-2-rgb").trim();
  const chart3RGB = styles.getPropertyValue("--chart-3-rgb").trim();
  const chart1Color = chart1RGB ? `rgb(${chart1RGB})` : "#6495ed";
  const chart2Color = chart2RGB ? `rgb(${chart2RGB})` : "#add8ff";
  const chart3Color = chart3RGB ? `rgb(${chart3RGB})` : "#93c5fd";
  const isMultiDataset = Array.isArray(data[0]);
  const seriesNamesAttr = container.dataset.chartSeriesNames;
  const seriesNames = seriesNamesAttr ? JSON.parse(seriesNamesAttr) : null;
  const curveType = container.dataset.chartCurve?.toLowerCase() || "smooth";
  const showYAxis = container.dataset.chartShowYaxis !== "false";
  const showGrid = container.dataset.chartShowGrid === "true";
  const showMarkers = container.dataset.chartShowMarkers === "true";
  const series = isMultiDataset
    ? data.map((d, index) => ({ name: seriesNames?.[index] || `Series ${index + 1}`, data: d }))
    : [{ name: seriesNames?.[0] || "Value", data }];
  const containerHeight = container.offsetHeight || 400;
  const containerWidth = container.offsetWidth || 400;

  // Responsive tick amount based on container width
  const tickAmount = containerWidth < 640 ? 4 : containerWidth < 768 ? 6 : 12;

  return {
    series,
    chart: {
      type: "line",
      height: containerHeight,
      toolbar: { show: false },
      animations: { enabled: true, speed: 800, animateGradually: { enabled: true, delay: 150 } },
      zoom: { enabled: false },
    },
    colors: isMultiDataset ? [chart1Color, chart2Color, chart3Color] : [chart1Color],
    dataLabels: { enabled: false },
    stroke: { curve: curveType, width: 3 },
    legend: {
      show: seriesNames !== null && isMultiDataset,
      position: "bottom",
      horizontalAlign: "center",
      fontSize: "12px",
      fontFamily: "inherit",
      fontWeight: 500,
      offsetY: 5,
      markers: { width: 8, height: 8, radius: 2 },
      itemMargin: { horizontal: 12, vertical: 0 },
      labels: { colors: colors.foregroundColor }
    },
    xaxis: {
      categories: labels,
      labels: {
        style: { colors: colors.mutedForegroundColor },
        rotate: 0,
        formatter: (value) => {
          if (value?.match?.(/^\d{4}-\d{2}-\d{2}$/)) {
            return new Date(value).toLocaleDateString("en-US", { month: "short", day: "numeric" });
          }
          return value;
        },
        showDuplicates: false,
        hideOverlappingLabels: true,
      },
      tickAmount,
      axisBorder: { color: colors.gridColor },
      axisTicks: { show: false },
      crosshairs: { show: true, stroke: { color: colors.gridColor, width: 1, dashArray: 3 } },
      tooltip: { enabled: false },
    },
    yaxis: showYAxis
      ? {
          labels: {
            style: { colors: colors.mutedForegroundColor },
            formatter: (value) => typeof value === 'number' ? value.toFixed(1) : value
          },
          min: (min) => Math.floor(min - 0.5),
          max: (max) => Math.ceil(max + 0.5),
        }
      : { show: false },
    grid: showGrid
      ? { borderColor: colors.gridColor, padding: { top: -5, bottom: 0 } }
      : { show: false, padding: { top: -5, bottom: 0 } },
    markers: showMarkers
      ? { size: 5, strokeWidth: 2, strokeColors: theme === 'dark' ? '#1f1f1f' : '#ffffff', hover: { size: 7 } }
      : { size: 0, hover: { size: 6, sizeOffset: 3 } },
    tooltip: {
      theme,
      y: { formatter: (value) => typeof value === 'number' ? value.toFixed(1) : value },
      followCursor: true,
      intersect: false,
      marker: { show: true },
    },
  };
}


/* ========================================================== */
/*                     BAR CHART                              */
/* ========================================================== */

function getMoodColor(value) {
  if (value < 2) return "#ef4444";  // Red
  if (value < 4) return "#f97316";  // Orange
  if (value < 6) return "#eab308";  // Yellow
  if (value < 8) return "#22c55e";  // Green
  return "#15803d";                  // Dark green
}

function buildBarChartOptions(data, labels, colors, container, theme) {
  const seriesNamesAttr = container.dataset.chartSeriesNames;
  const seriesNames = seriesNamesAttr ? JSON.parse(seriesNamesAttr) : null;
  const showYAxis = container.dataset.chartShowYaxis !== "false";
  const showGrid = container.dataset.chartShowGrid === "true";
  const horizontal = container.dataset.chartHorizontal === "true";
  const containerHeight = container.offsetHeight || 400;
  const containerWidth = container.offsetWidth || 400;

  // Responsive tick amount based on container width
  const tickAmount = containerWidth < 640 ? 4 : containerWidth < 768 ? 6 : 12;

  // Generate colors based on mood values
  const barColors = data.map(getMoodColor);

  return {
    series: [{ name: seriesNames?.[0] || "Value", data }],
    chart: {
      type: "bar",
      height: containerHeight,
      toolbar: { show: false },
      animations: { enabled: true, speed: 800, animateGradually: { enabled: true, delay: 150 } },
    },
    colors: barColors,
    plotOptions: {
      bar: {
        borderRadius: 4,
        borderRadiusApplication: "end",
        horizontal,
        columnWidth: "60%",
        dataLabels: { position: "top" },
        distributed: true,
      },
    },
    dataLabels: { enabled: false },
    legend: { show: false },
    xaxis: {
      categories: labels,
      labels: {
        style: { colors: colors.mutedForegroundColor },
        rotate: 0,
        hideOverlappingLabels: true,
      },
      tickAmount,
      axisBorder: { color: colors.gridColor },
      axisTicks: { show: false },
    },
    yaxis: showYAxis
      ? {
          labels: {
            style: { colors: colors.mutedForegroundColor },
            formatter: (value) => typeof value === 'number' ? value.toFixed(1) : value
          },
          min: 0,
          max: 10,
        }
      : { show: false },
    grid: showGrid
      ? { borderColor: colors.gridColor, padding: { top: -5, bottom: 0 } }
      : { show: false, padding: { top: -5, bottom: 0 } },
    tooltip: {
      theme,
      y: { formatter: (value) => typeof value === 'number' ? value.toFixed(1) : value },
      followCursor: true,
      intersect: false,
    },
  };
}
