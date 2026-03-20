import { CurrentWeather, GeocodingResponse, Geocoding, WeatherResponse, DailyTemp } from '@/types'
import Image from 'next/image'
import { getForecast, getWeatherIcon } from '@/lib'

type WeatherMainProps = {
  location: Geocoding
  data: CurrentWeather
}

type WeatherFooterProps = {
  data: DailyTemp[]
}

type WeatherCardProps = {
  data: DailyTemp
}

// Main content of the weather component
function WeatherMain({ location, data }: WeatherMainProps) {
  const condition = data.weather[0]

  return (
    <div className="flex flex-row">
      <div className="flex w-1/4 items-center">
        <Image src={getWeatherIcon(condition.icon)} alt={condition.description} width={128} height={128} />
      </div>
      <div className="w-1/2 flex flex-col items-center">
        <h1 className="text-6xl">{Math.round(data.main.temp)}°</h1>
        <h2 className="text-3xl">
          {location.name}, {location.state}
        </h2>
        <h3 className="text-xl">{condition.main}</h3>
      </div>
    </div>
  )
}

// Footer of the weather component, to show weather for the next 5 days
function WeatherFooter({ data }: WeatherFooterProps) {
  console.log(data)

  return (
    <div className="flex flex-row w-full">
      {data.map((day: DailyTemp, index) => (
        <WeatherCard data={day} key={index} />
      ))}
    </div>
  )
}

function WeatherCard({ data }: WeatherCardProps) {
  // TODO: fix the types here
  const date = new Date(data.date)
  const formattedDate = date.toLocaleDateString('en-US', {
    month: 'short',
    day: 'numeric',
  })
  const dayString = date.toLocaleDateString('en-US', {
    weekday: 'short',
  })

  return (
    <div className="flex flex-col w-full">
      <div className="flex flex-row">
        <div className="flex w-1/4 items-center">
          <Image src={getWeatherIcon(data.icon)} alt={data.icon} width={128} height={128} />
        </div>
        <div className="w-1/2 flex flex-col items-center">
          <h1 className="text-lg font-bold">{dayString}</h1>
          <h2 className="text-md">{formattedDate}</h2>
        </div>
      </div>
      <div className="flex flex-row gap-2 w-full">
        <h1>
          <b>H:</b> {Math.round(data.max)}°
        </h1>
        <h1>
          <b>L:</b> {Math.round(data.min)}°
        </h1>
      </div>
    </div>
  )
}

export default async function Weather() {
  const geocodingData = await fetch(
    `http://api.openweathermap.org/geo/1.0/direct?q=${process.env.WEATHER_Q}&appid=${process.env.WEATHER_API_KEY}`
  )
  const geocoding: GeocodingResponse = await geocodingData.json()
  const { lat, lon } = geocoding[0]

  const currWeatherData = await fetch(
    `http://api.openweathermap.org/data/2.5/weather?lat=${lat}&lon=${lon}&appid=${process.env.WEATHER_API_KEY}&units=imperial`
  )

  const currentWeather = await currWeatherData.json()

  const weatherForecastData = await fetch(
    `https://api.openweathermap.org/data/2.5/forecast?lat=${lat}&lon=${lon}&appid=${process.env.WEATHER_API_KEY}&units=imperial`
  )

  const weatherForecast: WeatherResponse = await weatherForecastData.json()

  console.log(weatherForecast.list)
  const forecast = getForecast(weatherForecast.list)

  return (
    <div className="flex flex-col w-full h-full gap-8 m-6">
      <WeatherMain location={geocoding[0]} data={currentWeather} />
      <WeatherFooter data={forecast} />
    </div>
  )
}
